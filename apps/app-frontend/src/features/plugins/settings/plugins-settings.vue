<script setup lang="ts">
import {
	FolderOpenIcon,
	RefreshCwIcon,
	ShieldAlertIcon,
	TrashIcon,
	TriangleAlertIcon,
} from '@modrinth/assets'
import { Button, defineMessages, injectNotificationManager, Toggle, useVIntl } from '@modrinth/ui'
import { ref } from 'vue'

import { openPath } from '@/helpers/utils.js'
import { getPluginsFolder } from '@/platform/app-lib/plugins/commands'

import {
	clearPluginErrors,
	disablePlugin,
	enablePlugin,
	needsApproval,
	type PluginEntry,
	pluginState,
	reloadPlugins,
} from '../plugin-host'
import { pluginPermissionMessage } from '../plugin-permissions'

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()

/** The plugin whose permissions are shown for approval. */
const approving = ref<string | null>(null)
const busy = ref<string | null>(null)

const messages = defineMessages({
	title: {
		id: 'app.plugins.settings.title',
		defaultMessage: 'Plugins',
	},
	description: {
		id: 'app.plugins.settings.description',
		defaultMessage:
			'Plugins add features to Plugrinth. Put each plugin in its own folder inside the plugins folder, then reload.',
	},
	warning: {
		id: 'app.plugins.settings.warning',
		defaultMessage:
			'Plugins run inside the app. Only install plugins from people you trust: permissions limit what the plugin API offers, but cannot fully stop a harmful plugin.',
	},
	openFolder: {
		id: 'app.plugins.settings.open-folder',
		defaultMessage: 'Open plugins folder',
	},
	reload: {
		id: 'app.plugins.settings.reload',
		defaultMessage: 'Reload plugins',
	},
	empty: {
		id: 'app.plugins.settings.empty',
		defaultMessage: 'No plugins found. Add a plugin folder to the plugins folder and reload.',
	},
	listError: {
		id: 'app.plugins.settings.list-error',
		defaultMessage: 'Could not read the plugins folder: {error}',
	},
	builtin: {
		id: 'app.plugins.settings.builtin',
		defaultMessage: 'Built-in',
	},
	byAuthor: {
		id: 'app.plugins.settings.by-author',
		defaultMessage: 'v{version} by {author}',
	},
	statusInvalid: {
		id: 'app.plugins.settings.status.invalid',
		defaultMessage: 'Invalid',
	},
	statusDisabled: {
		id: 'app.plugins.settings.status.disabled',
		defaultMessage: 'Off',
	},
	statusNeedsApproval: {
		id: 'app.plugins.settings.status.needs-approval',
		defaultMessage: 'Needs approval',
	},
	statusLoading: {
		id: 'app.plugins.settings.status.loading',
		defaultMessage: 'Loading',
	},
	statusRunning: {
		id: 'app.plugins.settings.status.running',
		defaultMessage: 'Running',
	},
	statusFailed: {
		id: 'app.plugins.settings.status.failed',
		defaultMessage: 'Failed to start',
	},
	invalidTitle: {
		id: 'app.plugins.settings.invalid-title',
		defaultMessage: 'This plugin cannot be loaded:',
	},
	permissionsTitle: {
		id: 'app.plugins.settings.permissions-title',
		defaultMessage: 'Permissions',
	},
	noPermissions: {
		id: 'app.plugins.settings.no-permissions',
		defaultMessage: 'This plugin does not ask for any permissions.',
	},
	approveTitle: {
		id: 'app.plugins.settings.approve-title',
		defaultMessage: '{name} asks for these permissions:',
	},
	approveNewTitle: {
		id: 'app.plugins.settings.approve-new-title',
		defaultMessage: '{name} was updated and asks for new permissions:',
	},
	allow: {
		id: 'app.plugins.settings.allow',
		defaultMessage: 'Allow and turn on',
	},
	cancel: {
		id: 'app.plugins.settings.cancel',
		defaultMessage: 'Cancel',
	},
	errorsTitle: {
		id: 'app.plugins.settings.errors-title',
		defaultMessage: 'Errors',
	},
	clearErrors: {
		id: 'app.plugins.settings.clear-errors',
		defaultMessage: 'Clear errors',
	},
})

