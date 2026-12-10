<script setup lang="ts">
import { computed } from 'vue'
import { IconAlertTriangle, IconCircleCheckFilled, IconFlask, IconInfoCircle, IconMinus } from '@tabler/icons-vue'

/**
 * A support status in a table cell. `ok`: tested or validated; `experimental`: implemented, off
 * unless experimental backends are on; `unverified`: implemented, not yet verified; `info`:
 * reported only; `no`: not available. The text after it (the slot) says the details.
 */
const props = defineProps<{ kind: 'ok' | 'experimental' | 'unverified' | 'info' | 'no' }>()
const LABELS = { ok: 'Supported', experimental: 'Experimental', unverified: 'Not yet verified', info: 'Information', no: 'Not available' }
const ICONS = { ok: IconCircleCheckFilled, experimental: IconFlask, unverified: IconAlertTriangle, info: IconInfoCircle, no: IconMinus }
const icon = computed(() => ICONS[props.kind])
</script>

<template>
  <span class="sl-status" :class="`sl-status-${kind}`">
    <component :is="icon" :size="17" stroke-width="2" role="img" :aria-label="LABELS[kind]" />
    <span v-if="$slots.default" class="sl-status-text"><slot /></span>
  </span>
</template>
