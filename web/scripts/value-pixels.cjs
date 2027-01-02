// 値の色の図（2D の z = f(x, y)）の画素の色を、式の下の凡例の帯の色に当てて値に戻し、f(x, y) と比べる。凡例の両端の数も見る。
//
//   xvfb-run -a node scripts/value-pixels.cjs [--base http://localhost:5191] [--only 名前の一部]
//
// 比べる値は、計算エンジンを使わず、この台本の中の JavaScript の関数で出す。等値線・格子線のそばの画素は、線の色が混ざるので見ない。
// 塗りは少し透けて地と混ざるので、帯の色 → 画素の色の 1 次の関係を全部の画素から合わせてから戻す。開発サーバーは別に立てておく
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const only = opt('--only', '')
const { sin, cos, exp, hypot, abs, max, min, log, sqrt, floor, tanh, atan } = Math
const mod = (a, n) => a - n * floor(a / n)

/** [LaTeX, 同じ値] */
const CASES = [
  ['x+y', (x, y) => x + y], ['x^2+y^2', (x, y) => x * x + y * y], ['xy', (x, y) => x * y], ['x^2-y^2', (x, y) => x * x - y * y], [String.raw`\sin x\cos y`, (x, y) => sin(x) * cos(y)], ['e^{-x^2-y^2}', (x, y) => exp(-x * x - y * y)],
  [String.raw`\frac{1}{1+x^2+y^2}`, (x, y) => 1 / (1 + x * x + y * y)], [String.raw`\sqrt{x^2+y^2}`, hypot], [String.raw`\left|x\right|+\left|y\right|`, (x, y) => abs(x) + abs(y)], [String.raw`\max(x,y)`, (x, y) => max(x, y)], [String.raw`\min(x,y)`, (x, y) => min(x, y)],
  ['x', (x) => x], ['y^2', (x, y) => y * y], ['x^3-3xy^2', (x, y) => x ** 3 - 3 * x * y * y], [String.raw`\sin\left(xy\right)`, (x, y) => sin(x * y)], [String.raw`\tanh\left(x-y\right)`, (x, y) => tanh(x - y)], [String.raw`\ln\left(1+x^2+y^2\right)`, (x, y) => log(1 + x * x + y * y)],
  ['1000x', (x) => 1000 * x], ['0.001xy', (x, y) => 0.001 * x * y], ['-x^2-y^2', (x, y) => -x * x - y * y], [String.raw`\sqrt{25-x^2-y^2}`, (x, y) => sqrt(25 - x * x - y * y)], [String.raw`\lfloor x\rfloor+y`, (x, y) => floor(x) + y], [String.raw`\arctan y`, (x, y) => atan(y)],
  [String.raw`xe^{-x^2-y^2}`, (x, y) => x * exp(-x * x - y * y)], ['x^2+y^2+100', (x, y) => x * x + y * y + 100], [String.raw`\cos\left(x+y\right)`, (x, y) => cos(x + y)], [String.raw`\operatorname{mod}\left(x,2\right)`, (x) => mod(x, 2)], [String.raw`\left(x^2+y^2-4\right)^2`, (x, y) => (x * x + y * y - 4) ** 2],
  [String.raw`x^2+y^2,\ x^2+y^2\le 9`, (x, y) => (x * x + y * y <= 9 ? x * x + y * y : NaN)], [String.raw`\frac{x}{1+y^2}`, (x, y) => x / (1 + y * y)], [String.raw`e^x`, (x) => exp(x)], [String.raw`\frac1x`, (x) => 1 / x],
]

