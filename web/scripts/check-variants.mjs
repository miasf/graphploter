// 数式キーボードの長押しの候補（別の候補の窓）を全部開いて、ラベルが箱からはみ出していないか・窓が画面に収まるか・字が小さすぎないかを見る。
//
//   node scripts/check-variants.mjs http://localhost:ポート [--shots フォルダ]
//
// 幅 320・390・1280 と、背の低い 844×390（横向きのスマホ）。--shots を付けると、候補の窓の絵も撮る（ファイルの名前は、幅・層・キー）
import { mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { chromium } from 'playwright-core'

const args = process.argv.slice(2)
const shots = args.includes('--shots') ? args[args.indexOf('--shots') + 1] : null
const url = args.find((a) => /^http/.test(a)) ?? 'http://localhost:5173/'
if (shots) mkdirSync(shots, { recursive: true })
const browser = await chromium.launch({
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
  args: ['--enable-unsafe-swiftshader'],
})
let bad = 0
const one = async ([width, height]) => {
  const page = await browser.newPage({ viewport: { width, height } })
  await page.goto(url)
  const field = page.locator('math-field:visible').first()
  await field.click()
  await page.evaluate(() => {
    window.mathVirtualKeyboard.show()
    return document.fonts.ready
  })
  await page.waitForTimeout(800)
  const out = []
  let keys = 0
  // どのタブ・ページの層も、初めから画面の中にある（見えるのは 1 つ）
  const ids = await page.evaluate(() => [...document.querySelectorAll('#math-keyboard .MLK__layer')].map((l) => l.id))
  for (const id of ids) {
    await page.evaluate((id) => document.querySelectorAll('#math-keyboard .MLK__layer').forEach((l) => l.classList.toggle('is-visible', l.id === id)), id)
    await page.waitForTimeout(60)
    const all = page.locator('#math-keyboard .MLK__layer.is-visible .has-variants')
    for (let k = 0; k < (await all.count()); k++) {
      const box = await all.nth(k).boundingBox()
      if (!box || box.width === 0) continue
      const at = { x: box.x + box.width / 2, y: box.y + box.height / 2 }
      await page.mouse.move(at.x, at.y)
      await page.mouse.down()
      const shown = await page.waitForSelector('.MLK__variant-panel.is-visible', { timeout: 2500 }).catch(() => null)
      if (!shown) {
        out.push(`${id} ${k}: 候補が出ない`)
        await page.mouse.up()
        continue
      }
      keys++
      const found = await page.evaluate(() => {
        const panel = document.querySelector('.MLK__variant-panel.is-visible')
        const p = panel.getBoundingClientRect()
        const w = []
        if (p.left < 0 || p.right > innerWidth + 0.5 || p.top < 0 || p.bottom > innerHeight) w.push(`窓が画面の外（${[p.left, p.top, p.right, p.bottom].map(Math.round)}）`)
        const range = document.createRange()
        panel.querySelectorAll('.item').forEach((it, i) => {
          const b = it.getBoundingClientRect()
          let [l, r, t, bt] = [Infinity, -Infinity, Infinity, -Infinity]
          range.selectNodeContents(it)
          const latex = it.querySelector('.ML__latex')
          const rects = latex ? [latex.getBoundingClientRect()] : [range.getBoundingClientRect()]
          for (const c of rects) [l, r, t, bt] = [Math.min(l, c.left), Math.max(r, c.right), Math.min(t, c.top), Math.max(bt, c.bottom)]
          const name = (it.textContent ?? '').replace(/\s+/g, ' ').slice(0, 24)
          const size = parseFloat(getComputedStyle(it).fontSize)
          if (l < b.left - 0.5 || r > b.right + 0.5) w.push(`${i + 1} 番目「${name}」が横に ${Math.round(r - l)} / ${Math.round(b.width)}`)
          if (t < b.top - 3 || bt > b.bottom + 3) w.push(`${i + 1} 番目「${name}」が縦に ${Math.round(bt - t)} / ${Math.round(b.height)}`)
          if (size < 12) w.push(`${i + 1} 番目「${name}」の字が ${size}px`)
          if (b.left < p.left - 0.5 || b.right > p.right + 0.5 || b.top < p.top - 0.5 || b.bottom > p.bottom + 0.5) w.push(`${i + 1} 番目「${name}」が窓の外`)
        })
        return w
      })
      const label = (await all.nth(k).textContent())?.trim().slice(0, 12)
      if (found.length) out.push(`${id} ${label}: ${found.join('、')}`)
      if (shots) await page.screenshot({ path: join(shots, `${width}-${id}-${String(k).padStart(2, '0')}.png`) })
      // 窓の外で離す（何も入れない）
      await page.mouse.move(2, 2)
      await page.mouse.up()
      await page.keyboard.press('Escape').catch(() => {})
      await page.waitForSelector('.MLK__variant-panel.is-visible', { state: 'detached', timeout: 1500 }).catch(async () => {
        await page.mouse.click(2, 2)
      })
    }
  }
  await page.close()
  bad += out.length
  console.log(`幅 ${width}×${height}: 候補のあるキー ${keys} 個・気になるもの ${out.length} 個\n${out.map((o) => '  ' + o).join('\n')}`)
}
await Promise.all([[320, 650], [390, 844], [1280, 860], [844, 390]].map(one))
await browser.close()
console.log(bad ? `NG ${bad} 個` : 'OK')
process.exitCode = bad ? 1 : 0
