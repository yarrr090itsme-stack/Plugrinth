/**
 * Plugrinth plugin host.
 *
 * Loads the enabled plugins found by the plugin manager in app-lib, gives
 * each one its own API object and keeps track of everything a plugin added
 * (sidebar buttons, pages, event handlers), so it can be removed again.
 *
 * Plugins run in the main window, so they are not isolated from the app.
 * The API only hands out what a plugin's permissions allow, and every call
 * into plugin code is wrapped so that a failing plugin cannot break the app.
 */
import type { Component } from 'vue'
import { markRaw, reactive } from 'vue'

import {
	getPluginStorageValue,
	listPlugins,
	type PluginInfo,
	type PluginManifest,
	readPluginEntry,
	setPluginEnabled,
	setPluginStorageValue,
} from '@/platform/app-lib/plugins/commands'

import { resolvePluginIcon } from './plugin-icons'
import { type PluginEventName, pluginEventPermissions } from './plugin-permissions'

export type PluginStatus =
	/** plugin.json is missing or invalid */
	| 'invalid'
	| 'disabled'
	/** enabled, but asks for permissions the user has not approved yet */
	| 'needs-approval'
	| 'loading'
	| 'running'
	/** main.js could not be loaded or its activate function threw */
	| 'failed'

export interface PluginRuntimeError {
	time: number
	where: string
	message: string
}

export interface PluginEntry {
	/** The manifest id, or the folder name if there is no valid manifest. */
	id: string
	info: PluginInfo
	status: PluginStatus
	loadError: string | null
	runtimeErrors: PluginRuntimeError[]
}

export interface PluginSidebarButton {
	key: string
	pluginId: string
	name: string
	icon: Component
	onClick: () => unknown
}

export interface PluginPage {
	pluginId: string
	route: string
	title: string
	render: (container: HTMLElement) => unknown
}

/** A read-only copy of an instance, as plugins see it. */
export interface PluginInstance {
	id: string
	name: string
	gameVersion: string
	loader: string
	loaderVersion: string | null
	lastPlayed: string | null
}

/** App services the host needs. PluginHost.vue provides them. */
export interface PluginHostServices {
	notify: (title: string, text: string) => void
	listInstances: () => Promise<PluginInstance[]>
	openRoute: (path: string) => void
	currentPath: () => string
}

interface LoadedPlugin {
	id: string
	active: boolean
	disposers: Array<() => void>
	deactivate: (() => unknown) | null
}

interface EventHandlerEntry {
	pluginId: string
	handler: (payload: unknown) => unknown
}

const MAX_RUNTIME_ERRORS = 20
const MAX_SIDEBAR_BUTTONS_PER_PLUGIN = 5
const MAX_PAGES_PER_PLUGIN = 10
/** Room for a theme with a background picture inlined as a data: URL. */
const MAX_STYLE_CHARS = 3_000_000
const ROUTE_PATTERN = /^[a-z0-9][a-z0-9-]{0,63}$/

export const pluginState = reactive({
	plugins: [] as PluginEntry[],
	sidebarButtons: [] as PluginSidebarButton[],
	pages: [] as PluginPage[],
	loading: false,
	listError: null as string | null,
})

const loaded = new Map<string, LoadedPlugin>()
const eventHandlers = new Map<PluginEventName, Set<EventHandlerEntry>>()
let services: PluginHostServices | null = null
let buttonCounter = 0
let reloadQueue: Promise<void> = Promise.resolve()

export function configurePluginHost(hostServices: PluginHostServices) {
	services = hostServices
}

export function pluginPagePath(pluginId: string, route: string) {
	return `/plugin/${pluginId}/${route}`
}

export function findPluginPage(pluginId: string, route: string): PluginPage | undefined {
	return pluginState.pages.find((page) => page.pluginId === pluginId && page.route === route)
}

export function needsApproval(info: PluginInfo): boolean {
	const granted = new Set(info.granted_permissions)
	return (info.manifest?.permissions ?? []).some((permission) => !granted.has(permission))
}

export function errorMessage(error: unknown): string {
	if (error instanceof Error) return error.message
	if (typeof error === 'object' && error !== null && 'message' in error) {
		return String((error as { message: unknown }).message)
	}
	return String(error)
}