const statusMessages = {
	invalid: messages.statusInvalid,
	disabled: messages.statusDisabled,
	'needs-approval': messages.statusNeedsApproval,
	loading: messages.statusLoading,
	running: messages.statusRunning,
	failed: messages.statusFailed,
}

function isOn(plugin: PluginEntry) {
	return plugin.info.enabled && plugin.status !== 'invalid'
}

function permissionLabel(permission: string) {
	const message = pluginPermissionMessage(permission)
	return message ? formatMessage(message) : permission
}

async function run(id: string, action: () => Promise<void>) {
	busy.value = id
	try {
		await action()
	} catch (error) {
		handleError(error as Error)
	} finally {
		busy.value = null
	}
}

function onToggle(plugin: PluginEntry, on: boolean) {
	if (!on) {
		approving.value = null
		run(plugin.id, () => disablePlugin(plugin.id))
	} else if (needsApproval(plugin.info)) {
		// Show the permissions before the first start, and again when a new
		// version asks for more.
		approving.value = plugin.id
	} else {
		run(plugin.id, () => enablePlugin(plugin.id))
	}
}

function approve(plugin: PluginEntry) {
	approving.value = null
	run(plugin.id, () => enablePlugin(plugin.id))
}

function newPermissions(plugin: PluginEntry) {
	const granted = new Set(plugin.info.granted_permissions)
	return (plugin.info.manifest?.permissions ?? []).filter((p) => !granted.has(p))
}

async function openFolder() {
	try {
		await openPath(await getPluginsFolder())
	} catch (error) {
		handleError(error as Error)
	}
}

function reload() {
	approving.value = null
	reloadPlugins().catch((error) => handleError(error as Error))
}
</script>

