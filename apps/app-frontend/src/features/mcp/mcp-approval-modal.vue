<script setup lang="ts">
/**
 * Starts the MCP server (if it is turned on) and asks the user to allow or
 * deny each change an AI assistant wants to make. Mounted once by App.vue.
 */
import { BotIcon, CheckIcon, XIcon } from '@modrinth/assets'
import { Button, defineMessages, NewModal, useVIntl } from '@modrinth/ui'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'

import {
	answerMcpApproval,
	getMcpStatus,
	type McpApprovalRequest,
	onMcpApprovalClosed,
	onMcpApprovalRequest,
} from '@/platform/app-lib/mcp/commands'

const { formatMessage } = useVIntl()

const messages = defineMessages({
	header: {
		id: 'app.mcp.approval.header',
		defaultMessage: 'An AI assistant wants to make a change',
	},
	asking: {
		id: 'app.mcp.approval.asking',
		defaultMessage: '{client} is asking:',
	},
	waiting: {
		id: 'app.mcp.approval.waiting',
		defaultMessage:
			'{count, plural, one {# more request is waiting} other {# more requests are waiting}}',
	},
	allow: {
		id: 'app.mcp.approval.allow',
		defaultMessage: 'Allow',
	},
	deny: {
		id: 'app.mcp.approval.deny',
		defaultMessage: 'Deny',
	},
})

const modal = ref<InstanceType<typeof NewModal>>()
const queue = ref<McpApprovalRequest[]>([])
const current = computed(() => queue.value[0] ?? null)
const unlisteners: UnlistenFn[] = []
/** Set while the modal closes because of an answer, so closing doesn't answer twice. */
let answering = false

async function answer(approved: boolean) {
	const request = current.value
	if (!request) return
	answering = true
	queue.value.shift()
	try {
		await answerMcpApproval(request.id, approved)
	} catch (error) {
		console.error('[MCP] Could not send the answer', error)
	} finally {
		answering = false
	}
}

const isOpen = ref(false)

function onHide() {
	isOpen.value = false
	if (!answering && current.value) answer(false)
}

watch(
	() => [current.value?.id, isOpen.value] as const,
	async ([id, open]) => {
		await nextTick()
		if (id && !open) {
			isOpen.value = true
			modal.value?.show()
		} else if (!id && open) {
			modal.value?.hide()
		}
	},
)

onMounted(async () => {
	unlisteners.push(
		await onMcpApprovalRequest((request) => queue.value.push(request)),
		await onMcpApprovalClosed((id) => {
			queue.value = queue.value.filter((request) => request.id !== id)
		}),
	)
	try {
		await getMcpStatus()
	} catch (error) {
		console.error('[MCP] Could not start the MCP server', error)
	}
})

onUnmounted(() => {
	for (const unlisten of unlisteners.splice(0)) unlisten()
})
</script>

<template>
	<NewModal
		ref="modal"
		:header="formatMessage(messages.header)"
		:on-hide="onHide"
		max-width="520px"
	>
		<div v-if="current" class="flex flex-col gap-3">
			<div class="flex items-center gap-2 text-secondary">
				<BotIcon class="h-5 w-5 shrink-0" aria-hidden="true" />
				<span>{{ formatMessage(messages.asking, { client: current.client }) }}</span>
			</div>
			<span class="text-lg font-semibold text-contrast">{{ current.title }}</span>
			<ul
				v-if="current.items.length > 0"
				class="m-0 flex max-h-[240px] flex-col gap-1 overflow-y-auto rounded-xl bg-bg p-3 pl-8"
			>
				<li v-for="(item, index) in current.items" :key="index">{{ item }}</li>
			</ul>
			<span v-if="queue.length > 1" class="text-sm text-secondary">
				{{ formatMessage(messages.waiting, { count: queue.length - 1 }) }}
			</span>
		</div>

		<template #actions>
			<div class="flex justify-end gap-2">
				<Button type="outlined" @click="answer(false)">
					<XIcon aria-hidden="true" />
					{{ formatMessage(messages.deny) }}
				</Button>
				<Button type="colored" color="brand" @click="answer(true)">
					<CheckIcon aria-hidden="true" />
					{{ formatMessage(messages.allow) }}
				</Button>
			</div>
		</template>
	</NewModal>
</template>