/** Unloads every plugin, reads the plugin folder again and loads the enabled plugins. */
export function reloadPlugins(): Promise<void> {
	reloadQueue = reloadQueue.then(doReload, doReload)
	return reloadQueue
}

async function doReload() {
	pluginState.loading = true
	try {
		for (const id of [...loaded.keys()]) unloadPlugin(id)

		let infos: PluginInfo[]
		try {
			infos = await listPlugins()
			pluginState.listError = null
		} catch (error) {
			pluginState.listError = errorMessage(error)
			pluginState.plugins = []
			return
		}

		// Errors stay listed after a reload, until the user clears them.
		const previousErrors = new Map(
			pluginState.plugins.map((plugin) => [plugin.id, plugin.runtimeErrors]),
		)
		pluginState.plugins = infos.map((info) => {
			const id = info.manifest?.id ?? info.folder
			return {
				id,
				info,
				status: statusFor(info),
				loadError: null,
				runtimeErrors: previousErrors.get(id) ?? [],
			}
		})

		for (const entry of pluginState.plugins) {
			if (entry.status === 'loading') await loadPlugin(entry)
		}
	} finally {
		pluginState.loading = false
	}
}

function statusFor(info: PluginInfo): PluginStatus {
	if (info.errors.length > 0 || !info.manifest) return 'invalid'
	if (!info.enabled) return 'disabled'
	if (needsApproval(info)) return 'needs-approval'
	return 'loading'
}

/** Turns a plugin on and loads it. The caller must have shown its permissions to the user. */
export async function enablePlugin(id: string) {
	await setPluginEnabled(id, true)
	await reloadPlugins()
}

export async function disablePlugin(id: string) {
	unloadPlugin(id)
	await setPluginEnabled(id, false)
	await reloadPlugins()
}

export function clearPluginErrors(id: string) {
	const entry = pluginState.plugins.find((plugin) => plugin.id === id)
	if (entry) entry.runtimeErrors = []
}

export function recordPluginError(pluginId: string, where: string, error: unknown) {
	const message = errorMessage(error)
	console.error(`[Plugins] ${pluginId}: ${where}: ${message}`, error)
	const entry = pluginState.plugins.find((plugin) => plugin.id === pluginId)
	if (!entry) return
	entry.runtimeErrors.unshift({ time: Date.now(), where, message })
	entry.runtimeErrors.splice(MAX_RUNTIME_ERRORS)
}

/**
 * Calls plugin code and catches anything it throws, including rejected
 * promises, so one broken plugin cannot break the app.
 */
export function callPluginCode<Args extends unknown[]>(
	pluginId: string,
	where: string,
	fn: (...args: Args) => unknown,
	...args: Args
): unknown {
	try {
		const result = fn(...args)
		if (isPromiseLike(result)) {
			return Promise.resolve(result).catch((error) => {
				recordPluginError(pluginId, where, error)
				return undefined
			})
		}
		return result
	} catch (error) {
		recordPluginError(pluginId, where, error)
		return undefined
	}
}

function isPromiseLike(value: unknown): value is PromiseLike<unknown> {
	return (
		typeof value === 'object' &&
		value !== null &&
		typeof (value as { then?: unknown }).then === 'function'
	)
}

export function hasPluginEventHandlers(event: PluginEventName): boolean {
	return (eventHandlers.get(event)?.size ?? 0) > 0
}

/** Sends an app event to every plugin that subscribed to it. */
export function dispatchPluginEvent(event: PluginEventName, payload: object) {
	const handlers = eventHandlers.get(event)
	if (!handlers) return
	const frozen = deepFreeze(structuredClone(payload))
	for (const { pluginId, handler } of [...handlers]) {
		callPluginCode(pluginId, `events.on("${event}") handler`, handler, frozen)
	}
}

async function loadPlugin(entry: PluginEntry) {
	const manifest = entry.info.manifest as PluginManifest
	const plugin: LoadedPlugin = { id: entry.id, active: true, disposers: [], deactivate: null }
	loaded.set(entry.id, plugin)

	try {
		const code = await readPluginEntry(entry.id)
		const module = await importPluginModule(entry.id, manifest.entry, code)
		const activate = module.default ?? module.activate
		if (typeof activate !== 'function') {
			throw new Error(
				`${manifest.entry} must export a function: "export default function (api) { ... }"`,
			)
		}
		if (typeof module.deactivate === 'function') {
			plugin.deactivate = module.deactivate as () => unknown
		}

		const result = await activate(createPluginApi(entry, plugin))
		if (typeof result === 'function' && !plugin.deactivate) {
			plugin.deactivate = result as () => unknown
		}
		if (plugin.active) entry.status = 'running'
	} catch (error) {
		recordPluginError(entry.id, 'loading', error)
		entry.loadError = errorMessage(error)
		entry.status = 'failed'
		unloadPlugin(entry.id)
	}
}

