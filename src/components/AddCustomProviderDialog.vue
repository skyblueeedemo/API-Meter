<template>
  <n-modal :show="show" preset="card" title="添加自定义服务商" style="max-width: 480px" @close="$emit('close')">
    <n-form ref="formRef" :model="form" :rules="rules" label-placement="top">
      <n-form-item label="名称" path="name">
        <n-input v-model:value="form.name" placeholder="例如：DeepSeek 2号" />
      </n-form-item>
      <n-form-item label="余额接口 URL" path="endpoint">
        <n-input v-model:value="form.endpoint" placeholder="https://api.example.com/user/balance" />
      </n-form-item>
      <n-form-item label="API Key（可选，稍后填写）">
        <n-input v-model:value="form.api_key" type="password" show-password-on="click" placeholder="sk-xxxxxxxx" />
      </n-form-item>
    </n-form>

    <template #action>
      <n-button @click="$emit('close')">取消</n-button>
      <n-button type="primary" :loading="saving" @click="handleSave">添加</n-button>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { reactive, ref } from 'vue'
import { NButton, NForm, NFormItem, NInput, NModal } from 'naive-ui'
import type { CustomProviderConfig } from '../types'

defineProps<{ show: boolean }>()
const emit = defineEmits<{ close: []; saved: [config: CustomProviderConfig] }>()

const saving = ref(false)
const formRef = ref()

const form = reactive({
  name: '',
  endpoint: '',
  api_key: ''
})

const rules = {
  name: { required: true, message: '请输入名称', trigger: 'blur' },
  endpoint: { required: true, message: '请输入接口 URL', trigger: 'blur' }
}

function generateId(name: string): string {
  return 'custom-' + name
    .toLowerCase()
    .replace(/[^a-z0-9一-鿿]+/g, '-')
    .replace(/^-|-$/g, '')
    + '-' + Date.now().toString(36)
}

async function handleSave() {
  try {
    await formRef.value?.validate()
  } catch {
    return
  }

  saving.value = true
  try {
    const config: CustomProviderConfig = {
      id: generateId(form.name),
      name: form.name.trim(),
      endpoint: form.endpoint.trim(),
      api_key: form.api_key.trim()
    }
    emit('saved', config)
  } finally {
    saving.value = false
  }
}
</script>
