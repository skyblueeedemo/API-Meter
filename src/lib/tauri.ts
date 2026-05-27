import type { CustomProviderConfig } from '../types'

type InvokeArgs = Record<string, unknown>

/* ---- Development-only mock layer (stripped in production builds) ---- */

const IS_DEV = import.meta.env.DEV

let mockInvoke: (<T>(command: string, args?: InvokeArgs) => Promise<T>) | null = null

if (IS_DEV) {
  const mockKeys = new Map<string, string>()
  const mockBalanceCache = new Map<string, unknown>()
  const mockCustomProviders: CustomProviderConfig[] = []

  let deepseekBalance = 126.38
  let grantedBalance = 18.5

  function nowIso() {
    return new Date().toISOString()
  }

  function makeBalance(provider: string, total: number | null, available?: number | null) {
    return {
      provider,
      currency: 'CNY',
      total_balance: total,
      available_balance: available ?? total,
      granted_balance: null,
      topped_up_balance: null,
      used_today: null,
      last_updated: nowIso(),
      is_available: true
    }
  }

  mockInvoke = async function <T>(command: string, args?: InvokeArgs): Promise<T> {
    await new Promise((resolve) => window.setTimeout(resolve, 320))
    const provider = String(args?.provider ?? 'deepseek')

    if (command === 'fetch_balance') {
      if (provider === 'deepseek') {
        deepseekBalance = Math.max(0, Number((deepseekBalance - Math.random() * 0.18).toFixed(2)))
        grantedBalance = Math.max(0, Number((grantedBalance - Math.random() * 0.04).toFixed(2)))
        return {
          ...makeBalance(provider, deepseekBalance),
          granted_balance: grantedBalance,
          topped_up_balance: Number((deepseekBalance - grantedBalance).toFixed(2))
        } as T
      }
      if (provider === 'xiaomi') return { ...makeBalance(provider, null), is_available: true } as T
      if (provider === 'kimi') return { ...makeBalance(provider, 42.5) } as T
      if (provider === 'siliconflow') return { ...makeBalance(provider, 8.32) } as T
      if (provider === 'qwen') return { ...makeBalance(provider, 156.0) } as T
      if (provider === 'baichuan') return { ...makeBalance(provider, 23.8) } as T
      return { ...makeBalance(provider, 35) } as T
    }

    if (command === 'fetch_custom_balance') return { ...makeBalance('custom', 18.88) } as T

    if (command === 'save_key') { mockKeys.set(provider, String(args?.apiKey ?? '')); return undefined as T }
    if (command === 'load_key') return (mockKeys.get(provider) ?? '') as T
    if (command === 'delete_key') { mockKeys.delete(provider); mockBalanceCache.delete(provider); return undefined as T }

    if (command === 'save_balance_cache') { mockBalanceCache.set(provider, args?.balance ?? null); return undefined as T }
    if (command === 'load_balance_cache') return (mockBalanceCache.get(provider) ?? null) as T

    if (command === 'load_custom_providers') return mockCustomProviders as T

    if (command === 'save_custom_provider') {
      const config = args?.config as CustomProviderConfig
      const idx = mockCustomProviders.findIndex((p) => p.id === config.id)
      if (idx >= 0) mockCustomProviders[idx] = config
      else mockCustomProviders.push(config)
      return undefined as T
    }

    if (command === 'delete_custom_provider') {
      const id = String(args?.id ?? '')
      const idx = mockCustomProviders.findIndex((p) => p.id === id)
      if (idx >= 0) mockCustomProviders.splice(idx, 1)
      return undefined as T
    }

    throw new Error(`Unknown command: ${command}`)
  }
}

/* ---- Public API ---- */

export async function invokeCommand<T>(command: string, args?: InvokeArgs): Promise<T> {
  // In dev without Tauri runtime → use mock
  if (IS_DEV && !('__TAURI_INTERNALS__' in window)) {
    return mockInvoke!<T>(command, args)
  }

  const { invoke } = await import('@tauri-apps/api/core')
  return invoke<T>(command, args)
}

export async function listenCommand(event: string, handler: () => void) {
  if (!('__TAURI_INTERNALS__' in window)) return () => undefined

  const { listen } = await import('@tauri-apps/api/event')
  return listen(event, handler)
}
