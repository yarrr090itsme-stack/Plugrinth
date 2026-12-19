//! A small HTTP server for the MCP "Streamable HTTP" transport.
//!
//! It listens on 127.0.0.1 only, answers `POST /mcp` with JSON (no SSE
//! streams) and needs `Authorization: Bearer <token>` on every request.

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{LazyLock, Mutex, RwLock};
use std::time::Duration;

use anyhow::Context;
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use super::protocol;

const MAX_BODY_BYTES: usize = 1024 * 1024;

struct RunningServer {
    port: u16,
    cancel_tx: oneshot::Sender<()>,
}

static SERVER: Mutex<Option<RunningServer>> = Mutex::new(None);
static TOKEN: LazyLock<RwLock<String>> = LazyLock::new(Default::default);

pub fn running_port() -> Option<u16> {
    SERVER.lock().unwrap().as_ref().map(|server| server.port)
}

pub fn set_token(token: &str) {
    *TOKEN.write().unwrap() = token.to_string();
}

/// Starts the server on `port`, or does nothing if it already runs there.
pub async fn start(port: u16) -> anyhow::Result<()> {
    if running_port() == Some(port) {
        return Ok(());
    }
    stop();

    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let listener = TcpListener::bind(address).await.with_context(|| {
        format!("could not listen on port {port}; is another program using it?")
    })?;
    let (cancel_tx, cancel_rx) = oneshot::channel();
    tokio::spawn(accept_loop(listener, cancel_rx));
    *SERVER.lock().unwrap() = Some(RunningServer { port, cancel_tx });
    tracing::info!("MCP server listening on http://{address}/mcp");
    Ok(())
}

pub fn stop() {
    if let Some(server) = SERVER.lock().unwrap().take() {
        let _ = server.cancel_tx.send(());
        tracing::info!("MCP server stopped");
    }
    super::approval::deny_all();
}

async fn accept_loop(
    listener: TcpListener,
    mut cancel_rx: oneshot::Receiver<()>,
) {
    loop {
        let socket = tokio::select! {
            biased;
            _ = &mut cancel_rx => break,
            accepted = listener.accept() => match accepted {
                Ok((socket, _)) => socket,
                Err(e) => {
                    tracing::warn!("MCP server could not accept a connection: {e}");
                    continue;
                }
            }
        };
        tokio::spawn(async move {
            if let Err(e) = hyper::server::conn::http1::Builder::new()
                .header_read_timeout(Duration::from_secs(10))
                .timer(TokioTimer::new())
                .serve_connection(
                    TokioIo::new(socket),
                    hyper::service::service_fn(handle),
                )
                .await
            {
                tracing::debug!("MCP connection ended with an error: {e}");
            }
        });
    }
}

type HttpResponse = Response<Full<Bytes>>;

async fn handle(
    request: Request<Incoming>,
) -> Result<HttpResponse, hyper::http::Error> {
    if running_port().is_none() {
        return text(StatusCode::SERVICE_UNAVAILABLE, "The MCP server is off.");
    }
    if request.uri().path() != "/mcp" {
        return text(StatusCode::NOT_FOUND, "Not found. Use /mcp.");
    }
    if !origin_allowed(&request) {
        return text(StatusCode::FORBIDDEN, "This origin is not allowed.");
    }
    if !authorized(&request) {
        return Response::builder()
            .status(StatusCode::UNAUTHORIZED)
            .header("WWW-Authenticate", "Bearer")
            .body(Full::new(Bytes::from_static(
                b"Missing or wrong token. Copy the token from Plugrinth: Settings > AI assistants.",
            )));
    }
    if request.method() != Method::POST {
        return Response::builder()
            .status(StatusCode::METHOD_NOT_ALLOWED)
            .header("Allow", "POST")
            .body(Full::default());
    }

    let session_id = request
        .headers()
        .get("mcp-session-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);

    let body = match Limited::new(request.into_body(), MAX_BODY_BYTES)
        .collect()
        .await
    {
        Ok(body) => body.to_bytes(),
        Err(_) => {
            return text(
                StatusCode::PAYLOAD_TOO_LARGE,
                "Request is too large.",
            );
        }
    };

    let reply = protocol::handle_body(&body, session_id.as_deref()).await;
    let mut response = Response::builder();
    if let Some(new_session) = &reply.new_session_id {
        response = response.header("Mcp-Session-Id", new_session);
    }
    match reply.body {
        Some(json) => response
            .status(StatusCode::OK)
            .header("Content-Type", "application/json")
            .body(Full::new(Bytes::from(json))),
        None => response.status(StatusCode::ACCEPTED).body(Full::default()),
    }
}

fn text(
    status: StatusCode,
    message: &'static str,
) -> Result<HttpResponse, hyper::http::Error> {
    Response::builder()
        .status(status)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(Full::new(Bytes::from_static(message.as_bytes())))
}

/// Blocks web pages from talking to the server (DNS rebinding). Programs
/// like Claude Code send no `Origin` header.
fn origin_allowed(request: &Request<Incoming>) -> bool {
    let Some(origin) = request.headers().get("origin") else {
        return true;
    };
    let Ok(origin) = origin.to_str() else {
        return false;
    };
    ["http://127.0.0.1", "http://localhost"]
        .iter()
        .any(|allowed| {
            origin == *allowed
                || origin
                    .strip_prefix(allowed)
                    .is_some_and(|rest| rest.starts_with(':'))
        })
}

fn authorized(request: &Request<Incoming>) -> bool {
    let Some(value) = request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let Some(given) = value
        .strip_prefix("Bearer ")
        .or_else(|| value.strip_prefix("bearer "))
    else {
        return false;
    };
    let expected = TOKEN.read().unwrap();
    !expected.is_empty()
        && constant_time_eq(given.trim().as_bytes(), expected.as_bytes())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}
