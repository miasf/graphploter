// 全部のサンプルを画面で 1 つずつ開き、式の行の文（種類・真偽・値・誤り）と console の誤りを JSON の行で書き出す。
// 説明の文（samples/notes/）と、画面に出る本当の答えを突き合わせる道具（計算エンジンだけで見るなら sample-rows.mjs）。
//
//   node scripts/sample-screen.cjs 名前の一覧.json 出力.jsonl [--base http://localhost:5191] [--pages 3] [--from 0] [--most 12000]
//
// 一覧は題の並び（["題", …]）。--most は 1 つの例を待つ上限の ms。画面の無い所では xvfb-run -a を前に付ける
const fs = require('fs')
const { chromium } = require('playwright-core')
const [list, file, ...args] = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const most = Number(opt('--most', '12000'))
const labels = JSON.parse(fs.readFileSync(list, 'utf8'))
let next = Number(opt('--from', '0'))

const read = (page) =>
  page.evaluate(() =>
    [...document.querySelectorAll('aside li')]
      .filter((li) => li.querySelector('math-field') && !li.querySelector('li'))
      .map((li) => {
        const copy = li.cloneNode(true)
        // 高さを取る見えない写しは除く（kindReserve.ts）
        copy.querySelectorAll('.kind-ghost, .ghost').forEach((g) => g.remove())
        return [li.querySelector('math-field').value, (copy.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 1500)]
      })
      .filter((r) => r[0] !== ''),
  )

async function work(browser) {
  while (next < labels.length) {
    const at = next++
    const label = labels[at]
    const page = await (await browser.newContext({ viewport: { width: 1000, height: 700 }, deviceScaleFactor: 1 })).newPage()
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    page.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 300)))
    const start = Date.now()
    let rows = []
    try {
      await page.goto(base + '/')
      await page.waitForFunction(() => !!document.querySelector('.samples button.chip'), null, { timeout: 60000 })
      const found = await page.evaluate((label) => {
        const b = [...document.querySelectorAll('.samples button.chip')].find((b) => b.textContent.trim() === label) ?? [...document.querySelectorAll('.samples button.chip')].find((b) => b.textContent.includes(label))
        b?.click()
        return !!b
      }, label)
      if (!found) throw new Error('一覧に無い')
      // 3 回続けて同じ文になるまで
      let last = ''
      let same = 0
      const from = Date.now()
      while (Date.now() - from < most && same < 3) {
        await page.waitForTimeout(400)
        await page.evaluate(() => document.querySelectorAll('button.fold[aria-expanded="false"]').forEach((b) => b.click()))
        rows = await read(page)
        const now = JSON.stringify(rows).replace(/[\d.]+ m?s/g, '')
        same = now === last && !now.includes('計算中') && rows.length > 0 ? same + 1 : 0
        last = now
      }
    } catch (e) {
      errors.push(String(e.message ?? e).slice(0, 300))
    }
    fs.appendFileSync(file, JSON.stringify({ at, label, ms: Date.now() - start, rows, errors }) + '\n')
    await page.context().close()
  }
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] })
  await Promise.all(Array.from({ length: Number(opt('--pages', '3')) }, () => work(browser)))
  await browser.close()
  console.log(`${labels.length} 個を見た`)
})()
