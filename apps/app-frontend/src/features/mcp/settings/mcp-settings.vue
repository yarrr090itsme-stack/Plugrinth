<script setup lang="ts">
import {
	CheckIcon,
	CopyIcon,
	EyeIcon,
	EyeOffIcon,
	RefreshCwIcon,
	ShieldAlertIcon,
} from '@modrinth/assets'
import { Button, defineMessages, injectNotificationManager, Toggle, useVIntl } from '@modrinth/ui'
import { computed, onMounted, ref } from 'vue'

import {
	getMcpStatus,
	type McpStatus,
	regenerateMcpToken,
	setMcpEnabled,
} from '@/platform/app-lib/mcp/commands'

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()

const status = ref<McpStatus | null>(null)
const busy = ref(false)
const showToken = ref(false)
const copied = ref<string | null>(null)

const messages = defineMessages({
	title: {
		id: 'app.mcp.settings.title',
		defaultMessage: 'AI assistants (MCP)',
	},
	description: {
		id: 'app.mcp.settings.description',
		defaultMessage:
			'Let AI assistants like Claude Code or Codex search Modrinth, create instances and install mods for you. Plugrinth asks you before every change.',
	},
	enable: {
		id: 'app.mcp.settings.enable',
		defaultMessage: 'Allow AI assistants to connect',
	},
	enableDescription: {
		id: 'app.mcp.settings.enable-description',
		defaultMessage: 'Only programs on this computer that know the token below can connect.',
	},
	running: {
		id: 'app.mcp.settings.running',
		defaultMessage: 'Running. Keep Plugrinth open while the assistant works.',
	},
	startError: {
		id: 'app.mcp.settings.start-error',
		defaultMessage: 'Could not start: {error}',
	},
	address: {
		id: 'app.mcp.settings.address',
		defaultMessage: 'Address',
	},
	token: {
		id: 'app.mcp.settings.token',
		defaultMessage: 'Token',
	},
	tokenWarning: {
		id: 'app.mcp.settings.token-warning',
		defaultMessage:
			'The token works like a password. Don’t share it or post it online. If it leaks, make a new one.',
	},
	showToken: {
		id: 'app.mcp.settings.show-token',
		defaultMessage: 'Show',
	},
	hideToken: {
		id: 'app.mcp.settings.hide-token',
		defaultMessage: 'Hide',
	},
	newToken: {
		id: 'app.mcp.settings.new-token',
		defaultMessage: 'New token',
	},
	copy: {
		id: 'app.mcp.settings.copy',
		defaultMessage: 'Copy',
	},
	copied: {
		id: 'app.mcp.settings.copied',
		defaultMessage: 'Copied',
	},
	claudeTitle: {
		id: 'app.mcp.settings.claude-title',
		defaultMessage: 'Connect Claude Code',
	},
	claudeDescription: {
		id: 'app.mcp.settings.claude-description',
		defaultMessage: 'Run this command once in a terminal:',
	},
	codexTitle: {
		id: 'app.mcp.settings.codex-title',
		defaultMessage: 'Connect Codex',
	},
	codexDescription: {
		id: 'app.mcp.settings.codex-description',
		defaultMessage: 'Add this to ~/.codex/config.toml:',
	},
	otherTitle: {
		id: 'app.mcp.settings.other-title',
		defaultMessage: 'Other assistants',
	},
	otherDescription: {
		id: 'app.mcp.settings.other-description',
		defaultMessage:
			'Use the address above as a "Streamable HTTP" MCP server and send the token in the header "Authorization: Bearer YOUR_TOKEN".',
	},
	tryIt: {
		id: 'app.mcp.settings.try-it',
		defaultMessage:
			'Then ask, for example: "Make me a Fabric 1.21.4 instance for good performance with Sodium, Lithium and a minimap."',
	},
})

const claudeCommand = computed(() =>
	status.value
		? `claude mcp add --transport http plugrinth ${status.value.url} --header "Authorization: Bearer ${status.value.token}"`
		: '',
)

const codexConfig = computed(() =>
	status.value
		? `[mcp_servers.plugrinth]\nurl = "${status.value.url}"\nhttp_headers = { "Authorization" = "Bearer ${status.value.token}" }\n# Gives you time to answer the approval dialog in Plugrinth.\ntool_timeout_sec = 300`
		: '',
)

const maskedToken = computed(() =>
	status.value ? `${status.value.token.slice(0, 4)}${'•'.repeat(28)}` : '',
)

async function run(action: () => Promise<McpStatus>) {
	busy.value = true
	try {
		status.value = await action()
	} catch (error) {
		handleError(error as Error)
	} finally {
		busy.value = false
	}
}

function onToggle(enabled: boolean) {
	run(() => setMcpEnabled(enabled))
}

function newToken() {
	run(regenerateMcpToken)
}

async function copy(key: string, text: string) {
	try {
		await navigator.clipboard.writeText(text)
		copied.value = key
		setTimeout(() => {
			if (copied.value === key) copied.value = null
		}, 1500)
	} catch (error) {
		handleError(error as Error)
	}
}

