// 4 次元の行の、断面の値・回転を続けて動かしたときの滑らかさと、速く変えたときに古い図が後から出ないかを、手元の Chrome で測る。
//
//   node scripts/measure-motion.cjs [--base http://localhost:5191] [--row <LaTeX>] [--seconds 4] [--keys] [--json 出力]
//
// 出すもの（ミリ秒）:
// - コマの間隔（requestAnimationFrame）の中央値・95% 点・最長と、その間に図が替わった回数・替わる間隔の中央値
// - 手を止めてから、最後に図が替わるまでの時間と、止まった後の三角形の数
// - w を 0 → 2 → 0.6 → −1 → 1.1 と 60 ms ごとに変えたとき、最後が空のままか（途中の図が後から出たら NG）
// 測る間は、この Chrome のほかに重い仕事をさせない。開発サーバーは別に立てておく。
const { chromium } = require('playwright-core')
const fs = require('node:fs')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191').replace(/\/$/, '')
const seconds = Number(opt('--seconds', '4'))
const ROWS = args.includes('--row')
  ? [opt('--row', '')]
  : [String.raw`x^2+2y^2+z^2+3w^2=1`, String.raw`x^2+2y^2+z^2+3w^2\le 1`, String.raw`\left|x\right|\le1,\left|y\right|\le1,\left|z\right|\le1,\left|w\right|\le1`]
/** つまみを押したまま動かすか（--keys なら、押さずに値だけを変える。キーボードの矢印と同じ道） */
const HOLD = !args.includes('--keys')
let failed = false

async function open(browser, latex) {
  const page = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
  page.on('pageerror', (e) => console.log('  誤り:', e.message.slice(0, 200)))
  await page.goto(base + '/', { timeout: 90000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  // 図が替わった時刻と三角形の数を書き留める。計算し直さずに動かす道（回すだけ・画素ごとの式の定数だけ）も、替わったと数える（n は無し）
  await page.evaluate(() => {
    const v = window.__viewer
    window.__drawn = []
    const own = v.setPlot.bind(v)
    v.setPlot = (id, mesh, style) => {
      window.__drawn.push({ t: performance.now(), n: mesh.indices.length / 3 + (mesh.extra?.length ? 0.5 : 0), id })
      return own(id, mesh, style)
    }
    for (const name of ['setPlotTransform', 'setGpuSlice']) {
      const f = v[name].bind(v)
      v[name] = (id, x, k) => {
        const r = f(id, x, k)
        if (name === 'setGpuSlice' ? r : x) window.__drawn.push({ t: performance.now(), n: null, id })
        return r
      }
    }
    window.__since = performance.now()
  })
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  const up = page.locator('aside button', { hasText: '次元を 4 にする' })
  await up.first().waitFor({ timeout: 30000 })
  await up.first().evaluate((b) => b.click())
  await page.waitForTimeout(1000)
  await quiet(page)
  return page
}

/** 設定の「次元」か「回転」の頁を開き、つまみ `label` を出す */
async function panel(page, cat, label) {
  const at = `input[aria-label="${label}"]`
  if (await page.locator(at).count()) return
  if (!(await page.locator('.settings-card').count())) await page.evaluate(() => [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === '設定').click())
  await page.waitForSelector('.settings-card', { state: 'attached' })
  await page.evaluate(() => document.querySelector('.settings-card .back')?.click())
  await page.waitForSelector('.settings-card .cat', { state: 'attached' })
  await page.evaluate((cat) => [...document.querySelectorAll('.settings-card .cat')].find((b) => b.querySelector('.cat-label').textContent.includes(cat)).click(), cat)
  await page.waitForSelector(at, { state: 'attached', timeout: 10000 })
}
/** つまみ `label` を値 `v` にする */
async function put(page, label, v) {
  await page.evaluate(([label, v]) => { const i = document.querySelector(`input[aria-label="${label}"]`); window.__since = performance.now(); i.value = String(v); i.dispatchEvent(new Event('input', { bubbles: true })); i.dispatchEvent(new Event('change', { bubbles: true })) }, [label, v])
  await quiet(page)
}

/** 図が `ms` ミリ秒替わらず、計算中の行も無くなるまで待つ */
async function quiet(page, ms = 2000) {
  await page.waitForFunction(
    (ms) => {
      const last = Math.max(window.__drawn.at(-1)?.t ?? 0, window.__since)
      return performance.now() - last > ms && !document.querySelector('aside').innerText.includes('計算中')
    },
    ms, { timeout: 60000, polling: 100 },
  )
}

const quantile = (list, q) => [...list].sort((a, b) => a - b)[Math.min(list.length - 1, Math.floor(q * list.length))] ?? NaN
const round = (v) => Math.round(v * 10) / 10

/** つまみ `label` を押す（押している間だけ、画面は粗く速い計算にする。値だけを変えると、キーボードで動かしたときの道になる） */
async function press(page, label) {
  if (!HOLD) return
  const at = page.locator(`input[aria-label="${label}"]`).first()
  await at.scrollIntoViewIfNeeded()
  const box = await at.boundingBox()
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2)
  await page.mouse.down()
}

/** つまみ `label` を、`from` と `to` の間で往復させながら測る */
async function sweep(page, label, from, to) {
  await press(page, label)
  const out = await page.evaluate(
    ({ label, from, to, seconds }) =>
      new Promise((done) => {
        const input = document.querySelector(`input[aria-label="${label}"]`)
        if (!input) return done(null)
        window.__drawn = []
        window.__since = performance.now() + 1000 * seconds
        const frames = []
        const start = performance.now()
        let last = 0
        const step = (now) => {
          if (last) frames.push(now - last)
          last = now
          const s = (now - start) / 1000
          if (s >= seconds) {
            // 手を離す
            input.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1 }))
            input.dispatchEvent(new Event('change', { bubbles: true }))
            return done({ frames, start, stop: performance.now() })
          }
          // 2 秒で 1 往復
          const u = Math.abs(((s % 2) + 2) % 2 - 1)
          input.value = String(to + (from - to) * u)
          input.dispatchEvent(new Event('input', { bubbles: true }))
          requestAnimationFrame(step)
        }
        requestAnimationFrame(step)
      }),
    { label, from, to, seconds },
  )
  if (HOLD) await page.mouse.up()
  if (!out) return null
  await quiet(page)
  const drawn = await page.evaluate(() => window.__drawn)
  const during = drawn.filter((d) => d.t <= out.stop).map((d) => d.t)
  const gaps = during.slice(1).map((t, k) => t - during[k])
  const end = drawn.filter((d) => d.n !== null).at(-1)
  return {
    frames: { median: round(quantile(out.frames, 0.5)), p95: round(quantile(out.frames, 0.95)), max: round(Math.max(...out.frames)) },
    drawn: { count: during.length, gap: round(quantile(gaps, 0.5)) },
    settle: end && end.t > out.stop ? round(end.t - out.stop) : 0,
    triangles: end?.n ?? null,
  }
}

