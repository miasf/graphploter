// 小さすぎて見えない図形・表示範囲から遠い図形の文と、寄るボタン（core/src/near.rs・ViewNotes.svelte）を、手元の Chrome で確かめる。
//
//   node scripts/check-near.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 文が出る。寄る・戻すの前後で、式の欄・ボタン・下の行の位置が変わらない。寄った後の範囲と、図が画面に大きく出ていること。戻すと元の範囲。
// ふつうの大きさの図形・限りの無い図形には何も出ない。開発サーバーは別に立てておく。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191').replace(/\/$/, '')
const shots = opt('--shots', '')
let bad = 0
const check = (name, ok, got) => {
  if (!ok) bad++
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `: ${JSON.stringify(got)}`}`)
}
const FAR = String.raw`(x-10^9)^2+y^2+z^2=4`
const CASES = [
  { row: String.raw`(x-0.31)^2+(y+0.42)^2+(z-0.53)^2=4\cdot10^{-12}`, text: 'とても小さい図形です（大きさ 約 4×10⁻⁶、(0.31, −0.42, 0.53) の近く）', center: [0.31, -0.42, 0.53], half: 2e-6 },
  { row: FAR, text: '図は表示範囲の外の (1000000000, 0, 0) の近くにあります（大きさ 約 4）', center: [1e9, 0, 0], half: 2 },
  { row: String.raw`\left|x-2\right|\le10^{-5},\left|y\right|\le10^{-5},\left|z\right|\le10^{-5}`, text: 'とても小さい図形です（大きさ 約 3.5×10⁻⁵、(2, 0, 0) の近く）', center: [2, 0, 0], half: Math.sqrt(3) * 1e-5 },
]
const rowText = (page) => page.evaluate(() => document.querySelector('aside li.item').innerText.replace(/\s+/g, ' '))
const places = (page) =>
  page.evaluate(() => [...document.querySelectorAll('aside li.item, aside li.item math-field, aside li.item .action.zoom, aside .add')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.top), Math.round(r.height)] }).slice(0, 8))
async function calm(page) {
  for (let same = 0, last = ''; same < 4; ) {
    const now = JSON.stringify([await places(page), (await rowText(page)).replace(/\d+ ms/, '')])
    same = now === last && !now.includes('計算中') ? same + 1 : 0
    last = now
    await page.waitForTimeout(400)
  }
}
async function open(browser, view, row) {
  const page = await (await browser.newContext(view)).newPage()
  page.on('pageerror', (e) => check('画面の誤り', false, e.message))
  await page.goto(base + '/', { timeout: 90000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, row)
  await page.waitForFunction(() => / ms/.test(document.querySelector('aside li.item')?.innerText ?? ''), null, { timeout: 60000 })
  await calm(page)
  return page
}
/** 表示範囲の欄の代わりに、描いた頂点の箱（基準点を足した座標）を見る */
const drawn = (page) =>
  page.evaluate(() => {
    const m = window.__near
    if (!m) return null
    const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity]
    for (let i = 0; i < m.positions.length; i++) { const v = m.positions[i]; if (Number.isFinite(v)) { lo[i % 3] = Math.min(lo[i % 3], v); hi[i % 3] = Math.max(hi[i % 3], v) } }
    const o = m.origin ? [...m.origin] : [0, 0, 0]
    return { center: lo.map((v, k) => (v + hi[k]) / 2 + o[k]), size: hi.map((v, k) => v - lo[k]), triangles: m.indices.length / 3 }
  })

async function main() {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=2000,50'] })
  try {
    for (const view of [{ viewport: { width: 1280, height: 900 } }, { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true }]) {
      const w = view.viewport.width
      for (const [k, c] of CASES.entries()) {
        const page = await open(browser, view, c.row)
        await page.evaluate(() => { const v = window.__viewer, own = v.setPlot.bind(v); v.setPlot = (id, m, s) => { window.__near = { positions: m.positions.slice(), origin: m.origin, indices: m.indices }; return own(id, m, s) } })
        const text = await rowText(page)
        check(`${w} ${k}: 文`, text.includes(c.text), text)
        const before = await places(page)
        const press = () => page.evaluate(() => document.querySelector('aside .action.zoom')?.click())
        if (shots) await page.screenshot({ path: `${shots}/near-${w}-${k}-0.png` })
        await press()
        await page.waitForTimeout(1500)
        await calm(page)
        const after = await places(page)
        check(`${w} ${k}: 寄っても位置が同じ`, JSON.stringify(before) === JSON.stringify(after), { before, after })
        const d = await drawn(page)
        const tol = 0.02 * c.half
        check(`${w} ${k}: 寄った後の図の場所と大きさ`, !!d && d.center.every((v, i) => Math.abs(v - c.center[i]) < tol) && d.triangles >= 12 && Math.max(...d.size) > 1.1 * c.half, d)
        if (shots) await page.screenshot({ path: `${shots}/near-${w}-${k}-1.png` })
        await press()
        await page.waitForTimeout(1500)
        await calm(page)
        check(`${w} ${k}: 戻しても位置が同じ`, JSON.stringify(before) === JSON.stringify(await places(page)), { before, back: await places(page) })
        const again = await rowText(page)
        check(`${w} ${k}: 戻すと元の文`, again.includes(c.text) && !again.includes('元の範囲に戻す'), again)
        await page.context().close()
      }
    }
    for (const row of ['x^2+y^2+z^2=1', String.raw`x^2+y^2=10^{-10}`, 'x=20', String.raw`x^2+y^2+z^2\le-1`]) {
      const page = await open(browser, { viewport: { width: 1280, height: 900 } }, row)
      check(`何も出ない: ${row}`, !(await page.locator('aside .action.zoom').count()), await rowText(page))
      await page.context().close()
    }
  } finally {
    await browser.close()
  }
  console.log(bad ? `NG ${bad} 件` : '全部 ok')
  if (bad) process.exitCode = 1
}
main()
