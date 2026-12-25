<script setup lang="ts">
import Wordmark from '@/assets/branding/curserinth-logo.svg?component'
import Mark from '@/assets/branding/curserinth-mark.svg?component'

defineProps<{ compact?: boolean }>()
</script>

<template>
	<component :is="compact ? Mark : Wordmark" />
</template>
