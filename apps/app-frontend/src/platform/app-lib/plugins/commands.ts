import { invoke } from '@tauri-apps/api/core'

/** Contents of a plugin's `plugin.json`. */
export interface PluginManifest {
	id: string
	name: string
	version: string
	author: string
	description: string
	entry: string
	permissions: string[]
}

/** A plugin folder found by the plugin manager in app-lib. */
export interface PluginInfo {
	folder: string
	path: string
	manifest: PluginManifest | null
	/** Problems with the plugin folder. A plugin with errors is never loaded. */
	errors: string[]
	enabled: boolean
	granted_permissions: string[]
	/** Whether the plugin ships with Plugrinth. */
	builtin: boolean
}

export function listPlugins(): Promise<PluginInfo[]> {
	return invoke('plugin:plugin-manager|plugin_list')
}

export function getPluginsFolder(): Promise<string> {
	return invoke('plugin:plugin-manager|plugin_folder')
}

/** Turning a plugin on grants every permission in its manifest. */
export function setPluginEnabled(id: string, enabled: boolean): Promise<void> {
	return invoke('plugin:plugin-manager|plugin_set_enabled', { id, enabled })
}

export function readPluginEntry(id: string): Promise<string> {
	return invoke('plugin:plugin-manager|plugin_read_entry', { id })
}

export function getPluginStorageValue(id: string, key: string): Promise<unknown> {
	return invoke('plugin:plugin-manager|plugin_storage_get', { id, key })
}

/** Saving `null` or `undefined` removes the key. */
export function setPluginStorageValue(id: string, key: string, value: unknown): Promise<void> {
	return invoke('plugin:plugin-manager|plugin_storage_set', { id, key, value: value ?? null })
}
