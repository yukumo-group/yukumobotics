<script setup lang="ts">
import { computed, inject, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue'
import { onBeforeRouteLeave, useRoute, useRouter } from 'vue-router'
import { MButton, MIconButton, MSwitch, MTransition, useConfirm, useToast, useUndo } from '@m3ui-vue/m3ui-vue'
import { api, errorMessage, report } from './api'
import { addRow, edit, fields, invalid, read, write, type Config, type Field, type FieldValue, type Section } from './config'
import Fields from './Fields.vue'
import SectionNav from './SectionNav.vue'
import WifiSetup from './Setup.vue'

const route = useRoute()
const router = useRouter()
const toast = useToast()
const { confirm } = useConfirm()
const history = useUndo({ keyboard: false })
const mobile = inject('mobile', ref(false))
const symbolsLoaded = inject('symbolsLoaded', ref(false))
const sections = shallowRef<Section[]>([])
const editor = ref<HTMLElement>()
const selected = computed(() => sections.value.find(s => s.id === route.hash.slice(1)))
const active = computed(() => selected.value ?? sections.value[0])
const indexPage = computed(() => mobile.value && !selected.value)
const collapsed = ref(false)
const busy = ref(false)
const error = ref('')
const saved = shallowRef<Config>()
const draft = shallowRef<Config>()
const dirty = computed(() => JSON.stringify(saved.value) !== JSON.stringify(draft.value))
const rows = computed(() => active.value?.list && draft.value ? read<Config[]>(draft.value, active.value.list.path) : [])
const blocks = computed(() => (active.value?.blocks ?? []).map(block => {
  const enable = block.fields.find(field => field.type === 'switch' && field.path.startsWith('devices.'))
  return { ...block, enable, fields: enable ? block.fields.filter(field => field !== enable) : block.fields }
}))
let editing: { key?: string; next: Config } | undefined

function finish() { editing = undefined }
watch([active, indexPage], () => {
  finish()
  editor.value?.scrollTo({ top: 0 })
})

function back() {
  if (window.history.state?.back === '/config') router.back()
  else router.replace('/config')
}

async function runAction(action: NonNullable<Section['action']>) {
  if (!await confirm({ title: action.title, message: action.confirm, confirmLabel: '测试' })) return
  busy.value = true
  try {
    const message = await api(action.endpoint, 'POST', undefined, { headers: { 'X-Yukumo-Action': 'confirmed' } })
    toast.success(message, { icon: null })
  } catch (err) { report(err) }
  finally { busy.value = false }
}

function change(next: Config, key?: string, label?: string) {
  if (next === draft.value) return
  if (key && editing?.key === key) {
    editing.next = draft.value = next
    return
  }
  const action = { key, next, before: draft.value }
  editing = action
  history.run({
    label,
    do: () => { draft.value = action.next },
    undo: () => { finish(); draft.value = action.before },
  })
}

function update(field: Field, value: FieldValue, prefix: string) {
  if (!draft.value) return
  const continuous = ['number', 'text', 'password', 'textarea', 'slider', 'rgb'].includes(field.type)
  change(edit(draft.value, field, value, prefix), continuous ? prefix + field.path : undefined)
}

function accept(config?: Config) {
  finish()
  history.clear()
  saved.value = draft.value = config
}

function discard() {
  return !dirty.value || confirm({ title: '放弃更改？', message: '尚未保存的调整将丢失。', confirmLabel: '放弃', danger: true })
}

onBeforeRouteLeave(() => !busy.value && discard())
function beforeUnload(event: BeforeUnloadEvent) {
  if (dirty.value) { event.preventDefault(); event.returnValue = true }
}
onMounted(() => window.addEventListener('beforeunload', beforeUnload))
onBeforeUnmount(() => window.removeEventListener('beforeunload', beforeUnload))

async function load(reset = false) {
  if (busy.value) return
  if (reset) {
    if (!await confirm({ title: '恢复出厂设置？', message: '运行参数与舵机设置将重置，网络和密钥保留。重启后全部生效。', confirmLabel: '恢复', danger: true })) return
  } else if (!await discard()) return
  busy.value = true
  error.value = ''
  try {
    if (reset) {
      const message = await api('config/reset', 'POST')
      accept(undefined)
      toast.success(message, { icon: null })
    }
    const [schema, data] = await Promise.all([api('config/schema'), api('config')])
    if (!schema.length || !Object.keys(data).length) throw new Error('设备未返回配置')
    sections.value = schema
    accept(data)
  } catch (err) {
    if (draft.value) report(err)
    else error.value = errorMessage(err)
  } finally {
    busy.value = false
  }
}
onMounted(() => load())

async function save() {
  if (!draft.value) return
  for (const section of sections.value) {
    const problem = invalid(draft.value, section)
    if (problem) {
      router.replace({ hash: '#' + section.id })
      toast.warning(`请检查${section.title} · ${problem.title}`, { icon: null })
      return
    }
  }
  busy.value = true
  try {
    const message = await api('config', 'PUT', draft.value)
    let clean = draft.value
    for (const field of sections.value.flatMap(fields)) {
      if (field.type === 'password') clean = write(clean, field.path, '')
    }
    accept(clean)
    toast.success(message, { icon: null })
  } catch (err) {
    report(err)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="settings">
    <div v-if="!draft" class="empty">
      {{ error || '读取设置中…' }}
      <MButton v-if="error" @click="load()">重试</MButton>
    </div>
    <template v-else>
      <aside v-if="!mobile" :class="{ collapsed }">
        <div class="nav-heading flex items-center justify-between">
          <h2 v-if="!collapsed" class="pl-4">设置</h2>
          <button class="icon-btn" :aria-expanded="!collapsed" aria-label="切换设置导航" @click="collapsed = !collapsed">
            <Glyph :name="collapsed ? 'menu' : 'menu_open'" />
          </button>
        </div>
        <SectionNav :sections="sections" :active="active" />
      </aside>
      <section ref="editor" class="editor">
        <header class="toolbar">
          <template v-if="mobile && !indexPage">
            <MIconButton v-if="symbolsLoaded" icon="arrow_back" label="返回设置" @click="back" />
            <button v-else class="icon-btn" aria-label="返回设置" @click="back"><Glyph name="arrow_back" /></button>
          </template>
          <h1 class="flex-1 truncate">{{ indexPage ? '设置' : active.title }}</h1>
          <button class="icon-btn" aria-label="撤销" title="撤销" :disabled="busy || !history.canUndo.value" @click="history.undo()"><Glyph name="undo" /></button>
          <button class="icon-btn" aria-label="重做" title="重做" :disabled="busy || !history.canRedo.value" @click="history.redo()"><Glyph name="redo" /></button>
          <MButton morph :disabled="!dirty || busy" @click="save">保存</MButton>
        </header>
        <div :inert="busy">
          <MTransition :type="mobile ? 'shared-axis' : 'fade-through'" :reverse="indexPage">
            <section v-if="indexPage" key="index" class="bg-surface">
              <SectionNav :sections="sections" mobile />
            </section>
            <section v-else :key="active.id" class="grid content-start gap-4 bg-surface">
              <WifiSetup v-if="active.id === 'wifi'" :dirty="dirty" />
              <p v-if="active.hint" class="note">{{ active.hint }}</p>
              <MButton v-if="active.action" class="justify-self-start" variant="tonal"
                :disabled="dirty || (active.list && rows.length === 0)" @click="runAction(active.action)">
                <Glyph name="center_focus_strong" :size="20" />{{ active.action.title }}
              </MButton>
              <Fields v-if="active.fields.length" class="surface" :fields="active.fields" :data="draft" @edit="update" @finish="finish" />
              <section v-for="block in blocks" :key="block.title" class="surface">
                <header class="block-head" @focusout="finish">
                  <div class="min-w-0">
                    <h2>{{ block.title }}</h2>
                    <p v-if="block.hint" class="note">{{ block.hint }}</p>
                  </div>
                  <MSwitch v-if="block.enable" :icon="false" :aria-label="block.title + '启用'"
                    :model-value="read<boolean>(draft, block.enable.path)" :disabled="block.enable.readonly"
                    @update:model-value="update(block.enable, $event, '')" />
                </header>
                <Fields v-if="block.fields.length" class="mt-4" :fields="block.fields" :data="draft" @edit="update" @finish="finish" />
              </section>
              <template v-if="active.list">
                <section v-for="(row, i) in rows" :key="i" class="surface">
                  <header class="flex justify-between items-center mb-3">
                    <h2>{{ row[active.list.label] }}</h2>
                    <button class="icon-btn" aria-label="删除" @click="change(write(draft, active.list.path, rows.filter((_, j) => i !== j)), undefined, '已删除')">
                      <Glyph name="delete" />
                    </button>
                  </header>
                  <Fields :fields="active.list.fields" :data="row" :prefix="`${active.list.path}.${i}.`" @edit="update" @finish="finish" />
                </section>
                <MButton variant="tonal" :disabled="rows.length >= active.list.max"
                  @click="change(write(draft, active.list.path, addRow(rows, active.list)))">
                  <Glyph name="add" />添加
                </MButton>
              </template>
            </section>
          </MTransition>
          <footer v-if="!mobile || indexPage" class="flex justify-end gap-2 mt-5">
            <MButton variant="text" @click="load()"><Glyph name="refresh" :size="19" />重新读取</MButton>
            <MButton variant="text" color="error" @click="load(true)"><Glyph name="restart_alt" :size="19" />恢复默认</MButton>
          </footer>
        </div>
      </section>
    </template>
  </div>
</template>

<style scoped>
.settings { display: flex; height: 100dvh; min-width: 0; }
aside, .editor { overflow-y: auto; overscroll-behavior: contain; scrollbar-width: thin; }
aside { flex-shrink: 0; width: 214px; padding: 0 14px 28px; background: var(--color-surface-container-low); transition: width .3s ease; }
.nav-heading { position: sticky; top: 0; z-index: 1; background: inherit; padding: 28px 0 8px; }
aside.collapsed { width: 78px; }
.editor { flex: 1; min-width: 0; padding: 0 max(4vw, (100% - 876px) / 2) 48px; }
.block-head { display: flex; align-items: center; justify-content: space-between; gap: 16px; }
.toolbar { position: sticky; top: 0; z-index: 2; background: var(--color-surface); }
@media (max-width: 800px) {
  .settings { height: auto; }
  .editor { overflow: visible; padding: 0 14px 24px; }
  .toolbar { gap: 0; }
  h1 { font-size: 21px; }
}
</style>
