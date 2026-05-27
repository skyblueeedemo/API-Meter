<template>
  <section class="panel api-panel">
    <div class="panel-heading">
      <div>
        <p class="eyebrow">凭据</p>
        <h2>API Key</h2>
      </div>
      <n-tag size="small" :bordered="false">系统密钥链</n-tag>
    </div>

    <n-form label-placement="top">
      <n-form-item label="当前服务商密钥">
        <n-input
          v-model:value="store.apiKey"
          type="password"
          show-password-on="click"
          :placeholder="placeholder"
          autocomplete="off"
        />
      </n-form-item>
      <div class="button-row">
        <n-button type="primary" :loading="store.saving" @click="store.saveApiKey">保存并查询</n-button>
        <n-button secondary @click="store.clearApiKey">清除</n-button>
      </div>
    </n-form>
  </section>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { NButton, NForm, NFormItem, NInput, NTag } from 'naive-ui'
import { useBalanceStore } from '../stores/balance'

const store = useBalanceStore()

const placeholder = computed(() => {
  const p = store.currentProvider
  if (p === 'deepseek') return 'sk-xxxxxxxxxxxxxxxxxxxxxxxx'
  if (p === 'xiaomi') return 'sk-xxxxxxxx 或 tp-xxxxxxxx'
  if (p === 'kimi') return 'sk-xxxxxxxxxxxxxxxxxxxxxxxx'
  if (p === 'siliconflow') return 'sk-xxxxxxxxxxxxxxxxxxxxxxxx'
  if (p === 'qwen') return 'sk-xxxxxxxxxxxxxxxxxxxxxxxx'
  if (p === 'baichuan') return 'sk-xxxxxxxxxxxxxxxxxxxxxxxx'
  return 'API Key'
})
</script>
