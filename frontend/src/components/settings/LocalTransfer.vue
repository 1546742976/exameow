<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { onBeforeUnmount, ref } from 'vue'
import { applyTransfer, createTransfer, parseTransfer, type TransferData } from '@/utils/localTransfer'

const ownCode = ref('')
const peerCode = ref('')
const received = ref<TransferData | null>(null)
const busy = ref(false)
const notice = ref('')
let generation = 0
let pollTimer: number | undefined

function cancel() {
  generation++
  window.clearTimeout(pollTimer)
  ownCode.value = ''
  received.value = null
  void invoke('transfer_cancel').catch(() => {})
}

onBeforeUnmount(cancel)

async function listen() {
  const attempt = ++generation
  notice.value = ''
  busy.value = true
  try {
    const code = await invoke<string>('transfer_listen')
    if (attempt !== generation) {
      await invoke('transfer_cancel')
      return
    }
    ownCode.value = code
    void poll(attempt)
  } catch (error) {
    notice.value = String(error)
  } finally {
    busy.value = false
  }
}

async function poll(attempt: number) {
  try {
    const payload = await invoke<string | null>('transfer_poll')
    if (attempt !== generation) return
    if (payload === null) {
      pollTimer = window.setTimeout(() => void poll(attempt), 400)
    } else {
      received.value = parseTransfer(payload)
      ownCode.value = ''
    }
  } catch (error) {
    if (attempt !== generation) return
    notice.value = String(error)
    cancel()
  }
}

async function send() {
  busy.value = true
  notice.value = ''
  try {
    await invoke('transfer_send', { code: peerCode.value.trim(), payload: JSON.stringify(await createTransfer()) })
    peerCode.value = ''
    notice.value = '对方已收到，请在接收设备上确认导入。'
  } catch (error) {
    notice.value = String(error)
  } finally {
    busy.value = false
  }
}

async function save() {
  if (!received.value) return
  busy.value = true
  try {
    await applyTransfer(received.value)
    location.reload()
  } catch (error) {
    notice.value = String(error)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <section class="card-filled p-5 mb-4 space-y-3">
    <h2 class="text-title-md">同一 Wi-Fi 互传</h2>
    <p class="text-body-sm">随题库传输题目图片、练习记录和错题。接收端生成一次性连接码，发送端填入后确认发送。</p>
    <template v-if="received">
      <p>收到 {{ received.banks.length }} 个题库、{{ received.images.length }} 张图片。确认后与本机数据合并。</p>
      <button class="btn-filled" :disabled="busy" @click="save">确认导入</button>
      <button class="btn-text" :disabled="busy" @click="cancel">丢弃</button>
    </template>
    <template v-else-if="ownCode">
      <label class="block">接收连接码（3 分钟有效）
        <input :value="ownCode" readonly class="input-outlined w-full" @focus="($event.target as HTMLInputElement).select()" />
      </label>
      <button class="btn-text" @click="cancel">停止接收</button>
    </template>
    <template v-else>
      <button class="btn-tonal" :disabled="busy" @click="listen">开始接收</button>
      <label class="block">对方的连接码
        <input v-model.trim="peerCode" class="input-outlined w-full" autocomplete="off" />
      </label>
      <button class="btn-filled" :disabled="busy || !peerCode" @click="send">确认发送</button>
    </template>
    <p v-if="notice" role="status" class="break-words">{{ notice }}</p>
  </section>
</template>
