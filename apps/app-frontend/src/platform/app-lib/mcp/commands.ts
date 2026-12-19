import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

/** State of the MCP server that AI assistants connect to. */
export interface McpStatus {
	enabled: boolean
	running: boolean
	port: number
	url: string
	token: string
	/** Why the server could not start, if it couldn't. */
	error: string | null
}

/** A change an AI assistant wants to make, waiting for the user's answer. */
export interface McpApprovalRequest {
	id: string
	/** The name the AI client gave itself, for example "claude-code". */
	client: string
	title: string
	items: string[]
}

/** Returns the server state and starts the server if it is turned on. */
export function getMcpStatus(): Promise<McpStatus> {
	return invoke('plugin:mcp|mcp_get_status')
}

export function setMcpEnabled(enabled: boolean): Promise<McpStatus> {
	return invoke('plugin:mcp|mcp_set_enabled', { enabled })
}

export function regenerateMcpToken(): Promise<McpStatus> {
	return invoke('plugin:mcp|mcp_regenerate_token')
}

export function answerMcpApproval(id: string, approved: boolean): Promise<boolean> {
	return invoke('plugin:mcp|mcp_answer_approval', { id, approved })
}

export function onMcpApprovalRequest(
	handler: (request: McpApprovalRequest) => void,
): Promise<UnlistenFn> {
	return listen<McpApprovalRequest>('mcp-approval-request', (event) => handler(event.payload))
}

/** Fires when a request stops waiting without an answer (timeout or server off). */
export function onMcpApprovalClosed(handler: (id: string) => void): Promise<UnlistenFn> {
	return listen<{ id: string }>('mcp-approval-closed', (event) => handler(event.payload.id))
}
