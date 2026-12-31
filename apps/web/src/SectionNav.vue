<script setup lang="ts">
import { MList, MListItem, MListSubheader } from '@m3ui-vue/m3ui-vue'
import type { Section } from './config'
defineProps<{ sections: Section[]; active?: Section; mobile?: boolean }>()

const icons: Record<string, string> = {
  wifi: 'wifi', network: 'wifi', web_port: 'router', secrets: 'key', servos: 'settings_input_component',
  led: 'lightbulb', feedback: 'sensors', agent: 'smart_toy', speech: 'volume_up', tts: 'record_voice_over',
  utterance: 'graphic_eq', wake: 'mic', asr: 'mic', deepseek: 'psychology', pins: 'developer_board',
  hardware: 'developer_board', tools: 'build',
}
</script>

<template>
  <MList v-if="mobile" aria-label="设置分类" class="bg-white rounded-3xl">
    <template v-for="(section, index) in sections" :key="section.id">
      <MListSubheader v-if="section.group !== sections[index - 1]?.group">{{ section.group }}</MListSubheader>
      <MListItem :title="section.title" :to="{ path: '/config', hash: '#' + section.id }" clickable>
        <template #leading><Glyph :name="icons[section.id] || 'tune'" class="text-primary" /></template>
        <template #trailing><Glyph name="chevron_right" :size="21" /></template>
      </MListItem>
    </template>
  </MList>
  <nav v-else aria-label="设置分类" class="section-links">
    <template v-for="(section, index) in sections" :key="section.id">
      <h3 v-if="section.group !== sections[index - 1]?.group">{{ section.group }}</h3>
      <RouterLink v-ripple :to="{ path: '/config', hash: '#' + section.id }"
        :aria-current="section === active ? 'page' : undefined" :aria-label="section.title" :title="section.title"
        :class="{ selected: section === active }">
        <Glyph :name="icons[section.id] || 'tune'" :size="21" />
        <span class="label">{{ section.title }}</span>
      </RouterLink>
    </template>
  </nav>
</template>

<style scoped>
h3 { font-size: 12px; padding: 16px 16px 6px; color: var(--color-outline); }
a { display: flex; align-items: center; gap: 14px; height: 44px; padding: 0 16px; border-radius: 24px; font-size: 15px; }
a:hover { background: var(--color-surface-container-high); }
.selected { background: var(--color-secondary-container); color: var(--color-on-secondary-container); font-weight: 600; }
.collapsed h3, .collapsed .label { display: none; }
.collapsed a { padding: 0; justify-content: center; width: 44px; }
</style>
