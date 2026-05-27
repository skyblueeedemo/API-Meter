<template>
  <section class="panel balance-panel">
    <div class="panel-heading">
      <div>
        <p class="eyebrow">{{ store.providerLabel }}</p>
        <h2>余额总览</h2>
      </div>
      <n-tag :type="statusType" :bordered="false">{{ statusLabel }}</n-tag>
    </div>

    <n-alert v-if="store.error" type="error" :show-icon="false" class="compact-alert">
      {{ store.error }}
    </n-alert>

    <n-spin :show="store.loading">
      <div v-if="store.balance" class="balance-stack">
        <div class="hero-metric">
          <span>{{ heroLabel }}</span>
          <strong>{{ heroValue }}</strong>
          <small>{{ store.balance.currency }} · {{ lastUpdated }}</small>
        </div>
        <div v-if="hasBalanceNumbers" class="metrics-grid">
          <MetricTile label="可用余额" :value="formatMoney(store.balance.available_balance)" :caption="store.balance.currency" />
          <MetricTile label="赠送额度" :value="formatMoney(store.balance.granted_balance)" :caption="store.balance.currency" />
          <MetricTile label="充值余额" :value="formatMoney(store.balance.topped_up_balance)" :caption="store.balance.currency" />
          <MetricTile label="今日使用" :value="formatMoney(store.balance.used_today)" :caption="store.balance.currency" />
        </div>
        <div v-else class="status-notice">
          <p>{{ statusNotice }}</p>
        </div>
      </div>

      <div v-else class="empty-state">
        <strong>等待首次查询</strong>
        <span>保存 API Key 后即可读取余额；浏览器预览会使用本地模拟数据。</span>
      </div>
    </n-spin>
  </section>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { NAlert, NSpin, NTag } from 'naive-ui'
import MetricTile from './MetricTile.vue'
import { useBalanceStore } from '../stores/balance'

const store = useBalanceStore()

const statusLabel = computed(() => {
  if (!store.balance) return '未查询'
  return store.balance.is_available === false ? '不可用' : '正常'
})

const hasBalanceNumbers = computed(() => {
  return typeof store.balance?.total_balance === 'number'
})

const heroLabel = computed(() => {
  return hasBalanceNumbers.value ? '总余额' : '账户状态'
})

const heroValue = computed(() => {
  if (hasBalanceNumbers.value) return formatMoney(store.balance!.total_balance)
  return store.balance?.is_available === false ? '余额不足' : '状态正常'
})

const statusNotice = computed(() => {
  if (store.currentProvider === 'xiaomi') return '小米 MiMo 暂未开放余额查询接口，当前仅支持状态探测。等官方支持后将自动适配。'
  return '该服务商暂未返回余额明细。'
})

const statusType = computed(() => (store.balance?.is_available === false ? 'error' : store.balance ? 'success' : 'default'))

const lastUpdated = computed(() => {
  if (!store.balance?.last_updated) return '无更新时间'
  return new Intl.DateTimeFormat('zh-CN', {
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit'
  }).format(new Date(store.balance.last_updated))
})

function formatMoney(value?: number | null) {
  if (typeof value !== 'number') return '--'
  return new Intl.NumberFormat('zh-CN', {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2
  }).format(value)
}
</script>
