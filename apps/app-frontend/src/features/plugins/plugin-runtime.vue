<script setup lang="ts">
/**
 * Starts the plugin host and connects it to app services and app events.
 * Renders nothing. Mounted once by App.vue.
 */
import { injectNotificationManager } from '@modrinth/ui'
import { onMounted } from 'vue'
import { useRouter } from 'vue-router'

import { useAppEvent } from '@/composables/use-app-event'
import { list as listInstances } from '@/helpers/instance'

import {
	configurePluginHost,
	dispatchPluginEvent,
	hasPluginEventHandlers,
	type PluginInstance,
	reloadPlugins,
} from './plugin-host'
import type { PluginEventName } from './plugin-permissions'

const router = useRouter()
const { addNotification } = injectNotificationManager()

async function getPluginInstances(): Promise<PluginInstance[]> {
	const instances = await listInstances()
	return instances.map((instance) => ({
		id: instance.id,
		name: instance.name,
		gameVersion: instance.game_version,
		loader: instance.loader,
		loaderVersion: instance.loader_version ?? null,
		lastPlayed: instance.last_played ? String(instance.last_played) : null,
	}))
}

async function getInstanceName(instanceId: string): Promise<string | null> {
	try {
		const instances = await getPluginInstances()
		return instances.find((instance) => instance.id === instanceId)?.name ?? null
	} catch {
		return null
	}
}

configurePluginHost({
	notify: (title, text) => addNotification({ title, text, type: 'info' }),
	listInstances: getPluginInstances,
	openRoute: (path) => {
		router.push(path)
	},
	currentPath: () => router.currentRoute.value.path,
})

async function sendInstanceEvent(event: PluginEventName, instanceId: string, extra = {}) {
	if (!hasPluginEventHandlers(event)) return
	const instanceName = await getInstanceName(instanceId)
	dispatchPluginEvent(event, { instanceId, instanceName, ...extra })
}

useAppEvent('process', (payload) => {
	if (payload.event === 'launched') {
		sendInstanceEvent('instance:launch', payload.instance_id)
	} else if (payload.event === 'finished') {
		sendInstanceEvent('instance:exit', payload.instance_id)
	}
})

useAppEvent('instance', (payload) => {
	if (payload.event === 'content_install_finished') {
		sendInstanceEvent('mod:installed', payload.instance_id, { projectIds: payload.project_ids })
	}
})

onMounted(() => {
	reloadPlugins()
})
</script>

<template>
	<template v-if="false" />
</template>
