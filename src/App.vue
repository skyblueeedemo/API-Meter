<template>
  <n-config-provider :theme-overrides="themeOverrides">
    <n-message-provider>
      <main class="shell">
        <section class="window">
          <ApiOverviewGrid />

          <div class="content-grid">
            <BalanceOverview />
            <ApiKeyPanel />
            <RefreshPanel />
          </div>
        </section>
      </main>
    </n-message-provider>
  </n-config-provider>
</template>

<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'
import { NConfigProvider, NMessageProvider, type GlobalThemeOverrides } from 'naive-ui'
import ApiKeyPanel from './components/ApiKeyPanel.vue'
import ApiOverviewGrid from './components/ApiOverviewGrid.vue'
import BalanceOverview from './components/BalanceOverview.vue'
import RefreshPanel from './components/RefreshPanel.vue'
import { listenCommand } from './lib/tauri'
import { useBalanceStore } from './stores/balance'

const store = useBalanceStore()

const themeOverrides: GlobalThemeOverrides = {
  common: {
    primaryColor: '#2563eb',
    primaryColorHover: '#1d4ed8',
    primaryColorPressed: '#1e40af',
    borderRadius: '10px',
    borderRadiusSmall: '8px',
    fontFamily: 'Inter, "SF Pro Text", "Segoe UI", system-ui, -apple-system, BlinkMacSystemFont, sans-serif'
  },
  Button: {
    borderRadiusMedium: '10px',
    borderRadiusSmall: '8px'
  },
  Tag: {
    borderRadius: '6px'
  },
  Input: {
    borderRadius: '10px'
  }
}

let unlistenTray: (() => void) | undefined

onMounted(async () => {
  await store.loadCustomProviders()
  await store.loadApiKey()
  await store.loadAllBalanceCaches()
  if (store.apiKey) void store.fetchBalance({ silent: Boolean(store.balance) })
  unlistenTray = await listenCommand('tray-refresh', () => void store.fetchBalance())
})

onUnmounted(() => {
  store.stopAutoRefresh()
  unlistenTray?.()
})
</script>
