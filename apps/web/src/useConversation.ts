import { onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import { api, type DeviceData } from './api'

// The socket carries invalidations, never conversation contents. Reconnecting
// and missed events use the same authoritative snapshot as a manual refresh.
export function useConversation() {
  const view = shallowRef<DeviceData['context/live']>()
  const offline = ref('')
  const reading = ref(false)
  let socket: WebSocket | undefined
  let reconnect: number | undefined
  let timer: number | undefined
  let closed = false
  let queued = false

  async function refresh() {
    if (closed) return
    if (reading.value) {
      queued = true
      return
    }
    clearTimeout(timer)
    reading.value = true
    try {
      view.value = await api('context/live', 'GET', undefined, { signal: AbortSignal.timeout(5000) })
      offline.value = ''
    } catch (err) {
      offline.value = err instanceof Error && err.message === '请先关闭配网热点'
        ? err.message : '连接中断，正在重试…'
    } finally {
      reading.value = false
      if (!closed) {
        const live = socket?.readyState === 1 && !offline.value
        timer = window.setTimeout(refresh, queued ? 0 : live ? 15000 : 1500)
        queued = false
      }
    }
  }

  function connect() {
    const url = new URL('/api/context/events', location.href)
    url.protocol = location.protocol === 'https:' ? 'wss:' : 'ws:'
    socket = new WebSocket(url)
    socket.onopen = refresh
    socket.onmessage = refresh
    socket.onclose = () => {
      if (closed) return
      refresh()
      reconnect = window.setTimeout(connect, 4000)
    }
  }

  onMounted(() => {
    refresh()
    if ('WebSocket' in window) connect()
    window.addEventListener('online', refresh)
  })
  onBeforeUnmount(() => {
    closed = true
    clearTimeout(timer)
    clearTimeout(reconnect)
    socket?.close()
    window.removeEventListener('online', refresh)
  })
  return { view, offline, reading, refresh }
}
