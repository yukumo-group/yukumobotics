import { createApp, defineComponent, h, ref } from 'vue'
import { createRouter, createWebHistory } from 'vue-router'
import { createM3UI, MIcon, useToast } from '@m3ui-vue/m3ui-vue'
import { zhLocale } from '@m3ui-vue/m3ui-vue/locales'
import App from './App.vue'
import Cart from './Cart.vue'
import Settings from './Settings.vue'
import Context from './Context.vue'
import Setup from './Setup.vue'
import { lanReady, refreshWifi } from './useWifi'
import './style.css'

declare const __CART__: boolean
declare const __SYMBOLS__: Record<string, string>

const routes = [
  ...(__CART__ ? [{ path: '/', component: Cart, name: '遥控', icon: 'gamepad' }] : []),
  { path: '/context', component: Context, name: '对话', icon: 'chat_bubble' },
  { path: '/config', component: Settings, name: '设置', icon: 'settings' },
]
const setupRoute = { path: '/setup', component: Setup, name: '配网', icon: 'wifi', props: { page: true } }
const router = createRouter({
  history: createWebHistory(),
  routes: [
    ...routes,
    ...(__CART__ ? [] : [{ path: '/', redirect: '/config' }]),
    setupRoute,
  ],
  scrollBehavior: () => ({ top: 0 }),
})
router.beforeEach(to => {
  if (to.path === '/setup' && lanReady.value) return { path: '/config', hash: '#wifi' }
})
router.afterEach(to => { document.title = `${String(to.name)} · Yukumo` })

// Load the CDN subset without blocking Vue or the first Wi-Fi scan.
const symbols = __SYMBOLS__
const loaded = ref(false)
const fallback = document.createElement('style')
function mask(selector: string, icon: string) {
  const body = symbols[icon]
  if (!body) return ''
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">${body}</svg>`
  return `${selector} .material-symbols-outlined {
    mask: url("data:image/svg+xml,${encodeURIComponent(svg)}") center/contain no-repeat;
    background: currentColor; text-indent: -100px; overflow: hidden;
  }`
}
fallback.textContent = [
  ...[...routes, setupRoute].map(({ icon, path }) => mask(`.primary-nav a[href="${path}"]`, icon)),
  mask('button:has(.m3-cp-swatch)', 'palette'),
  mask('button.m3-cp-swatch:not(.m3-cp-morph)', 'undo'),
  mask('button.m3-cp-morph-selected', 'check'),
  mask('button:has(~ .m3-cp-field, ~ label .m3-cp-field)', 'unfold_more'),
  mask('div:has(> span.m3-cp-swatch) + button', 'colorize'),
  mask('[role="combobox"]', 'arrow_drop_down'),
  mask('[role="listbox"] [aria-selected="true"]', 'check'),
  mask('[role="option"][aria-selected="true"]', 'radio_button_checked'),
  mask('[role="option"][aria-selected="false"]', 'radio_button_unchecked'),
  mask('[aria-label="显示密码"]', 'visibility'),
  mask('[aria-label="隐藏密码"]', 'visibility_off'),
  mask('.m3-prompt-input button', 'arrow_upward'),
  mask('.m3-chat-thread .pointer-events-auto', 'arrow_downward'),
].join('\n')
document.head.append(fallback)
const link = document.createElement('link')
link.rel = 'stylesheet'
link.href = 'https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined&icon_names=' +
  Object.keys(symbols).join(',') + '&display=swap'
link.onload = async () => {
  const faces = await document.fonts.load('24px "Material Symbols Outlined"').catch(() => [])
  loaded.value = faces.length > 0
  if (loaded.value) fallback.remove()
}
document.head.append(link)

const app = createApp(App, { routes, setupRoute })
app.provide('symbolsLoaded', loaded)
app.component('Glyph', defineComponent({
  props: { name: { type: String, required: true }, size: { type: Number, default: 24 } },
  setup: props => () => {
    const name = Object.hasOwn(symbols, props.name) ? props.name : 'tune'
    return loaded.value
      ? h(MIcon, { name, size: props.size })
      : h('svg', { viewBox: '0 0 24 24', width: props.size, height: props.size,
          'aria-hidden': true, innerHTML: symbols[name] })
  },
}))
app.use(router)
app.use(createM3UI({ locale: zhLocale }))
useToast().max.value = 2
refreshWifi().catch(() => {}).finally(() => {
  router.isReady().then(() => app.mount('#app'))
})
