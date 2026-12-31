<script setup lang="ts">
import { computed, ref } from 'vue'
import { MAiMessage, MButton, MChatThread, MContainerTransform, MPromptInput, useToast } from '@m3ui-vue/m3ui-vue'
import { api, report } from './api'
import { useConversation } from './useConversation'

const { view, offline, reading, refresh } = useConversation()
const text = ref('')
const posting = ref(false)
const phase = computed(() => view.value?.phase ?? 'offline')
const canSend = computed(() => !offline.value && !posting.value && ['idle', 'speaking'].includes(phase.value))
const canClear = computed(() => !offline.value && !posting.value && phase.value === 'idle' && !!view.value?.items.length)
const status = computed(() => {
  if (offline.value) return offline.value
  if (!view.value) return '正在连接…'
  return {
    offline: '对话服务尚未就绪', idle: '', listening: '正在听…', queued: '已发送',
    replying: '正在回复…', speaking: '正在播报，发送可打断', clearing: '正在清空…',
  }[phase.value]
})
const toast = useToast()

async function send(message: string) {
  if (!canSend.value || !message) return
  const data = { text: message }
  if (new TextEncoder().encode(JSON.stringify(data)).length > 8192) {
    toast.warning('消息过长，请分段发送', { icon: null })
    return
  }
  posting.value = true
  try {
    await api('context/send', 'POST', data, { headers: { 'X-Yukumo-Action': 'confirmed' } })
    text.value = ''
  } catch (err) { report(err) }
  finally { await refresh(); posting.value = false }
}

async function clear(close: () => void) {
  if (!canClear.value) return
  posting.value = true
  try {
    const message = await api('context', 'POST')
    close()
    toast.success(message, { icon: null })
  } catch (err) { report(err) }
  finally { await refresh(); posting.value = false }
}
</script>

<template>
  <section class="page conversation">
    <header class="toolbar">
      <h1 class="flex-1">当前对话</h1>
      <button class="icon-btn" aria-label="刷新" :disabled="reading" @click="refresh()"><Glyph name="refresh" /></button>
      <MContainerTransform mode="dialog" label="清空对话" max-width="380px">
        <template #default="{ open }">
          <MButton variant="tonal" :disabled="!canClear" @click="open()"><Glyph name="delete_sweep" :size="20" />清空</MButton>
        </template>
        <template #expanded="{ close }">
          <div class="sheet grid gap-4">
            <Glyph name="delete_sweep" class="text-error" :size="28" />
            <h2>清空对话？</h2>
            <p class="note">设备将忘记当前对话，无法撤销。</p>
            <div class="flex justify-end gap-2">
              <MButton variant="text" @click="close()">取消</MButton>
              <MButton color="error" :disabled="!canClear" @click="clear(close)">清空</MButton>
            </div>
          </div>
        </template>
      </MContainerTransform>
    </header>
    <MChatThread class="flex-1" content-class="grid gap-6 px-2 py-4">
      <div v-if="!view?.items.length && !view?.preview" class="empty">
        <Glyph name="chat_bubble" :size="44" />
        {{ view || offline ? '暂无对话' : '正在读取…' }}
      </div>
      <MAiMessage v-for="(item, i) in view?.items" :key="i" :role="item.role"
        :name="item.role === 'user' ? undefined : 'Yukumo'" :content="item.text" :actions="[]" />
      <MAiMessage v-if="view?.preview" :role="phase === 'listening' ? 'user' : 'assistant'"
        :name="phase === 'listening' ? undefined : 'Yukumo'" :content="view.preview" streaming :actions="[]" />
      <p v-if="view?.error" class="text-error text-sm" role="alert">{{ view.error }}</p>
    </MChatThread>
    <MPromptInput v-model="text" class="composer" label="发送消息" placeholder="发消息给 Yukumo"
      :disabled="!canSend" :clear-on-send="false" :max-rows="5" @send="send">
      <template #leading>
        <span class="note flex items-center gap-2 pl-3" role="status">
          <Glyph v-if="phase === 'listening' || phase === 'speaking'"
            :name="phase === 'listening' ? 'mic' : 'volume_up'" :size="18" class="text-primary" />
          {{ status }}
        </span>
      </template>
    </MPromptInput>
  </section>
</template>

<style scoped>
.conversation { display: flex; flex-direction: column; height: 100dvh; max-width: 860px; }
.conversation .empty { margin: 18dvh auto 0; }
.conversation :deep(.m3-ai-body) { overflow-wrap: anywhere; }
.composer { margin-top: 12px; }
.composer :deep(.m3-prompt-input__box) { background: white; }
.composer :deep(.m3-prompt-input__box:focus-within) { outline: 2px solid var(--color-primary); }
.composer :deep(textarea:focus-visible) { outline: none; }
@media (max-width: 800px) {
  .conversation { height: calc(100dvh - 80px - env(safe-area-inset-bottom)); padding-bottom: 12px; }
}
</style>
