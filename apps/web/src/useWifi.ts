import { computed, ref } from 'vue'
import { api, poll, type DeviceData } from './api'

const status = ref<DeviceData['wifi/status']>()
export const lanReady = computed(() => !!status.value?.ip)

export async function refreshWifi() {
  status.value = await api('wifi/status')
  return status.value
}

export function useWifi() {
  poll(async () => {
    try { await refreshWifi() } catch { /* keep the last known STA state */ }
  })
  return { status, lanReady }
}
