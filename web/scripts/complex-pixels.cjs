// 複素数の色の図（2D）の画素から、偏角と大きさを逆に求めて、f(z) の値と比べる。零点・極のまわりを回ったときの偏角の増え方も見る。
//
//   xvfb-run -a node scripts/complex-pixels.cjs [--base http://localhost:5191] [--only 名前の一部] [--skip 飛ばす数]
//
// 色の式は偏角 = 色相、明暗 = log₂|w| の小数の部分（src/lib/complexSurface.ts の argColor と同じ）。比べる値は、計算エンジンを使わず、
// この台本の中の複素数の計算で出す。明暗の段（|w| が 2 の累乗）・色相の変わり目の画素は、にじみの分だけ許す。開発サーバーは別に立てておく
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const only = opt('--only', '')
const skip = Number(opt('--skip', 0))

// ───────── 複素数 ─────────
const add = (a, b) => [a[0] + b[0], a[1] + b[1]]
const sub = (a, b) => [a[0] - b[0], a[1] - b[1]]
const mul = (a, b) => [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
const div = (a, b) => { const n = b[0] ** 2 + b[1] ** 2; return [(a[0] * b[0] + a[1] * b[1]) / n, (a[1] * b[0] - a[0] * b[1]) / n] }
const c = (x, y = 0) => [x, y]
const pow = (a, n) => { let r = [1, 0]; for (let k = 0; k < n; k++) r = mul(r, a); return r }
const exp = (a) => [Math.exp(a[0]) * Math.cos(a[1]), Math.exp(a[0]) * Math.sin(a[1])]
const ln = (a) => [Math.log(Math.hypot(...a)), Math.atan2(a[1], a[0])]
const sin = (a) => [Math.sin(a[0]) * Math.cosh(a[1]), Math.cos(a[0]) * Math.sinh(a[1])]
const cos = (a) => [Math.cos(a[0]) * Math.cosh(a[1]), -Math.sin(a[0]) * Math.sinh(a[1])]
const root = (a) => { const r = Math.sqrt(Math.hypot(...a)), t = Math.atan2(a[1], a[0]) / 2; return [r * Math.cos(t), r * Math.sin(t)] }
const conj = (a) => [a[0], -a[1]]
const abs = (a) => [Math.hypot(...a), 0]

/** [LaTeX, 同じ値, [[零点か極の場所, 次数（極は負）]]] */
const CASES = [
  ['z', (z) => z, [[[0, 0], 1]]],
  ['z^2', (z) => pow(z, 2), [[[0, 0], 2]]],
  ['z^3-1', (z) => sub(pow(z, 3), c(1)), [[[1, 0], 1], [[-0.5, Math.sqrt(3) / 2], 1], [[-0.5, -Math.sqrt(3) / 2], 1]]],
  [String.raw`\frac{1}{z}`, (z) => div(c(1), z), [[[0, 0], -1]]],
  [String.raw`\frac{1}{z^2}`, (z) => div(c(1), pow(z, 2)), [[[0, 0], -2]]],
  [String.raw`\frac{z-1}{z+1}`, (z) => div(sub(z, c(1)), add(z, c(1))), [[[1, 0], 1], [[-1, 0], -1]]],
  [String.raw`\frac{z^2-1}{z^2+1}`, (z) => div(sub(pow(z, 2), c(1)), add(pow(z, 2), c(1))), [[[1, 0], 1], [[-1, 0], 1], [[0, 1], -1], [[0, -1], -1]]],
  [String.raw`z+\frac{1}{z}`, (z) => add(z, div(c(1), z)), [[[0, 1], 1], [[0, -1], 1], [[0, 0], -1]]],
  ['e^z', exp, []],
  [String.raw`\sin z`, sin, [[[0, 0], 1], [[Math.PI, 0], 1]]],
  [String.raw`\cos z`, cos, [[[Math.PI / 2, 0], 1]]],
  [String.raw`\tan z`, (z) => div(sin(z), cos(z)), [[[0, 0], 1], [[Math.PI / 2, 0], -1]]],
  [String.raw`\frac{1}{\sin z}`, (z) => div(c(1), sin(z)), [[[0, 0], -1]]],
  [String.raw`\ln z`, ln, [[[1, 0], 1]]],
  [String.raw`\sqrt{z}`, root, []],
  [String.raw`\overline{z}`, conj, [[[0, 0], -1]]],
  [String.raw`z\overline{z}`, (z) => mul(z, conj(z)), [[[0, 0], 0]]],
  [String.raw`z\left|z\right|`, (z) => mul(z, abs(z)), [[[0, 0], 1]]],
  [String.raw`iz+1`, (z) => add(mul(c(0, 1), z), c(1)), [[[0, 1], 1]]],
  [String.raw`\left(z-1\right)^2\left(z+1\right)`, (z) => mul(pow(sub(z, c(1)), 2), add(z, c(1))), [[[1, 0], 2], [[-1, 0], 1]]],
  // 色は頂点の間で補間するので、偏角が 1 マス（3 画素ほど）で 1 rad 以上変わる外側は粗い（docs/debug-log.md の kc43 の残り）
  [String.raw`e^{z^2}`, (z) => exp(pow(z, 2)), [], '既知の粗さ'],
  [String.raw`e^z-1`, (z) => sub(exp(z), c(1)), [[[0, 0], 1]]],
  [String.raw`z^2+iz`, (z) => add(pow(z, 2), mul(c(0, 1), z)), [[[0, 0], 1], [[0, -1], 1]]],
  [String.raw`\frac{z}{1-z^3}`, (z) => div(z, sub(c(1), pow(z, 3))), [[[0, 0], 1], [[1, 0], -1]]],
]

// ───────── 色 ↔ 値 ─────────
// 塗りは少し透けて地と混ざる（画面の値で 0.885 倍 + 17.5。5 つの点で合わせた）ので、混ざる前に戻す
const linear = (v) => { const s = Math.min(1, Math.max(0, (v - 17.5) / 0.885 / 255)); return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4 }
/** 画素 → [偏角, log₂|w| の小数の部分]。複素数の色でなければ null */
function decode(px) {
  const [r, g, b] = [0, 1, 2].map((k) => linear(px[k]))
  const most = Math.max(r, g, b), least = Math.min(r, g, b)
  // 一番明るい成分が m = 0.72 + 0.28 t、一番暗い成分が 0.15 m
  if (most < 0.68 || Math.abs(least / most - 0.15) > 0.03) return null
  const d = most - least
  const h = most === r ? ((g - b) / d + 6) % 6 : most === g ? (b - r) / d + 2 : (r - g) / d + 4
  return [(h / 6) * 2 * Math.PI, (most - 0.72) / 0.28]
}
const turn = (a) => Math.abs(Math.atan2(Math.sin(a), Math.cos(a)))

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  let bad = 0
  const run = async (list) => {
    for (const [latex, f, points, known] of list) {
      const page = await (await browser.newContext({ viewport: { width: 1000, height: 700 } })).newPage()
      await page.goto(base + '/')
      await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
      await page.waitForTimeout(600)
      const toggle = page.locator('button.mode-toggle').first()
      if ((await toggle.innerText()).trim() !== '2D') await toggle.click()
      await page.evaluate((l) => {
        const mf = [...document.querySelectorAll('aside math-field')].reverse().find((q) => q.value === '')
        mf.value = l
        mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
      }, `f\\left(z\\right)=${latex}`)
      // ℂ のボタンで色の図に
      const strip = (text) => page.waitForFunction((t) => [...document.querySelectorAll('.complex-strip button')].some((q) => q.textContent.trim() === t), text, { timeout: 60000 })
      await strip('ℂ')
      await page.evaluate(() => [...document.querySelectorAll('.complex-strip button')].find((q) => q.textContent.trim() === 'ℂ').click())
      await strip('色')
      await page.waitForFunction(() => /ms/.test(document.querySelector('aside li.item')?.textContent ?? ''), null, { timeout: 60000 }).catch(() => {})
      await page.waitForTimeout(2000)
      // 利用者の見る画面を撮って、画素を読む
      const png = (await page.screenshot({ timeout: 90000 })).toString('base64')
      const shot = await page.evaluate(async (png) => {
        const v = window.__viewer
        const box = v.renderer.domElement.getBoundingClientRect()
        const img = new Image()
        img.src = 'data:image/png;base64,' + png
        await img.decode()
        const k = document.createElement('canvas')
        ;[k.width, k.height] = [Math.floor(box.width), Math.floor(box.height)]
        const g = k.getContext('2d')
        g.drawImage(img, -box.left, -box.top)
        const at = (x, y) => { const p = v.toScreen(v.toWorld(v.controls.target.clone().set(x, y, 0))); return [p.x, p.y] }
        const [o, e, n] = [at(0, 0), at(1, 0), at(0, 1)]
        return { w: k.width, h: k.height, css: k.width, o, e, n, data: [...g.getImageData(0, 0, k.width, k.height).data] }
      }, png)
      const scale = shot.w / shot.css
      const [ux, uy] = [(shot.e[0] - shot.o[0]) * scale, (shot.n[1] - shot.o[1]) * scale]
      const pixel = (i, j) => shot.data.slice(4 * (j * shot.w + i), 4 * (j * shot.w + i) + 3)
      const where = (i, j) => [(i + 0.5 - shot.o[0] * scale) / ux, (j + 0.5 - shot.o[1] * scale) / uy]
      let [seen, skipped, wrongArg, wrongSize, first] = [0, 0, 0, 0, '']
      for (let j = 7; j < shot.h; j += 9)
        for (let i = 5; i < shot.w; i += 9) {
          const z = where(i, j)
          // 格子線（座標が整数の所）のそばは、線の色が混ざる
          if (z.some((v, k) => Math.abs(v - Math.round(v)) * Math.abs(k ? uy : ux) < 2.5)) continue
          const got = decode(pixel(i, j))
          const near = [[0, 0], [0.7, 0], [-0.7, 0], [0, 0.7], [0, -0.7]].map(([a, b]) => f([z[0] + a / ux, z[1] + b / uy]))
          // 1 画素の中で値が大きく変わる所（特異点のそば・枝の切れ目）は見ない
          if (!got || !near.every((w) => w.every(Number.isFinite)) || near.some((w) => turn(Math.atan2(w[1], w[0]) - Math.atan2(near[0][1], near[0][0])) > 0.25)) { skipped++; continue }
          seen++
          const w = near[0]
          const arg = turn(got[0] - Math.atan2(w[1], w[0]))
          const sizes = near.map((w) => Math.log2(Math.hypot(...w)))
          const part = (v) => v - Math.floor(v)
          const size = Math.min(...sizes.map((s) => { const d = Math.abs(part(s) - got[1]); return Math.min(d, 1 - d) }))
          if (arg > 0.06) { wrongArg++; first ||= `(${z.map((v) => v.toFixed(3))}) 偏角 ${got[0].toFixed(3)}、正しくは ${Math.atan2(w[1], w[0]).toFixed(3)}` }
          // 混ざる前の色に戻すときの誤差（画面の値で ±3）は、明暗で 0.1 ほど
          if (size > 0.15) { wrongSize++; first ||= `(${z.map((v) => v.toFixed(3))}) 明暗 ${got[1].toFixed(3)}、正しくは ${part(sizes[0]).toFixed(3)}` }
        }
      // 零点・極: 半径 0.45 の円に沿った偏角の増え方 ÷ 2π = 次数
      const orders = points.map(([p, want]) => {
        let sum = 0, last = null
        for (let k = 0; k <= 720; k++) {
          const t = (k / 720) * 2 * Math.PI
          const i = Math.floor(shot.o[0] * scale + (p[0] + 0.45 * Math.cos(t)) * ux), j = Math.floor(shot.o[1] * scale + (p[1] + 0.45 * Math.sin(t)) * uy)
          const got = decode(pixel(i, j))
          if (!got) continue
          if (last !== null) sum += Math.atan2(Math.sin(got[0] - last), Math.cos(got[0] - last))
          last = got[0]
        }
        return [Math.round(sum / (2 * Math.PI)), want]
      })
      const ok = seen > 400 && wrongArg <= seen / 100 && wrongSize <= seen / 100 && orders.every(([a, b]) => a === b)
      if (!ok && !known) bad++
      console.log(`${ok ? 'ok' : known || 'NG'}  ${latex}\t画素 ${seen}（見ない ${skipped}）\t偏角 ${wrongArg}・明暗 ${wrongSize}\t零点・極の次数 ${orders.map((o) => o.join('/')).join(' ')}\t${first}`)
      await page.context().close()
    }
  }
  const list = CASES.slice(skip).filter((k) => k[0].includes(only))
  await Promise.all([run(list.filter((_, k) => k % 2 === 0)), run(list.filter((_, k) => k % 2 === 1))])
  await browser.close()
  console.log(bad ? `合わない式 ${bad}` : `${list.length} 個に、新しい食い違いは無い`)
  process.exitCode = bad ? 1 : 0
})()
