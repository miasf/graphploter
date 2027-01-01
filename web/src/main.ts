import { mount } from 'svelte'
import './app.css'
import './touch.css'
import App from './App.svelte'
import { setupKeyboard } from './lib/mathSetup'
import { installTapGuard } from './lib/tapGuard'

setupKeyboard()
// 画面全体のタップの守り（文書 24 の ML3）。配置が動いた直後・動いている間の誤タップを捨てる
installTapGuard()

const app = mount(App, {
  target: document.getElementById('app')!,
})

export default app
