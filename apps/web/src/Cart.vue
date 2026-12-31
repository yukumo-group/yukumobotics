<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { MButton, MColorPickerModal, MContainerTransform, MSlider, useToast } from '@m3ui-vue/m3ui-vue'
import { api, poll, report, type DeviceData } from './api'
import { fromHex } from './config'

const toast = useToast()
const status = ref<DeviceData['cart']>({ ble: '' })
const ready = computed(() => status.value.ble === 'connected')
const pairing = computed(() => ['starting', 'scanning', 'connecting'].includes(status.value.ble))
const states: Record<string, string> = { idle: '蓝牙未连接', disconnected: '已断开', connected: '蓝牙已连接',
  starting: '正在启动', connecting: '正在连接', scanning: '正在搜索', offline: '设备离线' }
const speed = ref(40)
const left = ref(0)
const right = ref(0)
const color = ref('#6358df')
const picking = ref(false)
const directions = [
  ['F', '前进', 'arrow_upward'], ['L', '左转', 'arrow_back'],
  ['R', '右转', 'arrow_forward'], ['B', '后退', 'arrow_downward'],
] as const
type Direction = typeof directions[number][0]
const held = ref('')
let pointer: number | undefined
let timer: number | undefined
let inFlight = false

poll(async () => {
  if (held.value) return
  try {
    status.value = await api('cart', 'GET', undefined, { signal: AbortSignal.timeout(4000) })
  } catch { status.value = { ble: 'offline' } }
  if (!ready.value) release()
})

async function send(cmd: string, params: Record<string, number> = {}, label?: string) {
  try {
    await api('cart', 'POST', { cmd, ...params }, { keepalive: cmd === 'STOP' || cmd === 'HALT' })
    if (label) toast.success(label, { icon: null, duration: 1600 })
    return true
  } catch (err) {
    report(err)
    return false
  }
}

function release(event?: Event | null, halt = false) {
  if (event && 'pointerId' in event && event.pointerId !== pointer) return
  clearInterval(timer)
  const moving = held.value
  held.value = ''
  pointer = undefined
  if (halt || moving) send(halt ? 'HALT' : 'STOP')
}

function hold(event: PointerEvent | KeyboardEvent, cmd: Direction) {
  if (held.value || !ready.value || ('repeat' in event ? event.repeat : event.button > 0)) return
  if ('pointerId' in event && event.currentTarget instanceof HTMLElement) {
    pointer = event.pointerId
    event.currentTarget.setPointerCapture(pointer)
  }
  held.value = cmd
  async function tick() {
    if (inFlight || !held.value) return
    inFlight = true
    if (!await send(held.value)) release()
    inFlight = false
  }
  tick()
  timer = window.setInterval(tick, 150)
}

function setColor(hex: string) {
  if (!ready.value) return
  color.value = hex
  const [r, g, b] = fromHex(hex)
  send('RGB', { r, g, b }, '已发送灯色')
}
onMounted(() => {
  window.addEventListener('blur', release)
  window.addEventListener('pagehide', release)
  document.addEventListener('visibilitychange', release)
})
onBeforeUnmount(() => {
  release()
  window.removeEventListener('blur', release)
  window.removeEventListener('pagehide', release)
  document.removeEventListener('visibilitychange', release)
})
</script>

