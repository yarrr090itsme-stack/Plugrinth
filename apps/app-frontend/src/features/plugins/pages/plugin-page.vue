<script setup lang="ts">
import { defineMessages, useVIntl } from '@modrinth/ui'
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { useRoute } from 'vue-router'

import { callPluginCode, findPluginPage, type PluginPage } from '../plugin-host'

const { formatMessage } = useVIntl()
const route = useRoute()

const messages = defineMessages({
	notAvailable: {
		id: 'app.plugins.page.not-available',
		defaultMessage:
			'This page is not available. The plugin that adds it may be turned off or still loading.',
	},
})

const container = ref<HTMLElement | null>(null)
const page = computed(() =>
	findPluginPage(String(route.params.pluginId ?? ''), String(route.params.route ?? '')),
)

let cleanup: (() => unknown) | null = null
let renderedPage: PluginPage | null = null

function runCleanup() {
	if (cleanup && renderedPage) {
		callPluginCode(renderedPage.pluginId, `page "${renderedPage.route}" cleanup`, cleanup)
	}
	cleanup = null
	renderedPage = null
}

async function renderPage() {
	runCleanup()
	await nextTick()
	const target = container.value
	if (!target) return
	target.replaceChildren()

	const current = page.value
	if (!current) return
	renderedPage = current
	const result = callPluginCode(
		current.pluginId,
		`page "${current.route}" render`,
		current.render,
		target,
	)
	const setCleanup = (value: unknown) => {
		if (typeof value === 'function' && renderedPage === current) cleanup = value as () => unknown
	}
	if (result instanceof Promise) result.then(setCleanup)
	else setCleanup(result)
}

watch(page, renderPage, { immediate: true, flush: 'post' })
onBeforeUnmount(runCleanup)
</script>

<template>
	<div class="flex flex-col gap-4 p-6">
		<h1 v-if="page" class="m-0 text-2xl font-extrabold text-contrast">{{ page.title }}</h1>
		<p v-else class="m-0 text-secondary">{{ formatMessage(messages.notAvailable) }}</p>
		<div ref="container" class="plugin-page-content" />
	</div>
</template>
