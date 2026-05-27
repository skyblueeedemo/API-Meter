<template>
  <nav class="provider-strip" aria-label="服务商">
    <button
      v-for="provider in providers"
      :key="provider.id"
      class="provider-tab"
      :class="{ active: provider.id === store.currentProvider }"
      type="button"
      @click="store.setProvider(provider.id)"
    >
      <span>{{ provider.name }}</span>
      <small>{{ provider.description }}</small>
      <b v-if="provider.status === 'planned'">规划</b>
    </button>
  </nav>
</template>

<script setup lang="ts">
import { providers, useBalanceStore } from '../stores/balance'

const store = useBalanceStore()
</script>