<template>
  <section class="page">
    <header class="toolbar flex-wrap">
      <h1 class="mr-auto">小车遥控</h1>
      <div class="flex items-center gap-2">
        <p class="note device-state" role="status" :title="status.name">
          <i :class="{ online: ready }" />{{ states[status.ble] || '读取中…' }}
        </p>
        <MButton v-if="!ready && status.ble && status.ble !== 'offline'" :loading="pairing" morph
          @click="send('CONNECT', {}, '正在连接蓝牙')"><Glyph name="bluetooth" :size="19" />连接</MButton>
      </div>
    </header>
    <div class="console-grid">
      <section class="controller surface">
        <div class="flex justify-between items-center">
          <h2>方向</h2>
          <small class="note">按住行驶，松开即停</small>
        </div>
        <div class="pad" @contextmenu.prevent>
          <button v-for="[cmd, title, icon] in directions" :key="cmd" :disabled="!ready"
            :class="[cmd, { pressed: held === cmd }]" :aria-label="title"
            @pointerdown.prevent="hold($event, cmd)" @pointerup="release" @pointercancel="release"
            @lostpointercapture="release" @keydown.space.prevent="hold($event, cmd)" @keyup.space.prevent="release"
            @keydown.enter.prevent="hold($event, cmd)" @keyup.enter.prevent="release" @blur="release()">
            <Glyph :name="icon" :size="35" />
          </button>
          <button class="halt" aria-label="全停，切断电机输出" @click="release(null, true)">
            <span />全停
          </button>
        </div>
      </section>
      <section class="surface speed">
        <div class="flex items-center gap-2"><Glyph name="speed" />速度 <b class="ml-auto tabular-nums">{{ speed }}%</b></div>
        <MSlider v-model="speed" aria-label="速度" :min="10" :disabled="!ready" size="sm" @change="send('SPEED', { speed })" />
      </section>
      <section class="actions surface">
        <button v-ripple class="action-tile" :disabled="!ready" @click="send('BEEP', { freq: 1000, ms: 180 })">
          <Glyph name="volume_up" />蜂鸣
        </button>
        <button v-ripple class="action-tile" :disabled="!ready" @click="send('PING', {}, '已发送 PING')">
          <Glyph name="network_ping" />PING
        </button>
        <button v-ripple class="action-tile" :disabled="!ready" @click="picking = true"><Glyph name="palette" />彩灯</button>
        <MContainerTransform mode="dialog" label="电机测试" max-width="420px">
          <template #default="{ open }">
            <button v-ripple class="action-tile" :disabled="!ready" @click="open()"><Glyph name="tune" />电机测试</button>
          </template>
          <template #expanded="{ close }">
            <div class="sheet grid gap-4">
              <header class="flex justify-between items-center">
                <h2>电机测试</h2><button class="icon-btn" aria-label="关闭" @click="close()"><Glyph name="close" /></button>
              </header>
              <p class="note">先架空履带，再发送左右轮速度。</p>
              <MSlider v-model="left" label="左轮" :min="-100" variant="centered" show-value />
              <MSlider v-model="right" label="右轮" :min="-100" variant="centered" show-value />
              <div class="flex justify-end gap-3">
                <MButton color="error" @click="release(null, true)">全停</MButton>
                <MButton :disabled="!ready" @click="send('MOTOR', { left, right }, '已发送')">发送</MButton>
              </div>
            </div>
          </template>
        </MContainerTransform>
      </section>
    </div>
    <p v-if="status.error || status.last_reply" class="note mt-3 text-right wrap-anywhere" role="status">
      {{ status.error || status.last_reply }}
    </p>
    <MColorPickerModal v-model:show="picking" title="彩灯" :model-value="color" @update:model-value="setColor" />
  </section>
</template>

<style scoped>
.console-grid { display: grid; grid-template-columns: 1.12fr 1fr; grid-template-rows: auto 1fr; gap: 16px; }
.device-state { display: flex; align-items: center; gap: 8px; }
.device-state i { width: 9px; height: 9px; background: #87849d; border-radius: 50%; }
.device-state .online { background: #03876d; }
.controller { grid-column: 1; grid-row: 1 / 3; display: flex; flex-direction: column; }
.pad { width: min(100%, 335px); aspect-ratio: 1; margin: auto; display: grid; grid-template: '. F .' 'L halt R' '. B .' / 1fr 1fr 1fr; grid-template-rows: repeat(3, 1fr); gap: 7px; padding: 12px; user-select: none; touch-action: none; }
.pad button { display: flex; flex-direction: column; justify-content: center; align-items: center; touch-action: none; background: var(--color-primary-container); color: var(--color-primary); transition: background .18s, transform .18s; }
.pad button:disabled { opacity: .65; }
.pad .pressed { background: var(--color-primary); color: white; transform: scale(.92); }
.F { grid-area: F; border-radius: 50% 50% 24% 24%; }
.L { grid-area: L; border-radius: 50% 24% 24% 50%; }
.R { grid-area: R; border-radius: 24% 50% 50% 24%; }
.B { grid-area: B; border-radius: 24% 24% 50% 50%; }
.pad .halt { grid-area: halt; border-radius: 50%; background: #ffdad8; color: #ae2829; font-weight: 600; gap: 5px; font-size: 14px; }
.halt span { width: 20px; height: 20px; border-radius: 5px; background: currentColor; }
.halt:active { transform: scale(.91); }
.actions { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; padding: 12px; }
/* MContainerTransform clones the tile outside .actions while opening and closing. */
.action-tile { width: 100%; height: 100%; min-height: 78px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px; font-size: 14px; background: var(--color-surface-container-low); color: var(--color-primary); border-radius: 20px; }
.action-tile:hover:not(:disabled), .pad button:hover:not(:disabled) { filter: brightness(.95); }
@media (max-width: 800px) {
  .console-grid { grid-template-columns: 1fr; gap: 12px; }
  .controller { grid-row: auto; }
  .speed { padding-block: 12px; }
  .actions { grid-template-columns: repeat(4, 1fr); padding: 8px; gap: 4px; }
  .action-tile { min-height: 68px; font-size: 12px; }
  .pad { width: min(100%, 32dvh, 300px); min-width: 208px; margin: 12px auto; gap: 4px; padding: 6px; }
}
</style>