<template>
	<div class="flex flex-col gap-4">
		<div class="flex flex-col gap-2.5">
			<h2 class="m-0 text-lg font-semibold text-contrast">{{ formatMessage(messages.title) }}</h2>
			<p class="m-0 leading-tight text-secondary">{{ formatMessage(messages.description) }}</p>
			<p class="m-0 flex items-start gap-2 leading-tight text-brand-orange">
				<ShieldAlertIcon class="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
				{{ formatMessage(messages.warning) }}
			</p>
			<div class="flex flex-wrap gap-2">
				<Button @click="openFolder">
					<FolderOpenIcon aria-hidden="true" />
					{{ formatMessage(messages.openFolder) }}
				</Button>
				<Button :disabled="pluginState.loading" @click="reload">
					<RefreshCwIcon :class="{ 'animate-spin': pluginState.loading }" aria-hidden="true" />
					{{ formatMessage(messages.reload) }}
				</Button>
			</div>
		</div>

		<p v-if="pluginState.listError" class="m-0 text-brand-red">
			{{ formatMessage(messages.listError, { error: pluginState.listError }) }}
		</p>
		<p
			v-else-if="pluginState.plugins.length === 0 && !pluginState.loading"
			class="m-0 text-secondary"
		>
			{{ formatMessage(messages.empty) }}
		</p>

		<div
			v-for="plugin in pluginState.plugins"
			:key="plugin.info.folder"
			class="flex flex-col gap-3 rounded-2xl border border-solid border-surface-5 bg-bg p-4"
		>
			<div class="flex items-start gap-3">
				<div class="flex min-w-0 grow flex-col gap-1">
					<div class="flex flex-wrap items-center gap-2">
						<span class="text-base font-semibold text-contrast">
							{{ plugin.info.manifest?.name || plugin.info.folder }}
						</span>
						<span
							class="rounded-full px-2 py-0.5 text-xs font-semibold"
							:class="{
								'bg-brand-highlight text-brand': plugin.status === 'running',
								'bg-button-bg text-secondary':
									plugin.status === 'disabled' || plugin.status === 'loading',
								'bg-highlight-orange text-brand-orange': plugin.status === 'needs-approval',
								'bg-highlight-red text-brand-red':
									plugin.status === 'invalid' || plugin.status === 'failed',
							}"
						>
							{{ formatMessage(statusMessages[plugin.status]) }}
						</span>
						<span
							v-if="plugin.info.builtin"
							class="rounded-full bg-button-bg px-2 py-0.5 text-xs font-semibold text-secondary"
						>
							{{ formatMessage(messages.builtin) }}
						</span>
					</div>
					<span v-if="plugin.info.manifest" class="text-sm text-secondary">
						{{
							formatMessage(messages.byAuthor, {
								version: plugin.info.manifest.version,
								author: plugin.info.manifest.author,
							})
						}}
						· <code>{{ plugin.id }}</code>
					</span>
					<p v-if="plugin.info.manifest?.description" class="m-0 text-sm leading-tight">
						{{ plugin.info.manifest.description }}
					</p>
				</div>
				<Toggle
					:model-value="isOn(plugin)"
					:disabled="plugin.status === 'invalid' || busy === plugin.id"
					:aria-label="plugin.info.manifest?.name || plugin.info.folder"
					@update:model-value="onToggle(plugin, $event)"
				/>
			</div>

			<div v-if="plugin.info.errors.length > 0" class="flex flex-col gap-1 text-sm text-brand-red">
				<span class="font-semibold">{{ formatMessage(messages.invalidTitle) }}</span>
				<ul class="m-0 pl-5">
					<li v-for="error in plugin.info.errors" :key="error">{{ error }}</li>
				</ul>
			</div>

			<div
				v-if="approving === plugin.id || plugin.status === 'needs-approval'"
				class="flex flex-col gap-2 rounded-xl border border-solid border-brand-orange bg-highlight-orange p-3"
			>
				<span class="font-semibold text-contrast">
					{{
						formatMessage(
							plugin.info.granted_permissions.length > 0
								? messages.approveNewTitle
								: messages.approveTitle,
							{ name: plugin.info.manifest?.name ?? plugin.id },
						)
					}}
				</span>
				<ul v-if="newPermissions(plugin).length > 0" class="m-0 pl-5 text-sm">
					<li v-for="permission in newPermissions(plugin)" :key="permission">
						{{ permissionLabel(permission) }} <code>{{ permission }}</code>
					</li>
				</ul>
				<div class="flex gap-2">
					<Button
						type="colored"
						color="brand"
						:disabled="busy === plugin.id"
						@click="approve(plugin)"
					>
						{{ formatMessage(messages.allow) }}
					</Button>
					<Button v-if="approving === plugin.id" @click="approving = null">
						{{ formatMessage(messages.cancel) }}
					</Button>
				</div>
			</div>

			<details v-if="plugin.info.manifest" class="text-sm">
				<summary class="cursor-pointer text-secondary">
					{{ formatMessage(messages.permissionsTitle) }}
				</summary>
				<ul v-if="plugin.info.manifest.permissions.length > 0" class="m-0 mt-1 pl-5">
					<li v-for="permission in plugin.info.manifest.permissions" :key="permission">
						{{ permissionLabel(permission) }} <code>{{ permission }}</code>
					</li>
				</ul>
				<p v-else class="m-0 mt-1 text-secondary">{{ formatMessage(messages.noPermissions) }}</p>
			</details>

			<div v-if="plugin.runtimeErrors.length > 0" class="flex flex-col gap-1 text-sm">
				<div class="flex items-center gap-2 font-semibold text-brand-red">
					<TriangleAlertIcon class="h-4 w-4" aria-hidden="true" />
					{{ formatMessage(messages.errorsTitle) }}
				</div>
				<ul class="m-0 flex flex-col gap-1 pl-5">
					<li v-for="(error, index) in plugin.runtimeErrors" :key="index">
						<span class="text-secondary">
							{{ new Date(error.time).toLocaleTimeString() }} · {{ error.where }}:
						</span>
						<span class="text-brand-red">{{ error.message }}</span>
					</li>
				</ul>
				<Button class="w-fit" @click="clearPluginErrors(plugin.id)">
					<TrashIcon aria-hidden="true" />
					{{ formatMessage(messages.clearErrors) }}
				</Button>
			</div>
		</div>
	</div>
</template>
