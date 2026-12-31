import { onBeforeUnmount, onMounted } from 'vue'
import { useNotification } from '@m3ui-vue/m3ui-vue'
import type { Config, Section } from './config'

export interface DeviceData {
  config: Config
  'config/schema': Section[]
  cart: { ble: string; name?: string; error?: string; last_reply?: string }
  'context/live': {
    phase: 'offline' | 'idle' | 'listening' | 'queued' | 'replying' | 'speaking' | 'clearing'
    items: { role: 'user' | 'assistant'; text: string }[]
    preview: string
    error: string | null
  }
  'wifi/scan': { ssid: string; rssi: number; open: boolean }[]
  'wifi/status': {
    phase: string
    portal: boolean
    provisioned?: boolean
    sta_ssid?: string
    local_name?: string
    ip?: string
    error?: string
  }
}

export function api<K extends keyof DeviceData>(path: K, method?: 'GET', data?: undefined, options?: RequestInit): Promise<DeviceData[K]>
export function api(path: string, method: 'POST' | 'PUT', data?: Config, options?: RequestInit): Promise<string>
export async function api(path: string, method = 'GET', data?: Config, options: RequestInit = {}): Promise<unknown> {
  const headers = new Headers(options.headers)
  if (data) headers.set('Content-Type', 'application/json')
  const response = await fetch(`/api/${path}`, {
    ...options, method, cache: 'no-store', headers,
    body: JSON.stringify(data),
  })
  if (!response.ok) throw new Error(await response.text() || `HTTP ${response.status}`)
  return method === 'GET' ? response.json() : response.text()
}

export function errorMessage(error: unknown) {
  return error instanceof Error && error.message || '设备连接失败'
}

export function report(error: unknown) {
  useNotification().error(errorMessage(error), { duration: 5000, icon: null, closable: false })
}

// Avoid stacking requests against the ESP's single HTTP server task.
export function poll(task: () => Promise<void>, interval = 1000) {
  let timer: number | undefined
  let stopped = false
  async function tick() {
    await task()
    if (!stopped) timer = window.setTimeout(tick, interval)
  }
  onMounted(tick)
  onBeforeUnmount(() => {
    stopped = true
    clearTimeout(timer)
  })
}
