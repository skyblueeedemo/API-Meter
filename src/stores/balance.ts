import { computed, ref } from 'vue'
import { defineStore } from 'pinia'
import { invokeCommand } from '../lib/tauri'
import type { BalanceInfo, CustomProviderConfig, ProviderOption } from '../types'

export const providers: ProviderOption[] = [
  { id: 'deepseek', name: 'DeepSeek', description: '余额与充值额度', status: 'ready' },
  { id: 'xiaomi', name: '小米 MiMo', description: '状态探测（暂无余额接口）', status: 'ready' },
  { id: 'kimi', name: 'Kimi', description: '月之暗面 / Moonshot', status: 'ready' },
  { id: 'siliconflow', name: '硅基流动', description: 'SiliconFlow', status: 'ready' },
  { id: 'qwen', name: '通义千问', description: '阿里 DashScope', status: 'ready' },
  { id: 'baichuan', name: '百川', description: 'Baichuan AI', status: 'ready' }
]

const builtinIds = new Set(providers.map((p) => p.id))

export const useBalanceStore = defineStore('balance', () => {
  const currentProvider = ref('deepseek')
  const balance = ref<BalanceInfo | null>(null)
  const balanceCache = ref<Record<string, BalanceInfo>>({})
  const apiKey = ref('')
  const savedApiKey = ref('')
  const loading = ref(false)
  const saving = ref(false)
  const error = ref<string | null>(null)
  const autoRefreshSeconds = ref(0)
  let autoRefreshTimer: ReturnType<typeof setInterval> | null = null
  const customProviders = ref<CustomProviderConfig[]>([])

  const combinedProviders = computed<ProviderOption[]>(() => {
    const builtIn = providers.map((p) => ({ ...p }))
    const custom = customProviders.value.map((cp) => ({
      id: cp.id,
      name: cp.name,
      description: '自定义',
      status: 'ready' as const
    }))
    return [...builtIn, ...custom]
  })

  const providerLabel = computed(() => {
    return combinedProviders.value.find((p) => p.id === currentProvider.value)?.name ?? currentProvider.value
  })

  const hasKey = computed(() => apiKey.value.trim().length > 0)

  const isCustomProvider = computed(() => !builtinIds.has(currentProvider.value))

  const currentCustomConfig = computed(() =>
    customProviders.value.find((cp) => cp.id === currentProvider.value)
  )

  async function setProvider(provider: string) {
    currentProvider.value = provider
    error.value = null
    await loadApiKey()
    await loadBalanceCache()
    if (apiKey.value) void fetchBalance({ silent: Boolean(balance.value) })
  }

  async function fetchBalance(options: { silent?: boolean } = {}) {
    if (!apiKey.value.trim()) {
      error.value = '请先保存当前服务商的 API Key'
      return
    }

    const provider = currentProvider.value
    const key = apiKey.value
    if (!options.silent) loading.value = true
    error.value = null
    try {
      let result: BalanceInfo

      if (isCustomProvider.value) {
        const config = currentCustomConfig.value
        if (!config) throw new Error('自定义服务商配置不存在')
        result = await invokeCommand<BalanceInfo>('fetch_custom_balance', {
          endpoint: config.endpoint,
          apiKey: key
        })
      } else {
        result = await invokeCommand<BalanceInfo>('fetch_balance', {
          provider,
          apiKey: key
        })
      }

      if (provider !== currentProvider.value) return

      balance.value = result
      balanceCache.value[provider] = result
      await saveBalanceCache(result)
      await saveCurrentKeyIfChanged()
    } catch (err) {
      error.value = err instanceof Error ? err.message : String(err)
    } finally {
      if (!options.silent) loading.value = false
    }
  }

  async function saveApiKeyAction() {
    if (!apiKey.value.trim()) {
      error.value = 'API Key 不能为空'
      return
    }

    saving.value = true
    error.value = null
    try {
      if (isCustomProvider.value) {
        const config = currentCustomConfig.value
        if (config) {
          config.api_key = apiKey.value
          await invokeCommand<void>('save_custom_provider', { config })
        }
      } else {
        await invokeCommand<void>('save_key', {
          provider: currentProvider.value,
          apiKey: apiKey.value
        })
      }
      savedApiKey.value = apiKey.value
      await fetchBalance()
    } catch (err) {
      error.value = err instanceof Error ? err.message : String(err)
    } finally {
      saving.value = false
    }
  }

  async function loadApiKey() {
    try {
      if (isCustomProvider.value) {
        apiKey.value = currentCustomConfig.value?.api_key ?? ''
      } else {
        apiKey.value = await invokeCommand<string>('load_key', { provider: currentProvider.value })
      }
      savedApiKey.value = apiKey.value
    } catch {
      apiKey.value = ''
      savedApiKey.value = ''
    }
  }

  async function loadBalanceCache() {
    try {
      const cached = await invokeCommand<BalanceInfo | null>('load_balance_cache', {
        provider: currentProvider.value
      })
      if (cached) balanceCache.value[currentProvider.value] = cached
      balance.value = cached
    } catch {
      balance.value = null
    }
  }

  async function loadAllBalanceCaches() {
    const all = combinedProviders.value
    await Promise.all(
      all.map(async (p) => {
        try {
          const cached = await invokeCommand<BalanceInfo | null>('load_balance_cache', {
            provider: p.id
          })
          if (cached) balanceCache.value[p.id] = cached
        } catch {
          // Missing cache should not block the dashboard.
        }
      })
    )
    balance.value = balanceCache.value[currentProvider.value] ?? null
  }

  async function saveBalanceCache(b: BalanceInfo) {
    await invokeCommand<void>('save_balance_cache', {
      provider: currentProvider.value,
      balance: b
    })
  }

  async function clearApiKey() {
    if (!isCustomProvider.value) {
      await invokeCommand<void>('delete_key', { provider: currentProvider.value })
    }
    apiKey.value = ''
    savedApiKey.value = ''
    balance.value = null
    delete balanceCache.value[currentProvider.value]
    error.value = null
  }

  async function saveCurrentKeyIfChanged() {
    if (!apiKey.value.trim() || apiKey.value === savedApiKey.value) return

    if (isCustomProvider.value) {
      const config = currentCustomConfig.value
      if (config) {
        config.api_key = apiKey.value
        await invokeCommand<void>('save_custom_provider', { config })
      }
    } else {
      await invokeCommand<void>('save_key', {
        provider: currentProvider.value,
        apiKey: apiKey.value
      })
    }
    savedApiKey.value = apiKey.value
  }

  // --- Custom Providers ---

  async function loadCustomProviders() {
    try {
      customProviders.value = await invokeCommand<CustomProviderConfig[]>('load_custom_providers')
    } catch {
      customProviders.value = []
    }
  }

  async function addCustomProvider(config: CustomProviderConfig) {
    await invokeCommand<void>('save_custom_provider', { config })
    customProviders.value.push(config)
  }

  async function removeCustomProvider(id: string) {
    await invokeCommand<void>('delete_custom_provider', { id })
    customProviders.value = customProviders.value.filter((p) => p.id !== id)
    delete balanceCache.value[id]
    if (currentProvider.value === id) {
      currentProvider.value = 'deepseek'
      await loadApiKey()
      await loadBalanceCache()
    }
  }

  function setAutoRefresh(seconds: number) {
    if (autoRefreshTimer) {
      clearInterval(autoRefreshTimer)
      autoRefreshTimer = null
    }
    autoRefreshSeconds.value = seconds
    if (seconds > 0) {
      autoRefreshTimer = setInterval(() => {
        void fetchBalance()
      }, seconds * 1000)
    }
  }

  function stopAutoRefresh() {
    if (autoRefreshTimer) clearInterval(autoRefreshTimer)
    autoRefreshTimer = null
    autoRefreshSeconds.value = 0
  }

  return {
    currentProvider,
    balance,
    balanceCache,
    apiKey,
    savedApiKey,
    loading,
    saving,
    error,
    autoRefreshSeconds,
    customProviders,
    combinedProviders,
    providerLabel,
    hasKey,
    isCustomProvider,
    currentCustomConfig,
    setProvider,
    fetchBalance,
    saveApiKey: saveApiKeyAction,
    loadApiKey,
    loadBalanceCache,
    loadAllBalanceCaches,
    saveBalanceCache,
    clearApiKey,
    loadCustomProviders,
    addCustomProvider,
    removeCustomProvider,
    setAutoRefresh,
    stopAutoRefresh
  }
})
