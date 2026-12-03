// 文書 5（docs/plan-performance.md）の Q7: 不等式の領域の霧の歩幅可変を、今までの歩き方（決まった歩幅）と比べる。
//
//   cd web && npx vite --port 5181 --strictPort     （別の端末で。5173 は使わない）
//   node tools/fog-check/check.cjs [--gpu] [--url http://localhost:5181] [--only 球] [--fogstep 4.5] [--fognormal 0] [--out 結果.md]
//   （--fogstep: 新しい側の歩幅可変の残し uAdaptive。省くと標準の FOG_STEP_MARGIN。--fognormal 0: 新しい側も陰影の法線を値の差分で）
//
// ページ ?bench=1&set=fog（web/src/lib/bench.ts の runFogCheck）を開き、霧の 4 つのサンプル（球・トーラスの内側・円柱 3 本の共通部分・
// 薄い殻）を 4 つの向きで描いて、次の表を出す:
// - (a) 画素ごとのテクスチャの読みの回数の平均（材質の uProbe = 1 で、読みの回数を色に書いて読む。霧の箱が覆う画素の平均）
// - (b) 2 枚の絵の差（霧の箱が覆う画素のうち、RGB のどれかの差が 3/255・6/255 を超える画素の割合）と、霧が見えている画素の数の比
// 完了の条件（Q7）: (a) の比がサンプルの平均で 1/3 以下、(b) 3/255 超が 1 % 以下・6/255 超が 0.1 % 以下、見える画素が今の 99 % 以上。
// 終わりに、条件を満たしたかを 1 行ずつ出す（満たさなくても終了コードは 0。表を見て判断する）。
//
// 既定はヘッドレスの Chrome（SwiftShader。GPU の無い所でも動く）。--gpu で画面ありの Chrome（本物の GPU）。
// playwright-core（または playwright）が要る。見つからなければ PLAYWRIGHT_DIR に node_modules のあるフォルダを入れる。
const fs = require('fs')
const path = require('path')

function loadPlaywright() {
  const tries = [process.env.PLAYWRIGHT_DIR, path.resolve(__dirname, '../../web'), process.cwd()].filter(Boolean)
  for (const dir of tries) {
    for (const name of ['playwright-core', 'playwright']) {
      try {
        return require(require.resolve(name, { paths: [dir] }))
      } catch {}
    }
  }
  throw new Error('playwright-core が見つからない（npm i playwright-core をどこかで行い、PLAYWRIGHT_DIR にそのフォルダを入れる）')
}

const args = process.argv.slice(2)
const opt = (name, def) => {
  const i = args.indexOf(name)
  return i >= 0 ? args[i + 1] : def
}
const gpu = args.includes('--gpu')
const base = opt('--url', 'http://localhost:5181')
const only = opt('--only', null)
const out = opt('--out', null)
const fogstep = opt('--fogstep', null)
const fognormal = opt('--fognormal', null)

;(async () => {
  const { chromium } = loadPlaywright()
  const browser = await chromium.launch(
    gpu
      ? { channel: 'chrome', headless: false }
      : { channel: 'chrome', headless: true, args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] },
  )
  const page = await browser.newPage({ viewport: { width: 960, height: 640 }, deviceScaleFactor: 1 })
  const errors = []
  page.on('pageerror', (e) => errors.push(e.message))
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text().slice(0, 300))
  })
  const url = `${base}/?bench=1&set=fog${only ? `&only=${encodeURIComponent(only)}` : ''}${fogstep ? `&fogstep=${fogstep}` : ''}${fognormal ? `&fognormal=${fognormal}` : ''}`
  console.log(`開く: ${url}（${gpu ? '画面あり・本物の GPU' : 'ヘッドレス・SwiftShader'}）`)
  await page.goto(url)
  await page.waitForFunction(() => globalThis.__benchResults, null, { timeout: 30 * 60_000, polling: 1000 })
  const res = await page.evaluate(() => globalThis.__benchResults)
  const renderer = await page.evaluate(() => {
    const gl = document.createElement('canvas').getContext('webgl2')
    const ext = gl && gl.getExtension('WEBGL_debug_renderer_info')
    return ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : null
  })
  await browser.close()

  // 完了の条件
  const lines = []
  const ratios = []
  let px = 0
  let o3 = 0
  let o6 = 0
  let seenOld = 0
  let seenNew = 0
  for (const r of res.fog) {
    const w = r.views.reduce((a, v) => a + v.pixels, 0)
    const ro = r.views.reduce((a, v) => a + v.readsOld * v.pixels, 0) / w
    const rn = r.views.reduce((a, v) => a + v.readsNew * v.pixels, 0) / w
    ratios.push(rn / ro)
    px += w
    o3 += r.views.reduce((a, v) => a + v.over3, 0)
    o6 += r.views.reduce((a, v) => a + v.over6, 0)
    const so = r.views.reduce((a, v) => a + v.seenOld, 0)
    const sn = r.views.reduce((a, v) => a + v.seenNew, 0)
    seenOld += so
    seenNew += sn
    lines.push(`- ${r.label}: 読みの比 ${(rn / ro).toFixed(3)}、差 > 3/255 ${((100 * r.views.reduce((a, v) => a + v.over3, 0)) / w).toFixed(3)} %、> 6/255 ${((100 * r.views.reduce((a, v) => a + v.over6, 0)) / w).toFixed(3)} %、見える画素 ${((100 * sn) / so).toFixed(2)} %`)
  }
  const mean = ratios.reduce((a, b) => a + b, 0) / ratios.length
  const shell = res.fog.find((r) => r.label.includes('薄い殻'))
  const shellRatio = shell ? shell.views.reduce((a, v) => a + v.seenNew, 0) / shell.views.reduce((a, v) => a + v.seenOld, 0) : null
  const ok = (b) => (b ? '満たす' : '**満たさない**')
  const summary = [
    `WebGL: ${renderer}`,
    '',
    ...lines,
    '',
    `- (a) 読みの比のサンプルの平均 ${mean.toFixed(3)}（1/3 以下）: ${ok(mean <= 1 / 3)}`,
    `- (b) 差 > 3/255 の画素 ${((100 * o3) / px).toFixed(3)} %（1 % 以下）: ${ok(o3 / px <= 0.01)}、> 6/255 ${((100 * o6) / px).toFixed(3)} %（0.1 % 以下）: ${ok(o6 / px <= 0.001)}`,
    `- (b) 薄い殻の見える画素 ${shellRatio === null ? '—' : `${(100 * shellRatio).toFixed(2)} %`}（99 % 以上）: ${ok(shellRatio === null || shellRatio >= 0.99)}`,
    `- console のエラー: ${errors.length ? errors.join(' / ') : 'なし'}`,
  ].join('\n')
  const text = `${res.text}\n\n${summary}\n`
  console.log(text)
  if (out) fs.writeFileSync(out, text)
})().catch((e) => {
  console.error(e)
  process.exit(1)
})
