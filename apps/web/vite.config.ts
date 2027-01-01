import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { gzipSync } from 'node:zlib'
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import tailwind from '@tailwindcss/vite'
import symbols from '@iconify-json/material-symbols/icons.json' with { type: 'json' }

const icons: Record<string, { body: string }> = symbols.icons

function iconBody(name: string) {
  const key = name.replaceAll('_', '-')
  return (icons[`${key}-outline`] ?? icons[key])?.body
}

function walk(dir: string, files: string[] = []) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name)
    if (statSync(path).isDirectory()) walk(path, files)
    else if (/\.(vue|ts)$/.test(name)) files.push(path)
  }
  return files
}

// Bundle only glyphs the UI can show, including m3ui internals used by this app.
const m3uiIcons = [
  'arrow_drop_down', 'arrow_downward', 'arrow_upward', 'check', 'colorize',
  'palette', 'radio_button_checked', 'radio_button_unchecked', 'tune',
  'unfold_more', 'undo', 'visibility', 'visibility_off',
]
const names = new Set(m3uiIcons)
function addQuotedIcons(text: string) {
  for (const match of text.matchAll(/['"]([a-z][a-z0-9_]*)['"]/g)) {
    if (iconBody(match[1])) names.add(match[1])
  }
}
for (const file of walk(fileURLToPath(new URL('./src', import.meta.url)))) {
  const text = readFileSync(file, 'utf8')
  for (const match of text.matchAll(/<Glyph\b[^>]*>/g)) addQuotedIcons(match[0])
  for (const match of text.matchAll(/\bicon:\s*['"]([a-z0-9_]+)['"]/g)) names.add(match[1])
  if (file.endsWith('SectionNav.vue')) {
    const block = text.match(/const icons:[\s\S]*?\n\}/)
    if (block) addQuotedIcons(block[0])
  }
  if (file.endsWith('Cart.vue')) {
    const block = text.match(/const directions = \[[\s\S]*?\] as const/)
    if (block) addQuotedIcons(block[0])
  }
}
const glyphs = Object.fromEntries([...names].sort().map(name => {
  const body = iconBody(name)
  if (!body) throw new Error(`Missing Material Symbol: ${name}`)
  return [name, body]
}))

export default defineConfig({
  plugins: [
    vue(),
    tailwind(),
    {
      name: 'esp-assets',
      apply: 'build',
      // Vite replaces preload placeholders after user generateBundle hooks.
      writeBundle({ dir }) {
        if (!dir) throw new Error('Missing web output directory')
        for (const name of ['app.js', 'app.css']) {
          const file = join(dir, name)
          writeFileSync(`${file}.gz`, gzipSync(readFileSync(file), { level: 9 }))
        }
      },
    },
  ],
  define: {
    __CART__: process.env.YUKUMO_CART !== '0',
    __SYMBOLS__: JSON.stringify(glyphs),
  },
  server: {
    proxy: { '/api': { target: process.env.YUKUMO_DEVICE || 'http://192.168.4.1', ws: true } },
  },
  build: {
    cssCodeSplit: false,
    modulePreload: false,
    rolldownOptions: {
      output: { codeSplitting: false, entryFileNames: 'app.js', assetFileNames: 'app[extname]' },
    },
  },
})
