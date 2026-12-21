import { defineMessages, type MessageDescriptor } from '@modrinth/ui'

/** Permissions a plugin can ask for. Must match KNOWN_PERMISSIONS in app-lib. */
export type PluginPermission =
	| 'ui.sidebar'
	| 'ui.pages'
	| 'ui.notify'
	| 'events.instance'
	| 'events.mods'
	| 'storage'
	| 'instances.read'
	| 'ui.theme'

export type PluginEventName = 'instance:launch' | 'instance:exit' | 'mod:installed'

/** Which permission a plugin needs to listen to each event. */
export const pluginEventPermissions: Record<PluginEventName, PluginPermission> = {
	'instance:launch': 'events.instance',
	'instance:exit': 'events.instance',
	'mod:installed': 'events.mods',
}

const permissionMessages = defineMessages({
	'ui.sidebar': {
		id: 'app.plugins.permission.ui-sidebar',
		defaultMessage: 'Add buttons to the sidebar',
	},
	'ui.pages': {
		id: 'app.plugins.permission.ui-pages',
		defaultMessage: 'Add its own pages to the app',
	},
	'ui.notify': {
		id: 'app.plugins.permission.ui-notify',
		defaultMessage: 'Show notifications',
	},
	'events.instance': {
		id: 'app.plugins.permission.events-instance',
		defaultMessage: 'Know when you start or close the game',
	},
	'events.mods': {
		id: 'app.plugins.permission.events-mods',
		defaultMessage: 'Know when content is installed into an instance',
	},
	storage: {
		id: 'app.plugins.permission.storage',
		defaultMessage: 'Save its own settings and data',
	},
	'instances.read': {
		id: 'app.plugins.permission.instances-read',
		defaultMessage: 'See your instances (names, game versions and loaders)',
	},
	'ui.theme': {
		id: 'app.plugins.permission.ui-theme',
		defaultMessage: 'Change how the app looks (colors, background and styles)',
	},
})

export function pluginPermissionMessage(permission: string): MessageDescriptor | null {
	return Object.hasOwn(permissionMessages, permission)
		? (permissionMessages as Record<string, MessageDescriptor>)[permission]
		: null
}
