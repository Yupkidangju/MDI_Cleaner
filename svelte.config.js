import { vitePreprocess } from '@sveltejs/vite-plugin-svelte'

/** @type {import("@sveltejs/vite-plugin-svelte").SvelteConfig} */
export default {
  // [v2.0.0] Tauri 데스크톱 앱이므로 a11y 경고 비활성화
  onwarn(warning, handler) {
    if (warning.code.startsWith('a11y')) return
    handler(warning)
  },
  preprocess: vitePreprocess(),
}
