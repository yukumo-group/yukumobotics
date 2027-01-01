<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import { MButton, MTextField, MRouteTransition, useConfirm, useToast } from '@m3ui-vue/m3ui-vue'
import { api, poll, report, type DeviceData } from './api'

const props = withDefaults(defineProps<{ dirty?: boolean; page?: boolean }>(), { dirty: false })
const { confirm } = useConfirm()
const toast = useToast()
const status = ref<DeviceData['wifi/status']>()
const ssid = ref('')
const pass = ref('')
const networks = ref<DeviceData['wifi/scan']>([])
const scanning = ref(false)
const sending = ref(false)
const error = ref('')
const connecting = computed(() => sending.value || status.value?.phase === 'connecting')
const done = computed(() => status.value?.provisioned && status.value?.phase === 'ready')
const links = computed(() => [status.value?.local_name, status.value?.ip]
  .filter(host => host && /^[\w.-]+$/.test(host))
  .map(host => `http://${host}${location.port ? ':' + location.port : ''}/`))
let jump: number | undefined
let left = false

async function scan() {
  scanning.value = true
  try {
    networks.value = await api('wifi/scan')
  } catch (err) {
    report(err)
  } finally {
    scanning.value = false
  }
}

poll(async () => {
  if (jump) return
  try {
    const data = await api('wifi/status')
    if (left || sending.value) return
    error.value = ''
    const opened = !status.value?.portal && data.portal
    status.value = data
    const destination = links.value.at(-1)
    if (done.value && destination) {
      pass.value = ''
      api('wifi/provision/done', 'POST').catch(() => {})
      jump = window.setTimeout(() => {
        if (!props.dirty) location.assign(destination)
        else jump = undefined
      }, 6000)
    } else if (opened && !connecting.value) scan()
  } catch {
    error.value = '设备连接中断，正在重试…'
  }
})
onBeforeUnmount(() => { left = true; clearTimeout(jump) })

async function portal() {
  if (!await confirm({ title: '开启配网热点？', message: '设备将临时开放无密码热点。', confirmLabel: '开启' })) return
  try {
    await api('wifi/portal', 'POST')
    toast.info('正在开启热点', { icon: null })
  } catch (err) { report(err) }
}

async function join() {
  sending.value = true
  try {
    await api('wifi/provision', 'POST', { ssid: ssid.value.trim(), pass: pass.value })
    if (status.value) status.value.phase = 'connecting'
  } catch (err) { report(err) }
  finally { sending.value = false }
}
</script>

<template>
  <section :class="page ? 'page' : 'min-w-0'" :aria-label="page ? undefined : 'Wi-Fi'">
    <header v-if="page" class="toolbar">
      <h1 class="flex-1">配网</h1>
    </header>
    <div :aria-label="page ? 'Wi-Fi' : undefined" class="min-w-0">
    <p v-if="error" class="note mb-2" role="alert">{{ error }}</p>
    <p v-if="!status && !error" class="surface note" role="status">正在读取网络…</p>
    <MRouteTransition v-if="status" :preset="done ? 'bloom' : 'fade-through'">
      <div v-if="done || !status.portal" key="connected" class="surface flex flex-wrap content-start items-center gap-4">
        <Glyph name="wifi" class="text-primary" />
        <div class="flex-1 min-w-36 wrap-anywhere">
          <h2>{{ status.sta_ssid || '未连接' }}</h2>
          <p v-if="done" class="note">已连接。手机切回同一 Wi-Fi 后打开：</p>
          <div class="flex flex-wrap gap-x-4 text-sm">
            <a v-for="url in links" :key="url" class="text-primary underline" :href="url">{{ url }}</a>
          </div>
        </div>
        <MButton v-if="!done" variant="tonal" morph @click="portal">开启配网热点</MButton>
      </div>
      <form v-else key="networks" class="surface grid content-start gap-4" @submit.prevent="join">
        <div class="flex items-center justify-between">
          <h2>附近网络 · 2.4 GHz</h2>
          <button type="button" class="icon-btn" aria-label="重新扫描" :disabled="scanning || connecting" @click="scan">
            <Glyph name="refresh" :class="{ 'animate-spin': scanning }" />
          </button>
        </div>
        <div v-if="networks.length" class="max-h-52 overflow-y-auto">
          <button v-for="ap in networks" :key="ap.ssid" type="button" class="ap" v-ripple
            :disabled="connecting" @click="ssid = ap.ssid; pass = ''">
            <Glyph :name="ap.ssid === ssid ? 'check' : 'wifi'" :size="20" />
            <span class="flex-1 truncate text-left">{{ ap.ssid }}</span>
            <Glyph v-if="!ap.open" name="lock" :size="16" />
            <small>{{ ap.rssi }} dBm</small>
          </button>
        </div>
        <div class="credentials">
          <MTextField v-model="ssid" label="网络名称" tonal autocomplete="off" :disabled="connecting" />
          <MTextField v-model="pass" label="密码" type="password" tonal autocomplete="new-password" :disabled="connecting" />
        </div>
        <p v-if="status.phase === 'failed'" class="text-error" role="alert">{{ status.error || '连接失败，请重试' }}</p>
        <MButton type="submit" class="justify-self-end" :loading="connecting" :disabled="!ssid.trim()" morph>{{ connecting ? '正在连接' : '连接' }}</MButton>
      </form>
    </MRouteTransition>
    </div>
  </section>
</template>

<style scoped>
.credentials { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 255px), 1fr)); gap: 16px 24px; }
.ap { display: flex; align-items: center; gap: 12px; padding: 12px; width: 100%; border-radius: 16px; }
.ap:focus-visible { outline-offset: -3px; }
.ap:hover { background: var(--color-surface-container); }
</style>
