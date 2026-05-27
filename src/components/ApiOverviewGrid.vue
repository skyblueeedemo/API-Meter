<template>
  <section class="api-overview" aria-label="API 总览">
    <button
      v-for="provider in store.combinedProviders"
      :key="provider.id"
      type="button"
      class="api-card"
      :class="{ active: provider.id === store.currentProvider }"
      :style="{ '--accent': providerColor(provider.id) }"
      @click="store.setProvider(provider.id)"
    >
      <div class="api-card-top">
        <span>{{ provider.name }}</span>
        <div class="api-card-tags">
          <n-tag size="small" :bordered="false" :type="tagType(provider.id)">
            {{ tagLabel(provider.id) }}
          </n-tag>
          <button
            v-if="isCustom(provider.id)"
            class="remove-btn"
            title="移除"
            @click.stop="store.removeCustomProvider(provider.id)"
          >
            x
          </button>
        </div>
      </div>
      <strong>{{ cardValue(provider.id) }}</strong>
      <small>{{ cardCaption(provider.id) }}</small>
    </button>

    <button type="button" class="api-card add-card" @click="showDialog = true">
      <strong>+</strong>
      <small>添加服务商</small>
    </button>

    <AddCustomProviderDialog
      :show="showDialog"
      @close="showDialog = false"
      @saved="handleAddProvider"
    />
  </section>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { NTag } from 'naive-ui'
import { providers, useBalanceStore } from '../stores/balance'
import AddCustomProviderDialog from './AddCustomProviderDialog.vue'
import type { CustomProviderConfig } from '../types'

const store = useBalanceStore()
const showDialog = ref(false)

const accentColors: Record<string, string> = {
  deepseek: '#4f6ef7',
  xiaomi: '#ff6900',
  kimi: '#8b5cf6',
  siliconflow: '#0d9488',
  qwen: '#0ea5e9',
  baichuan: '#ec4899'
}

function providerColor(id: string) {
  return accentColors[id] ?? '#2563eb'
}

function isCustom(id: string) {
  return !providers.some((p) => p.id === id)
}

function tagLabel(id: string) {
  if (isCustom(id)) return '自定义'
  const provider = providers.find((p) => p.id === id)
  if (provider?.status === 'planned') return '规划'
  if (store.balanceCache[id]) return '已缓存'
  return '待配置'
}

function tagType(id: string) {
  if (isCustom(id)) return store.balanceCache[id] ? 'success' : 'warning'
  const provider = providers.find((p) => p.id === id)
  if (provider?.status === 'planned') return 'default'
  return store.balanceCache[id] ? 'success' : 'warning'
}

function cardCaption(id: string) {
  const balance = store.balanceCache[id]
  if (!balance) return '暂无余额数据'
  const time = new Intl.DateTimeFormat('zh-CN', {
    hour: '2-digit',
    minute: '2-digit'
  }).format(new Date(balance.last_updated))
  return `${balance.currency} · ${time}`
}

function formatMoney(value?: number | null) {
  if (typeof value !== 'number') return '--'
  return new Intl.NumberFormat('zh-CN', {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2
  }).format(value)
}

function cardValue(id: string) {
  const balance = store.balanceCache[id]
  if (!balance) return '--'
  if (typeof balance.total_balance === 'number') return formatMoney(balance.total_balance)
  return balance.is_available === false ? '余额不足' : '状态正常'
}

async function handleAddProvider(config: CustomProviderConfig) {
  showDialog.value = false
  await store.addCustomProvider(config)
  await store.setProvider(config.id)
}
</script>
