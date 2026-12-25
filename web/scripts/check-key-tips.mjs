// 長押しの候補の欄が、キーの名前の吹き出しに隠れないことを、全部のタブの全部のキーで確かめる。
//   node scripts/check-key-tips.mjs [URL] [--shot 絵.png --key 絵にするキーの説明の一部] [--sizes 360x740,390x844]
// 長押しは CDP の本物のタッチ。画面を何枚も並べて流す（キーごとに 0.6 秒押すので、1 枚だと長い）
import { chromium } from 'playwright-core'

const args = process.argv.slice(2)
const option = (name) => { const i = args.indexOf(name); return i < 0 ? undefined : args.splice(i, 2)[1] }
const shot = option('--shot')
const only = option('--key')
const sizes = (option('--sizes') ?? '360x740,390x844,844x390').split(',').map(s => s.split('x').map(Number))
const url = args[0] ?? 'http://localhost:5173/'

const browser = await chromium.launch({
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
  args: ['--enable-unsafe-swiftshader'],
})
const LANES = shot ? 1 : 3
const bad = []
let pressed = 0
let tips = 0

async function lane([width, height], k, seenKeys) {
  const page = await browser.newPage({ viewport: { width, height }, isMobile: true, hasTouch: true, deviceScaleFactor: shot ? 2 : 1 })
  await page.goto(url)
  const field = page.locator('math-field:visible').first()
  await field.waitFor()
  const open = () => field.evaluate(f => { f.focus(); window.mathVirtualKeyboard.show() })
  await open()
  await page.locator('.MLK__layer.is-visible').waitFor()
  const cdp = await page.context().newCDPSession(page)
  const layers = await page.evaluate(() => [...document.querySelectorAll('.MLK__layer')].map(l => l.id))
  let n = 0
  for (const id of layers) {
    const list = await page.evaluate(id => [...document.getElementById(id).querySelectorAll('.MLK__row > .has-variants')].map(k => k.dataset.tooltip ?? k.textContent), id)
    for (let i = 0; i < list.length; i++) {
      if (only && !list[i].includes(only)) continue
      if (n++ % LANES !== k) continue
      if (page.isClosed()) throw new Error('ページが閉じた')
      await page.evaluate(id => { window.mathVirtualKeyboard.show(); window.mathVirtualKeyboard.currentLayer = id }, id)
      const at = await page.evaluate(async ([id, i]) => {
        await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))
        const r = document.getElementById(id).querySelectorAll('.MLK__row > .has-variants')[i].getBoundingClientRect()
        return { x: r.left + r.width / 2, y: r.top + r.height / 2, w: r.width }
      }, [id, i])
      // どの頁にも同じ位置にある同じキー（数字の段）は、1 回だけ押す
      const same = `${list[i]} ${Math.round(at.x)} ${Math.round(at.y)}`
      if (seenKeys.has(same)) continue
      seenKeys.add(same)
      if (!at.w) { bad.push(`${width}×${height} ${id}: キーが見えない「${list[i].slice(0, 30)}」`); continue }
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: at.x, y: at.y }] })
      await page.waitForTimeout(620)
      const seen = await page.evaluate(() => {
        const box = e => { const r = e.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom } }
        const panel = document.querySelector('.MLK__variant-panel.is-visible')
        const tip = document.querySelector('.key-tip:not([hidden])')
        if (!panel) return { panel: false }
        const t = tip && box(tip)
        const items = [...panel.querySelectorAll('.item')]
        return {
          panel: true, tip: !!tip,
          covered: t ? items.filter(e => { const b = box(e); return Math.min(b.r, t.r) - Math.max(b.l, t.l) > 1 && Math.min(b.b, t.b) - Math.max(b.t, t.t) > 1 }).length : 0,
          items: items.length,
          outside: t ? t.l < 0 || t.t < 0 || t.r > innerWidth || t.b > innerHeight : false,
        }
      })
      pressed++
      if (!seen.panel) bad.push(`${width}×${height} ${id}: 候補が出ない「${list[i].slice(0, 30)}」`)
      if (seen.tip) tips++
      if (seen.covered || seen.outside) bad.push(`${width}×${height} ${id}: ${seen.items} 個のうち ${seen.covered} 個が隠れる${seen.outside ? '・吹き出しが画面の外' : ''}「${list[i].slice(0, 30)}」`)
      if (shot) await page.screenshot({ path: shot.replace('.png', `-${width}-${n}.png`) })
      // 何も入れずに終える: 候補の外（画面の左上）で離す
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x: 2, y: 2 }] })
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
      await page.waitForTimeout(60)
    }
  }
  await page.close()
}

try {
  for (const size of sizes) {
    const seenKeys = new Set()
    await Promise.all(Array.from({ length: LANES }, (_, k) => lane(size, k, seenKeys)))
  }
} finally {
  await browser.close()
}
console.log(bad.slice(0, 40).join('\n'))
console.log(`${sizes.map(s => s.join('×')).join('・')}: 長押し ${pressed} 回・吹き出し ${tips} 回・問題 ${bad.length} 件`)
process.exitCode = bad.length || !pressed ? 1 : 0
