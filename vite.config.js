import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

// [v2.0.0] Vite + Svelte + Tauri 통합 설정
export default defineConfig({
  plugins: [svelte()],
  server: {
    port: 1420,
    strictPort: true
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true
  }
})
