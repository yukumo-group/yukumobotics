<script setup lang="ts">
import { onBeforeUnmount, provide, ref } from 'vue'
import { MNavigationBar, MNavigationRail, MTransition, useTheme } from '@m3ui-vue/m3ui-vue'

const props = defineProps<{ routes: { name: string; path: string; icon: string }[] }>()
const tabs = props.routes.map(({ name, path, icon }) => ({ label: name, value: path, to: path, icon }))
const query = matchMedia('(max-width: 800px)')
const mobile = ref(query.matches)
function resize() { mobile.value = query.matches }
query.addEventListener('change', resize)
onBeforeUnmount(() => query.removeEventListener('change', resize))
provide('mobile', mobile)
useTheme().theme.value = 'light'
</script>

<template>
  <MNavigationBar v-if="mobile" class="primary-nav" aria-label="主导航" :items="tabs" :model-value="$route.path" />
  <MNavigationRail v-else class="primary-nav" aria-label="主导航" :items="tabs" :model-value="$route.path"
    :divider="false" container-color="surface-container">
    <template #menu>
      <div class="brand">
        <svg viewBox="0 0 48 48" width="42" aria-hidden="true">
          <path fill="currentColor" d="M22 12V8a4 4 0 1 1 4 0v4h5q12 0 12 13v5q0 12-12 12H17Q5 42 5 30v-5q0-13 12-13Z"/>
          <rect x="10" y="19" width="28" height="16" rx="8" fill="white"/>
          <path stroke="currentColor" stroke-width="4" stroke-linecap="round" d="M18 26v3m12-3v3"/>
        </svg>
        Yukumo
      </div>
    </template>
  </MNavigationRail>
  <main>
    <MTransition type="fade-through">
      <RouterView :key="$route.path" />
    </MTransition>
  </main>
</template>
