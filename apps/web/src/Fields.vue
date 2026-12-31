<script setup lang="ts">
import { ref, useId } from 'vue'
import { MColorPicker, MSlider, MSwitch, MTextField, MTooltip } from '@m3ui-vue/m3ui-vue'
import { fromHex, read, toHex, type Config, type Field, type FieldValue } from './config'

const props = withDefaults(defineProps<{ fields: Field[]; data: Config; prefix?: string }>(), { prefix: '' })
const emit = defineEmits<{ edit: [Field, FieldValue, string]; finish: [] }>()
const activeHint = ref<string>()
const id = useId()

function update(field: Field, value: FieldValue) {
  if (field.type === 'number' && value !== '') value = Number(value)
  emit('edit', field, value, props.prefix)
}

function pick(field: Field, hex: string) {
  const rgb = read<number[]>(props.data, field.path)
  if (hex.toLowerCase() !== toHex(rgb)) update(field, fromHex(hex))
}
</script>

<template>
  <div class="fields">
    <div v-for="field in fields" :key="prefix + field.path" class="field"
      :class="`field-${field.type}`" @focusout="emit('finish')">
      <div class="caption">
        <label v-if="field.type === 'switch' || field.type === 'select'" :for="id + field.path">{{ field.title }}</label>
        <span v-else aria-hidden="true" class="truncate">{{ field.title }}</span>
        <MTooltip v-if="field.hint" :text="field.hint" :delay="0"
          :model-value="activeHint === field.path" @update:model-value="activeHint = $event ? field.path : undefined">
          <button type="button" class="icon-btn help" :aria-label="field.title + '说明'" :aria-description="field.hint"
            @click="activeHint = field.path">
            <Glyph :name="field.readonly ? 'lock' : 'info'" :size="15" />
          </button>
        </MTooltip>
        <span v-if="field.type === 'slider'" class="ml-auto tabular-nums text-on-surface-variant">
          {{ read(data, field.path) }}{{ field.unit }}
        </span>
      </div>
      <MSwitch v-if="field.type === 'switch'" :id="id + field.path" :icon="false"
        :model-value="read<boolean>(data, field.path)" :disabled="field.readonly"
        @update:model-value="update(field, $event)" />
      <MSlider v-else-if="field.type === 'slider'" :aria-label="field.title"
        :min="field.min" :max="field.max" :step="field.step" :disabled="field.readonly"
        :model-value="read<number>(data, field.path)" @update:model-value="update(field, $event)"
        @change="emit('finish')" />
      <select v-else-if="field.type === 'select'" :id="id + field.path" :value="read(data, field.path)" :disabled="field.readonly"
        @change="update(field, ($event.target as HTMLSelectElement).value)">
        <option v-for="option in field.options" :key="option.value" :value="option.value">{{ option.label }}</option>
      </select>
      <MColorPicker v-else-if="field.type === 'rgb'" tonal variant="filled" mode="auto"
        :label="field.title" :model-value="toHex(read(data, field.path))" :disabled="field.readonly"
        @update:model-value="pick(field, $event)" @blur="emit('finish')" />
      <MTextField v-else tonal label-position="inside" label-always-minimized
        :model-value="String(read(data, field.path) ?? '')" :label="field.title"
        :type="field.type" :multiline="field.type === 'textarea'" auto-grow :max-rows="10"
        :disabled="field.readonly" :suffix="field.unit" :min="field.min" :max="field.max" :step="field.step"
        :autocomplete="field.type === 'password' ? 'new-password' : 'off'"
        :placeholder="field.type === 'password' ? '留空保持不变' : undefined"
        @update:model-value="update(field, $event)" />
    </div>
  </div>
</template>

<style scoped>
.fields { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 255px), 1fr)); gap: 18px 24px; }
.field { position: relative; min-width: 0; }
.field-textarea { grid-column: 1 / -1; }
.field-switch { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
.caption { display: flex; align-items: center; min-height: 24px; font-size: 14px; font-weight: 500; }
.help { width: 24px; height: 24px; color: var(--color-outline); pointer-events: auto; }
.help:hover, .help:focus-visible { color: var(--color-primary); }
/* M3UI's inside label has no slot. Keep its text for sizing and accessibility,
   and align the separate help button with a matching invisible text run. */
.field:not(.field-switch, .field-slider) .caption {
  position: absolute; z-index: 1; inset: 4px 16px auto;
  color: var(--color-on-surface-variant); font-size: var(--text-label-small); pointer-events: none;
}
/* The small Chinese label sits slightly above the center of its line box. */
.field:not(.field-switch, .field-slider) .help { translate: 0 -1.5px; }
.field:not(.field-slider) .caption > .truncate { visibility: hidden; }
.field.field-rgb .caption { left: 52px; right: 48px; }
select { width: 100%; height: 56px; background: var(--color-surface-container); border-radius: 12px; padding: 16px 16px 0; }
</style>
