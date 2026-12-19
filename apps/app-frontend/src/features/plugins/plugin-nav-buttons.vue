<script setup lang="ts">
import NavButton from '@/components/ui/NavButton.vue'

import { pluginState } from './plugin-host'
</script>

<template>
	<NavButton
		v-for="button in pluginState.sidebarButtons"
		:key="button.key"
		v-tooltip.right="button.name"
		:to="button.onClick"
	>
		<component :is="button.icon" />
	</NavButton>
</template>
