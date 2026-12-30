// 行の多い一覧を開いて、画面の糸（メインスレッド）がどれだけ止まるかを測る（docs/perf/load.md）。
//
//   node scripts/check-load.cjs --base http://localhost:5191 [--rows 200] [--case curves|points|sets] [--budget 60000] [--profile 出力.cpuprofile]
//
// ?bench=1&set=catalog の口（window.__catalog）で行を貼る。1 行目はスライダー a、2 行目は a を使う行、残りは a に関係の無い行。
// 出すもの（JSON 1 行）: 初めの図まで・全部落ち着くまで・スライダーを 20 歩動かす間の 1 歩の時間・50 ms より長く止まった回数と最長・
// 1 歩で頼んだ計算の数・JS のメモリ。画面は小さく（--size 700x420。描く時間でなく、行の数で増える仕事を見るため）。クラウドの Chrome は画面なし・SwiftShader なので、描く時間は手元と比べない
const { chromium } = require('playwright-core')
const fs = require('fs')

const args = process.argv.slice(2)
const opt = (name, other) => (args.includes(`--${name}`) ? args[args.indexOf(`--${name}`) + 1] : other)
const base = opt('base', 'http://localhost:5191')
const n = Number(opt('rows', '200'))
const kind = opt('case', 'curves')
const budget = Number(opt('budget', '60000'))
const profile = opt('profile', null)
const [width, height] = opt('size', '700x420').split('x').map(Number)
const exe = opt('chrome', fs.existsSync('/opt/pw-browsers/chromium') ? '/opt/pw-browsers/chromium' : undefined)

const many = {
  curves: (k) => `f_{${k}}(x)=\\frac{\\sin(${k}x)}{${k}}`,
  points: (k) => `p_{${k}}=\\left(\\frac{${k}}{100},\\cos ${k}\\right)`,
  sets: (k) => `A_{${k}}=\\left\\{(x,y)\\mid x^2+y^2\\le\\frac{${k}}{50}\\right\\}`,
}[kind]
const lines = ['a=0.7', 'y=ax+1', ...Array.from({ length: n - 2 }, (_, k) => many(k + 1))]

;(async () => {
  const browser = await chromium.launch({ executablePath: exe, args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] })
  const page = await browser.newPage({ viewport: { width, height } })
  const errors = []
  page.on('pageerror', (e) => errors.push(String(e).slice(0, 200)))
  await page.addInitScript(() => {
    window.__long = []
    new PerformanceObserver((l) => l.getEntries().forEach((e) => window.__long.push([e.startTime, e.duration]))).observe({ entryTypes: ['longtask'] })
    // 計算担当への頼みの数
    window.__asked = 0
    const post = Worker.prototype.postMessage
    Worker.prototype.postMessage = function (...a) {
      window.__asked++
      return post.apply(this, a)
    }
  })
  await page.goto(`${base}/?bench=1&set=catalog`, { waitUntil: 'load' })
  await page.waitForFunction(() => window.__catalog, null, { timeout: 60000 })
  const cdp = await page.context().newCDPSession(page)
  if (profile) {
    await cdp.send('Profiler.enable')
    await cdp.send('Profiler.setSamplingInterval', { interval: 1000 })
    await cdp.send('Profiler.start')
  }
  const opened = await page.evaluate(
    async ({ lines, budget }) => {
      window.__long.length = 0
      window.__asked = 0
      const t0 = performance.now()
      let first = null
      const watch = setInterval(() => {
        if (first === null && window.__catalog.report().some((r) => r.kind)) first = performance.now() - t0
      }, 200)
      const got = await window.__catalog.load(lines, { flat: true, dims: 3, half: 5, budget, sliders: false })
      clearInterval(watch)
      const long = window.__long.filter((l) => l[0] >= t0)
      const report = window.__catalog.report()
      return {
        first,
        all: performance.now() - t0,
        settled: got.settled,
        asked: window.__asked,
        long: long.length,
        longest: Math.max(0, ...long.map((l) => l[1])),
        blocked: long.reduce((s, l) => s + l[1], 0),
        answered: report.filter((r) => r.kind).length,
        wrong: report.filter((r) => r.error).length,
        error: report.find((r) => r.error)?.error,
        heap: performance.memory?.usedJSHeapSize / 1e6,
      }
    },
    { lines, budget },
  )
  // 1 行目のスライダーを 1 歩ずつ
  const moved = await page.evaluate(async () => {
    const slider = document.querySelector('input[type=range]')
    if (!slider) return null
    window.__long.length = 0
    window.__asked = 0
    const steps = []
    const t0 = performance.now()
    for (let k = 1; k <= 20; k++) {
      const t = performance.now()
      slider.value = String(0.7 + k / 100)
      slider.dispatchEvent(new Event('input', { bubbles: true }))
      steps.push(performance.now() - t)
      await new Promise((r) => requestAnimationFrame(() => setTimeout(r, 0)))
      steps[steps.length - 1] = performance.now() - t
    }
    const ms = performance.now() - t0
    slider.dispatchEvent(new Event('change', { bubbles: true }))
    await new Promise((r) => setTimeout(r, 1500))
    steps.sort((a, b) => a - b)
    return { step: steps[10], slowest: steps[19], ms, asked: window.__asked, long: window.__long.length, longest: Math.max(0, ...window.__long.map((l) => l[1])) }
  })
  if (profile) {
    const p = await cdp.send('Profiler.stop')
    fs.writeFileSync(profile, JSON.stringify(p.profile))
  }
  const round = (o) => o && Object.fromEntries(Object.entries(o).map(([k, v]) => [k, typeof v === 'number' ? Math.round(v * 10) / 10 : v]))
  console.log(JSON.stringify({ case: kind, rows: n, opened: round(opened), moved: round(moved), errors: errors.slice(0, 3) }))
  await browser.close()
})()