async function importPluginModule(
	id: string,
	entryFile: string,
	code: string,
): Promise<Record<string, unknown>> {
	// The source URL makes errors and devtools point at the plugin's own file.
	const source = `${code}\n//# sourceURL=plugrinth-plugin://${id}/${entryFile}\n`
	const url = URL.createObjectURL(new Blob([source], { type: 'text/javascript' }))
	try {
		return await import(/* @vite-ignore */ url)
	} finally {
		URL.revokeObjectURL(url)
	}
}

/** Removes everything a plugin added and calls its deactivate function. */
export function unloadPlugin(id: string) {
	const plugin = loaded.get(id)
	if (!plugin) return
	loaded.delete(id)
	plugin.active = false

	if (plugin.deactivate) callPluginCode(id, 'deactivate', plugin.deactivate)
	for (const dispose of plugin.disposers.splice(0)) dispose()

	const entry = pluginState.plugins.find((p) => p.id === id)
	if (entry && entry.status === 'running') entry.status = 'disabled'

	if (services?.currentPath().startsWith(`/plugin/${id}/`)) services.openRoute('/')
}

function createPluginApi(entry: PluginEntry, plugin: LoadedPlugin) {
	const manifest = entry.info.manifest as PluginManifest
	const id = entry.id
	const granted = new Set(entry.info.granted_permissions)

	function check(permission: string, method: string) {
		if (!plugin.active) {
			throw new Error(`${method} cannot be used after the plugin was turned off`)
		}
		if (!granted.has(permission)) {
			throw new Error(
				`${method} needs the "${permission}" permission. Add it to "permissions" in plugin.json.`,
			)
		}
	}

	function track(dispose: () => void): () => void {
		let disposed = false
		const once = () => {
			if (disposed) return
			disposed = true
			const index = plugin.disposers.indexOf(once)
			if (index !== -1) plugin.disposers.splice(index, 1)
			dispose()
		}
		plugin.disposers.push(once)
		return once
	}

	function requireText(value: unknown, what: string, maxLength: number): string {
		if (typeof value !== 'string' || value.trim() === '') {
			throw new TypeError(`${what} must be a non-empty string`)
		}
		if (value.length > maxLength) {
			throw new TypeError(`${what} must be at most ${maxLength} characters`)
		}
		return value
	}

	function requireFunction<T>(value: T, what: string): T {
		if (typeof value !== 'function') throw new TypeError(`${what} must be a function`)
		return value
	}

	/** The plugin's own <style> element, made by the first ui.setStyle call. */
	let styleElement: HTMLStyleElement | null = null
	let removeStyle: (() => void) | null = null

	const ui = Object.freeze({
		addSidebarButton(name: string, icon: string | undefined, onClick: () => unknown) {
			check('ui.sidebar', 'ui.addSidebarButton')
			requireText(name, 'name', 64)
			requireFunction(onClick, 'onClick')
			const count = pluginState.sidebarButtons.filter((b) => b.pluginId === id).length
			if (count >= MAX_SIDEBAR_BUTTONS_PER_PLUGIN) {
				throw new Error(
					`a plugin can add at most ${MAX_SIDEBAR_BUTTONS_PER_PLUGIN} sidebar buttons`,
				)
			}

			const key = `${id}:${++buttonCounter}`
			pluginState.sidebarButtons.push({
				key,
				pluginId: id,
				name,
				icon: markRaw(resolvePluginIcon(icon)),
				onClick: () => callPluginCode(id, `sidebar button "${name}"`, onClick),
			})
			return track(() => {
				const index = pluginState.sidebarButtons.findIndex((b) => b.key === key)
				if (index !== -1) pluginState.sidebarButtons.splice(index, 1)
			})
		},

		addPage(route: string, title: string, render: (container: HTMLElement) => unknown) {
			check('ui.pages', 'ui.addPage')
			if (typeof route !== 'string' || !ROUTE_PATTERN.test(route)) {
				throw new TypeError(
					'route must be 1-64 characters: lowercase letters, digits and "-", for example "my-page"',
				)
			}
			requireText(title, 'title', 64)
			requireFunction(render, 'render')
			if (findPluginPage(id, route)) throw new Error(`page "${route}" was already added`)
			const count = pluginState.pages.filter((p) => p.pluginId === id).length
			if (count >= MAX_PAGES_PER_PLUGIN) {
				throw new Error(`a plugin can add at most ${MAX_PAGES_PER_PLUGIN} pages`)
			}

			pluginState.pages.push({ pluginId: id, route, title, render })
			return track(() => {
				const index = pluginState.pages.findIndex((p) => p.pluginId === id && p.route === route)
				if (index !== -1) pluginState.pages.splice(index, 1)
				if (services?.currentPath() === pluginPagePath(id, route)) services.openRoute('/')
			})
		},

		openPage(route: string) {
			check('ui.pages', 'ui.openPage')
			if (!findPluginPage(id, route)) throw new Error(`page "${route}" does not exist`)
			services?.openRoute(pluginPagePath(id, route))
		},

		notify(text: string) {
			check('ui.notify', 'ui.notify')
			const message = String(text ?? '').slice(0, 500)
			if (message.trim() === '') throw new TypeError('text must not be empty')
			services?.notify(manifest.name, message)
		},

		setStyle(css: string) {
			check('ui.theme', 'ui.setStyle')
			if (typeof css !== 'string') throw new TypeError('css must be a string')
			if (css.length > MAX_STYLE_CHARS) {
				throw new TypeError(`css must be at most ${MAX_STYLE_CHARS} characters`)
			}
			if (!styleElement) {
				const element = document.createElement('style')
				element.dataset.plugrinthPlugin = id
				document.head.appendChild(element)
				styleElement = element
				removeStyle = track(() => {
					element.remove()
					styleElement = null
					removeStyle = null
				})
			}
			styleElement.textContent = css
		},

		clearStyle() {
			check('ui.theme', 'ui.clearStyle')
			removeStyle?.()
		},
	})

	const events = Object.freeze({
		on(event: PluginEventName, handler: (payload: unknown) => unknown) {
			const permission = Object.hasOwn(pluginEventPermissions, event)
				? pluginEventPermissions[event]
				: null
			if (!permission) {
				throw new TypeError(
					`unknown event "${event}"; known events: ${Object.keys(pluginEventPermissions).join(', ')}`,
				)
			}
			check(permission, `events.on("${event}")`)
			requireFunction(handler, 'handler')

			const handlerEntry: EventHandlerEntry = { pluginId: id, handler }
			let handlers = eventHandlers.get(event)
			if (!handlers) {
				handlers = new Set()
				eventHandlers.set(event, handlers)
			}
			handlers.add(handlerEntry)
			return track(() => eventHandlers.get(event)?.delete(handlerEntry))
		},
	})

	const storage = Object.freeze({
		async get(key: string): Promise<unknown> {
			check('storage', 'storage.get')
			requireText(key, 'key', 256)
			return deepFreeze((await getPluginStorageValue(id, key)) ?? null)
		},
		async set(key: string, value: unknown): Promise<void> {
			check('storage', 'storage.set')
			requireText(key, 'key', 256)
			let json: unknown
			try {
				json = value === undefined ? null : JSON.parse(JSON.stringify(value))
			} catch {
				throw new TypeError('value must be JSON (strings, numbers, booleans, arrays, objects)')
			}
			await setPluginStorageValue(id, key, json)
		},
	})

	const instances = Object.freeze({
		async list(): Promise<readonly PluginInstance[]> {
			check('instances.read', 'instances.list')
			if (!services) return []
			return deepFreeze(structuredClone(await services.listInstances()))
		},
	})

	return Object.freeze({
		plugin: Object.freeze({ id, name: manifest.name, version: manifest.version }),
		ui,
		events,
		storage,
		instances,
	})
}

function deepFreeze<T>(value: T): T {
	if (typeof value === 'object' && value !== null && !Object.isFrozen(value)) {
		Object.freeze(value)
		for (const child of Object.values(value)) deepFreeze(child)
	}
	return value
}
