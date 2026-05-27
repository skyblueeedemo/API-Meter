<template>
  <section class="panel refresh-panel">
    <div class="panel-heading">
      <div>
        <p class="eyebrow">刷新</p>
        <h2>同步策略</h2>
      </div>
      <n-switch :value="store.autoRefreshSeconds > 0" @update:value="toggleAuto" />
    </div>

    <div class="refresh-actions">
      <n-button type="primary" :loading="store.loading" @click="store.fetchBalance()">立即刷新</n-button>
      <n-select
        :value="store.autoRefreshSeconds"
        :options="intervalOptions"
        :disabled="store.autoRefreshSeconds === 0"
        @update:value="store.setAutoRefresh"
      />
    </div>

    <div class="status-line">
      <span>自动刷新</span>
      <strong>{{ autoLabel }}</strong>
    </div>
    <div class="status-line">
      <span>本地运行模式</span>
      <strong>{{ runtimeLabel }}</strong>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { NButton, NSelect, NSwitch } from 'naive-ui'
import { useBalanceStore } from '../stores/balance'

const store = useBalanceStore()

const intervalOptions = [
  { label: '每 30 秒', value: 30 },
  { label: '每 1 分钟', value: 60 },
  { label: '每 5 分钟', value: 300 }
]

const autoLabel = computed(() => {
  if (store.autoRefreshSeconds === 0) return '关闭'
  const option = intervalOptions.find((item) => item.value === store.autoRefreshSeconds)
  return option?.label ?? `${store.autoRefreshSeconds} 秒`
})

const runtimeLabel = computed(() => ('__TAURI_INTERNALS__' in window ? 'Tauri' : '浏览器预览'))

function toggleAuto(enabled: boolean) {
  store.setAutoRefresh(enabled ? 60 : 0)
}
</script>
