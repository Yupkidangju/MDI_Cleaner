// [v2.0.0] Svelte 앱 진입점
import App from './App.svelte'
import { mount } from 'svelte'

// Svelte 5: mount() API로 루트 컴포넌트 렌더링
const app = mount(App, {
    target: document.getElementById('app')
})

export default app
