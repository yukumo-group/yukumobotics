import assert from 'node:assert/strict'
import test from 'node:test'
import { readFileSync } from 'node:fs'
import { addRow, edit, fields, fromHex, invalid, read, toHex, type Config, type Section } from '../src/config.ts'

const schema: Section[] = JSON.parse(readFileSync(new URL('../../../firmware/src/config/web/schema.json', import.meta.url), 'utf8'))

test('section IDs and non-list paths are unique and password fields have no defaults', () => {
  assert.equal(new Set(schema.map(s => s.id)).size, schema.length)
  const all = schema.flatMap(fields)
  assert.equal(new Set(all.map(f => f.path)).size, all.length)
  assert.equal(all.some(f => f.path.startsWith('secrets.wifi_')), false)
  for (const field of all.filter(f => f.type === 'password')) {
    assert.ok(!('default' in field || 'value' in field))
  }
})

test('an unfamiliar section preserves unknown fields and immutable snapshots', () => {
  const original = { newModule: { enabled: false, raw: 42 }, hidden: [1, 2] }
  const next = edit(original, { path: 'newModule.enabled' }, true)
  assert.equal(original.newModule.enabled, false)
  assert.deepEqual(next.newModule, { enabled: true, raw: 42 })
  assert.equal(next.hidden, original.hidden)
  assert.equal(edit(next, { path: 'newModule.raw', readonly: true }, 0), next)
})

test('servo settings allocate free channels and expose one center action with per-axis midpoints', () => {
  const section = schema.find(s => s.id === 'servos')
  assert.ok(section?.list)
  const { list } = section
  const rows = addRow([{ ...list.defaults, mid_us: 1470 }], list)
  assert.equal(rows[1].channel, 1)
  assert.equal(section.action?.endpoint, 'servos/center')
  assert.ok(!list.fields.some(f => f.path === 'calibrated'))
  const midpoint = list.fields.find(f => f.path === 'mid_us')
  assert.ok(midpoint)
  const next = edit({ servos: rows }, midpoint, 1530, 'servos.1.')
  const updated = read<Config[]>(next, 'servos')
  assert.deepEqual(updated.map(a => a.mid_us), [1470, 1530])
  assert.deepEqual(Object.keys(updated[1]), Object.keys(list.defaults))
  assert.equal(invalid({ servos: [{ ...list.defaults, channel: 16 }] }, section)?.path, 'channel')
})

test('numeric bounds apply across blocks, and every RGB byte round-trips', () => {
  const field = { type: 'number', title: 'Port', path: 'port', min: 1, max: 65535 } as const
  const section: Section = {
    id: 'test', title: 'Test', group: 'Test', fields: [], blocks: [{ title: 'Network', fields: [field] }],
  }
  for (const port of ['', 1.5, 0, 65536]) assert.equal(invalid({ port }, section), field)
  assert.equal(invalid({ port: 80 }, section), undefined)
  for (let n = 0; n <= 255; n++) {
    const rgb = [255, 0, n]
    assert.deepEqual(fromHex(toHex(rgb)), rgb)
  }
  assert.throws(() => fromHex('#ff0000ff'))
})