/** 速く変えて、最後の値の図だけが残るか */
async function race(page, values) {
  await press(page, 'w の値')
  await page.evaluate(
    async ({ values }) => {
      const input = document.querySelector('input[aria-label="w の値"]')
      window.__drawn = []
      window.__since = performance.now() + 60 * values.length
      for (const v of values) {
        input.value = String(v)
        input.dispatchEvent(new Event('input', { bubbles: true }))
        window.__changed = performance.now()
        window.__drawn.push({ t: window.__changed, w: v, n: null })
        await new Promise((r) => setTimeout(r, 60))
      }
      input.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1 }))
    },
    { values },
  )
  if (HOLD) await page.mouse.up()
  await quiet(page, 3000)
  return page.evaluate(() => ({ all: window.__drawn.map((d) => `${Math.round(d.t - window.__changed)}:${d.w === undefined ? d.n : `w=${d.w}`}`).join(' '), after: window.__drawn.filter((d) => d.n !== null && d.t > window.__changed).map((d) => ({ t: Math.round(d.t - window.__changed), n: d.n })), text: document.querySelector('aside li.item')?.innerText.replace(/\s+/g, ' ').slice(0, 200) }))
}

async function main() {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=2000,50'] })
  const results = []
  try {
    for (const row of ROWS) {
      const page = await open(browser, row)
      const W = 'w の値'
      const XW = 'xw 平面の回転角'
      await panel(page, '次元', W)
      const r = { row, slice: await sweep(page, W, -0.5, 0.5) }
      await put(page, W, 0.3)
      await panel(page, '回転', XW)
      // 式は標準では、その式だけの回転で描く。全体の回転で動くようにする
      await page.evaluate(() => { const c = [...document.querySelectorAll('.settings-card label')].find((l) => /式\s*1/.test(l.innerText))?.querySelector('input'); if (c && !c.checked) c.click() })
      r.rotation = await sweep(page, XW, -90, 90)
      await put(page, XW, 0)
      await panel(page, '次元', W)
      const quick = await race(page, [0, 2, 0.6, -1, 1.1])
      const last = quick.after.at(-1)
      r.race = { ok: !last || last.n === 0, after: quick.after }
      if (!r.race.ok) failed = true
      results.push(r)
      console.log(`\n${row}`)
      for (const [name, s] of [['断面 w', r.slice], ['回転 xw', r.rotation]]) {
        console.log(s ? `  ${name}: コマの間隔 中央 ${s.frames.median}・95% ${s.frames.p95}・最長 ${s.frames.max} ms、図の替わり ${s.drawn.count} 回（中央 ${s.drawn.gap} ms ごと）、止めてから細かい図まで ${s.settle} ms（三角形 ${s.triangles}）` : `  ${name}: つまみが見つからない`)
      }
      console.log(`  速く変えて最後が空: ${r.race.ok ? 'ok' : 'NG'}（最後の値からの時刻:三角形の数 ${quick.all}）`)
      await page.context().close()
    }
  } finally {
    await browser.close()
  }
  const file = opt('--json', '')
  if (file) fs.writeFileSync(file, JSON.stringify(results, null, 1))
  if (failed) process.exitCode = 1
}
main()
