// G3（check.cjs）・F1（complex.cjs）で共有する、Playwright の読み込みとブラウザの開き方。
//
// - Playwright は web/node_modules から読む（このフォルダから require しても見つからないため）。
//   `playwright`（ブラウザつき）があればそれ、無ければ `playwright-core`（ブラウザなし。手元の Chrome を使う）
// - 開くブラウザ:
//   - CHROME_CHANNEL（chrome など）を決めたとき、または `playwright-core` しか無いとき: 手元の Chrome を画面ありで開く（本物の GPU）
//   - それ以外: Playwright の Chromium をヘッドレスで（GPU の無い所ではソフトウェアの SwiftShader）
//   - GPU_ANGLE=swiftshader: Chrome でもソフトウェアの WebGL（SwiftShader）にする（本物の GPU と比べるとき）
const path = require('path')
const { createRequire } = require('module')

const root = path.resolve(__dirname, '../..')

function loadChromium() {
  const req = createRequire(process.env.PLAYWRIGHT_FROM ?? path.join(root, 'web/package.json'))
  const names = process.env.PLAYWRIGHT_MODULE ? [process.env.PLAYWRIGHT_MODULE] : ['playwright', 'playwright-core']
  for (const name of names) {
    try {
      return { chromium: req(name).chromium, core: name === 'playwright-core' }
    } catch (e) {
      if (e.code !== 'MODULE_NOT_FOUND') throw e
    }
  }
  throw new Error(`Playwright が見つからない（${names.join('・')}。web で npm install）`)
}

async function launchBrowser() {
  const { chromium, core } = loadChromium()
  const channel = process.env.CHROME_CHANNEL || (core ? 'chrome' : '')
  // 画面ありの Chrome がほかにも開いていると、この窓が裏に回って描画が止まり、検査が何も出さずに待ち続ける（2026-12-11）。
  // web/scripts/check.cjs と同じく、裏に回っても遅くしない
  const args = ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows']
  if (process.env.GPU_ANGLE) args.push(`--use-angle=${process.env.GPU_ANGLE}`, '--enable-unsafe-swiftshader')
  if (!channel) return chromium.launch({ args })
  return chromium.launch({ channel, headless: false, args })
}

/** ページの中で、WebGL の描画をしている GPU の名前を返す */
function rendererName() {
  const gl = document.createElement('canvas').getContext('webgl2')
  if (!gl) return 'WebGL2 なし'
  const dbg = gl.getExtension('WEBGL_debug_renderer_info')
  return dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER)
}

module.exports = { launchBrowser, rendererName }