const solve3 = (pairs) => {
  // v ≈ a u + b の最小 2 乗
  const n = pairs.length
  const [su, sv] = pairs.reduce(([a, b], [u, v]) => [a + u, b + v], [0, 0]).map((s) => s / n)
  const [cuv, cuu] = pairs.reduce(([a, b], [u, v]) => [a + (u - su) * (v - sv), b + (u - su) ** 2], [0, 0])
  const a = cuu > 0 ? cuv / cuu : 1
  return [a, sv - a * su]
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  let bad = 0
  const run = async (list) => {
    for (const [latex, f] of list) {
      const page = await (await browser.newContext({ viewport: { width: 1000, height: 700 } })).newPage()
      await page.goto(base + '/')
      await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
      await page.waitForTimeout(500)
      const toggle = page.locator('button.mode-toggle').first()
      if ((await toggle.innerText()).trim() !== '2D') await toggle.click()
      await page.evaluate((l) => {
        const mf = [...document.querySelectorAll('aside math-field')].reverse().find((q) => q.value === '')
        mf.value = l
        mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
      }, `z=${latex}`)
      const shown = await page.waitForFunction(() => document.querySelector('aside .value-bar .bar')?.style.background, null, { timeout: 30000 }).then(() => true, () => false)
      if (!shown) {
        console.log(`NG  ${latex}\t凡例の帯が出ない`)
        bad++
        await page.context().close()
        continue
      }
      await page.waitForTimeout(1500)
      // 帯と同じ背景の長い帯を、横の欄の上に置いて一緒に撮る（数字と目盛りが重ならないように）
      const legend = await page.evaluate(() => {
        const bar = document.querySelector('aside .value-bar .bar')
        const copy = document.createElement('div')
        copy.id = 'copy-bar'
        copy.style.cssText = 'position:fixed;left:0;top:0;width:256px;height:12px;z-index:99999;border-radius:0'
        copy.style.background = bar.style.background
        document.body.append(copy)
        return { title: bar.parentElement.getAttribute('title'), labels: [...bar.querySelectorAll('.num')].map((n) => [n.textContent, parseFloat(n.style.left) / 100]) }
      })
      const png = (await page.screenshot({ timeout: 90000 })).toString('base64')
      const shot = await page.evaluate(async (png) => {
        const v = window.__viewer
        const box = v.renderer.domElement.getBoundingClientRect()
        const img = new Image()
        img.src = 'data:image/png;base64,' + png
        await img.decode()
        const grab = (x, y, w, h) => {
          const k = document.createElement('canvas')
          ;[k.width, k.height] = [w, h]
          const g = k.getContext('2d')
          g.drawImage(img, -x, -y)
          return [...g.getImageData(0, 0, w, h).data]
        }
        const at = (x, y) => { const p = v.toScreen(v.toWorld(v.controls.target.clone().set(x, y, 0))); return [p.x, p.y] }
        const [w, h] = [Math.floor(box.width), Math.floor(box.height)]
        return { w, h, o: at(0, 0), e: at(1, 0), n: at(0, 1), data: grab(box.left, box.top, w, h), bar: grab(0, 6, 256, 1) }
      }, png)
      const number = (s) => Number(s.replace('−', '-').replace(/[,\s]/g, ''))
      const ends = /値の色: (\S+) 〜 (\S+?)(?:。|$)/.exec(legend.title ?? '')
      const [lo, hi] = ends ? [number(ends[1]), number(ends[2])] : [NaN, NaN]
      const bar = Array.from({ length: 256 }, (_, k) => shot.bar.slice(4 * k, 4 * k + 3))
      const [ux, uy] = [shot.e[0] - shot.o[0], shot.n[1] - shot.o[1]]
      const where = (i, j) => [(i + 0.5 - shot.o[0]) / ux, (j + 0.5 - shot.o[1]) / uy]
      // 画面に出ている値の範囲
      let [least, most] = [Infinity, -Infinity]
      for (let j = 0; j < shot.h; j += 2) for (let i = 0; i < shot.w; i += 2) { const v = f(...where(i, j)); if (Number.isFinite(v)) [least, most] = [min(least, v), max(most, v)] }
      const pick = []
      for (let j = 6; j < shot.h - 6; j += 7)
        for (let i = 6; i < shot.w - 6; i += 7) {
          const z = where(i, j)
          if (z.some((v, k) => abs(v - Math.round(v)) * abs(k ? uy : ux) < 3)) continue
          const p = [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].map(([a, b]) => shot.data.slice(4 * ((j + b) * shot.w + i + a), 4 * ((j + b) * shot.w + i + a) + 3))
          const v = f(...z)
          const around = [[1, 0], [-1, 0], [0, 1], [0, -1]].map(([a, b]) => f(z[0] + a / ux, z[1] + b / uy))
          // 等値線・文字・段の境のそば
          if (p.some((q) => q.some((c, k) => abs(c - p[0][k]) > 9))) continue
          if (!Number.isFinite(v) || around.some((w) => !(abs(w - v) < 0.1 * (hi - lo)))) continue
          pick.push([z, v, p[0]])
        }
      const t = (v) => min(1, max(0, (v - lo) / (hi - lo)))
      const color = (s) => { const x = s * 255, k = min(254, floor(x)); return bar[k].map((c, a) => c + (x - k) * (bar[k + 1][a] - c)) }
      const fit = [0, 1, 2].map((a) => solve3(pick.map(([, v, p]) => [color(t(v))[a], p[a]])))
      const mixed = bar.map((c) => c.map((u, a) => fit[a][0] * u + fit[a][1]))
      let [wrong, worst, first] = [0, 0, '']
      for (const [z, v, p] of pick) {
        // 画素の色にいちばん近い帯の場所（同じくらい近い所のうち、正しい値に近いほう）
        const far = mixed.map((c) => hypot(...c.map((u, a) => u - p[a])))
        const near = min(...far)
        let off = 1
        far.forEach((d, k) => { if (d <= near + 2.5) off = min(off, abs(k / 255 - t(v))) })
        worst = max(worst, off)
        if (off > 0.03 || near > 12) { wrong++; first ||= `(${z.map((u) => u.toFixed(3))}) 値 ${v.toFixed(4)}、色は帯の ${(far.indexOf(near) / 255).toFixed(3)}（正しくは ${t(v).toFixed(3)}）` }
      }
      // 凡例の数: 帯の上の場所と値が 1 次で対応するか
      const labels = legend.labels.filter(([s, at]) => !(abs(lo + at * (hi - lo) - number(s)) <= 0.02 * (hi - lo) + 1e-9))
      const ok = pick.length > 300 && wrong <= pick.length / 100 && labels.length === 0
      if (!ok) bad++
      console.log(`${ok ? 'ok' : 'NG'}  z=${latex}\t画素 ${pick.length}・違う ${wrong}（最大 ${worst.toFixed(3)}）\t凡例 ${lo} 〜 ${hi}、画面の値 ${least.toPrecision(4)} 〜 ${most.toPrecision(4)}\t${labels.length ? `数の位置が違う ${JSON.stringify(labels)}` : ''}\t${first}`)
      await page.context().close()
    }
  }
  const list = CASES.filter((k) => k[0].includes(only))
  await Promise.all([run(list.filter((_, k) => k % 2 === 0)), run(list.filter((_, k) => k % 2 === 1))])
  await browser.close()
  console.log(bad ? `合わない式 ${bad}` : `${list.length} 個とも合う`)
  process.exitCode = bad ? 1 : 0
})()