onMounted(() => run(getMcpStatus))
</script>

<template>
	<div class="flex flex-col gap-4">
		<div class="flex flex-col gap-2.5">
			<h2 class="m-0 text-lg font-semibold text-contrast">{{ formatMessage(messages.title) }}</h2>
			<p class="m-0 leading-tight text-secondary">{{ formatMessage(messages.description) }}</p>
		</div>

		<div class="flex items-center justify-between gap-4">
			<div class="flex flex-col gap-1">
				<span class="font-semibold text-contrast">{{ formatMessage(messages.enable) }}</span>
				<span class="text-sm text-secondary">{{ formatMessage(messages.enableDescription) }}</span>
			</div>
			<Toggle
				:model-value="status?.enabled ?? false"
				:disabled="busy || !status"
				@update:model-value="onToggle"
			/>
		</div>

		<template v-if="status?.enabled">
			<p v-if="status.error" class="m-0 text-brand-red">
				{{ formatMessage(messages.startError, { error: status.error }) }}
			</p>
			<p v-else-if="status.running" class="m-0 text-brand">
				{{ formatMessage(messages.running) }}
			</p>

			<div class="flex flex-col gap-3 rounded-2xl border border-solid border-surface-5 bg-bg p-4">
				<div class="flex flex-col gap-1">
					<span class="text-sm font-semibold text-secondary">{{
						formatMessage(messages.address)
					}}</span>
					<div class="flex items-center gap-2">
						<code class="min-w-0 grow truncate">{{ status.url }}</code>
						<Button @click="copy('url', status.url)">
							<CheckIcon v-if="copied === 'url'" aria-hidden="true" />
							<CopyIcon v-else aria-hidden="true" />
							{{ formatMessage(copied === 'url' ? messages.copied : messages.copy) }}
						</Button>
					</div>
				</div>

				<div class="flex flex-col gap-1">
					<span class="text-sm font-semibold text-secondary">{{
						formatMessage(messages.token)
					}}</span>
					<div class="flex flex-wrap items-center gap-2">
						<code class="min-w-0 grow truncate">{{ showToken ? status.token : maskedToken }}</code>
						<Button @click="showToken = !showToken">
							<EyeOffIcon v-if="showToken" aria-hidden="true" />
							<EyeIcon v-else aria-hidden="true" />
							{{ formatMessage(showToken ? messages.hideToken : messages.showToken) }}
						</Button>
						<Button @click="copy('token', status.token)">
							<CheckIcon v-if="copied === 'token'" aria-hidden="true" />
							<CopyIcon v-else aria-hidden="true" />
							{{ formatMessage(copied === 'token' ? messages.copied : messages.copy) }}
						</Button>
						<Button :disabled="busy" @click="newToken">
							<RefreshCwIcon aria-hidden="true" />
							{{ formatMessage(messages.newToken) }}
						</Button>
					</div>
					<p class="m-0 flex items-start gap-2 text-sm leading-tight text-brand-orange">
						<ShieldAlertIcon class="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
						{{ formatMessage(messages.tokenWarning) }}
					</p>
				</div>
			</div>

			<div class="flex flex-col gap-2">
				<span class="font-semibold text-contrast">{{ formatMessage(messages.claudeTitle) }}</span>
				<span class="text-sm text-secondary">{{ formatMessage(messages.claudeDescription) }}</span>
				<pre class="m-0 whitespace-pre-wrap break-all rounded-xl bg-bg p-3 text-sm">{{
					claudeCommand
				}}</pre>
				<div>
					<Button @click="copy('claude', claudeCommand)">
						<CheckIcon v-if="copied === 'claude'" aria-hidden="true" />
						<CopyIcon v-else aria-hidden="true" />
						{{ formatMessage(copied === 'claude' ? messages.copied : messages.copy) }}
					</Button>
				</div>
			</div>

			<div class="flex flex-col gap-2">
				<span class="font-semibold text-contrast">{{ formatMessage(messages.codexTitle) }}</span>
				<span class="text-sm text-secondary">{{ formatMessage(messages.codexDescription) }}</span>
				<pre class="m-0 whitespace-pre-wrap break-all rounded-xl bg-bg p-3 text-sm">{{
					codexConfig
				}}</pre>
				<div>
					<Button @click="copy('codex', codexConfig)">
						<CheckIcon v-if="copied === 'codex'" aria-hidden="true" />
						<CopyIcon v-else aria-hidden="true" />
						{{ formatMessage(copied === 'codex' ? messages.copied : messages.copy) }}
					</Button>
				</div>
			</div>

			<div class="flex flex-col gap-1">
				<span class="font-semibold text-contrast">{{ formatMessage(messages.otherTitle) }}</span>
				<span class="text-sm text-secondary">{{ formatMessage(messages.otherDescription) }}</span>
			</div>

			<p class="m-0 text-secondary">{{ formatMessage(messages.tryIt) }}</p>
		</template>
	</div>
</template>
