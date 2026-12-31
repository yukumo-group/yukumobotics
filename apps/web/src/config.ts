// Paths and sections come from the device, including fields newer than this UI.
export type Config = Record<string, unknown>
export type FieldValue = string | number | boolean | number[]

export interface Field {
  path: string
  title: string
  type: 'text' | 'password' | 'textarea' | 'number' | 'select' | 'switch' | 'slider' | 'rgb'
  readonly?: boolean
  hint?: string
  unit?: string
  min?: number
  max?: number
  step?: number
  options?: { label: string; value: string }[]
}

interface FieldList {
  path: string
  max: number
  unique: string
  label: string
  defaults: Config
  fields: Field[]
}

export interface Section {
  id: string
  title: string
  group: string
  hint?: string
  fields: Field[]
  blocks?: { title: string; hint?: string; fields: Field[] }[]
  list?: FieldList
  action?: { title: string; confirm: string; endpoint: string }
}

export function read<T = unknown>(obj: Config, path: string): T {
  return path.split('.').reduce<unknown>((value, key) => (value as Config | undefined)?.[key], obj) as T
}

// Copy only the edited branch. History snapshots also retain unknown firmware fields.
export function write(obj: Config, path: string, value: unknown): Config {
  const keys = path.split('.')
  function replace(current: unknown, depth: number): unknown {
    if (depth === keys.length) return value
    const key = keys[depth]
    if (Array.isArray(current)) {
      const copy = current.slice()
      copy[Number(key)] = replace(current[Number(key)], depth + 1)
      return copy
    }
    const record = current as Config | undefined
    return { ...record, [key]: replace(record?.[key], depth + 1) }
  }
  return { ...obj, [keys[0]]: replace(obj[keys[0]], 1) }
}

export function edit(obj: Config, field: Pick<Field, 'path' | 'readonly'>, value: FieldValue, prefix = '') {
  if (field.readonly || read(obj, prefix + field.path) === value) return obj
  return write(obj, prefix + field.path, value)
}

export function addRow(rows: Config[], list: FieldList) {
  const id = Array.from({ length: list.max }, (_, i) => i).find(i => !rows.some(row => row[list.unique] === i))
  if (id === undefined) return rows
  const row = { ...list.defaults, [list.unique]: id, [list.label]: `${list.defaults[list.label]}${id}` }
  return [...rows, row]
}

export function fields(section: Section) {
  return [...section.fields, ...(section.blocks ?? []).flatMap(block => block.fields)]
}

export function invalid(config: Config, section: Section) {
  function check(row: Config, field: Field) {
    if (field.type !== 'number' || field.readonly) return false
    const n = read<number>(row, field.path)
    return !Number.isFinite(n) || n < (field.min ?? -Infinity) || n > (field.max ?? Infinity)
      || ((field.step ?? 1) === 1 && !Number.isInteger(n))
  }
  const problem = fields(section).find(field => check(config, field))
  if (problem || !section.list) return problem
  const rows = read<Config[]>(config, section.list.path)
  return section.list.fields.find(field => rows.some(row => check(row, field)))
}

export function toHex(rgb: number[]) {
  return '#' + rgb.map(n => n.toString(16).padStart(2, '0')).join('')
}

export function fromHex(hex: string) {
  if (!/^#[\da-f]{6}$/i.test(hex)) throw new Error('无效的 RGB 颜色')
  return [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16))
}
