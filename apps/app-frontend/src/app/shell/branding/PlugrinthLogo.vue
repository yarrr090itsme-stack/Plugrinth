<script setup lang="ts">
import plugrinthIcon from '@/assets/plugrinth-icon.svg?url'

withDefaults(defineProps<{ withText?: boolean }>(), { withText: false })
</script>

<template>
	<span class="inline-flex items-center gap-2">
		<img :src="plugrinthIcon" alt="" class="h-full w-auto aspect-square pointer-events-none" />
		<span v-if="withText" class="font-bold leading-none text-contrast">Plugrinth</span>
	</span>
</template>
