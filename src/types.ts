export type ProviderId = 'deepseek' | 'xiaomi' | 'kimi' | 'siliconflow' | 'qwen' | 'baichuan'

export interface ProviderOption {
  id: string
  name: string
  description: string
  status: 'ready' | 'planned'
}

export interface CustomProviderConfig {
  id: string
  name: string
  endpoint: string
  api_key: string
}

export interface BalanceInfo {
  provider: string
  currency: string
  total_balance: number | null
  available_balance: number | null
  granted_balance?: number | null
  topped_up_balance?: number | null
  used_today?: number | null
  last_updated: string
  is_available?: boolean
}
