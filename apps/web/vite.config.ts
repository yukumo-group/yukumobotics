import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { gzipSync } from 'node:zlib'
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import tailwind from '@tailwindcss/vite'
import symbols from '@iconify-json/material-symbols/icons.json' with { type: 'json' }

// Keep just these glyphs as offline fallbacks for the captive portal.
const names = `add arrow_downward arrow_upward arrow_forward arrow_back bluetooth
  chat_bubble check close colorize delete delete_sweep chevron_right gamepad graphic_eq
  lightbulb center_focus_strong mic palette refresh restart_alt router unfold_more
  settings settings_input_component smart_toy speed tune undo redo volume_up wifi
  key psychology sensors network_ping menu menu_open info lock
  developer_board build record_voice_over`.split(/\s+/).sort()
const icons: Record<string, { body: string }> = symbols.icons
const glyphs = Object.fromEntries(names.map(name => {
  const key = name.replaceAll('_', '-')
  return [name, (icons[`${key}-outline`] ?? icons[key]).body]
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
