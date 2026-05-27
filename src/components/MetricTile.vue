<template>
  <div class="metric-tile">
    <span class="metric-label">{{ label }}</span>
    <strong>{{ value }}</strong>
    <small>{{ caption }}</small>
  </div>
</template>

<script setup lang="ts">
defineProps<{
  label: string
  value: string
  caption: string
}>()
</script>
