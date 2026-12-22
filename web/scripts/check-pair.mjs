// 開発サーバーを起動し、node scripts/check-pair.mjs [URL] で、数 2 つの組の行の「点｜区間」（文書 26 の D5・SN5）を確かめる。
//
// PC（1300 px）とスマホ（390 px）の幅で、(0,1)・A=(3,1)・(1/2,3)・(a,2a) の行を打ち、
// 1. 「区間」を全部押した前後で、式の欄・選択・⚙ などの位置と大きさが 1 つも変わらない
// 2. 読み込み直しても「区間」のまま（行に保存する）。「点」に戻しても、位置が変わらない
// 3. 種類の文が、開区間・空集合になる。console の誤り 0
import assert from 'node:assert/strict'
import { chromium } from 'playwright-core'

const url = process.argv[2] ?? 'http://localhost:5173/'
const browser = await chromium.launch({
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
  args: ['--enable-unsafe-swiftshader', '--no-sandbox'],
})

async function run(width) {
  const page = await browser.newPage({ viewport: { width, height: 860 } })
  const errors = []
  page.on('pageerror', (e) => errors.push(String(e)))
  page.on('console', (m) => m.type() === 'error' && errors.push(m.text()))
  await page.goto(url)
  await page.waitForSelector('math-field')
  for (const latex of ['(0,1)', 'A=(3,1)', String.raw`(\frac12,3)`, '(a,2a)', 'a=1', 'y=x']) {
    await page.locator('math-field').last().evaluate((el, v) => {
      el.focus()
      el.value = v
      el.dispatchEvent(new Event('input', { bubbles: true }))
    }, latex)
    await page.waitForTimeout(400)
    await page.keyboard.press('Enter')
    await page.waitForTimeout(400)
  }
  // 厳密値の行（300 ms 後に別の Worker が計算する）まで出るのを待つ
  await page.waitForTimeout(2500)
  /** 一覧の頭から測った、部品の位置と大きさ */
  const boxes = () =>
    page.evaluate(() => {
      const top = document.querySelector('math-field').getBoundingClientRect().y
      return [...document.querySelectorAll('math-field, [role=radio], button[aria-label*="設定"]')].map((e) => {
        const b = e.getBoundingClientRect()
        return [b.x, b.y - top, b.width, b.height].map((v) => Math.round(v * 10) / 10).join(',')
      })
    })
  const choices = page.locator('[aria-label="かっこの読み方"]')
  const pick = async (name) => {
    for (let k = 0; k < 4; k++) {
      await choices.nth(k).getByRole('radio', { name, exact: true }).click()
      await page.waitForTimeout(600)
    }
  }
  const kinds = async () => (await page.locator('.status').allInnerTexts()).join(' ')

  assert.equal(await choices.count(), 4)
  const before = await boxes()
  await pick('区間')
  assert.deepEqual(await boxes(), before, `${width} px: 「区間」を押すと部品が動く`)
  const text = await kinds()
  for (const want of ['数直線の集合 (0, 1)', '空集合（左の端 3 ≥ 右の端 1）', '数直線の集合 (1, 2)']) assert.ok(text.includes(want), `${want}: ${text}`)

  await page.waitForTimeout(1500)
  await page.reload()
  await page.waitForSelector('[aria-label="かっこの読み方"]')
  await page.waitForTimeout(4000)
  assert.equal(await page.locator('[role=radio][aria-checked=true]', { hasText: '区間' }).count(), 4, '読み込み直すと「区間」が消える')
  const opened = await boxes()
  await pick('点')
  assert.deepEqual(await boxes(), opened, `${width} px: 「点」に戻すと部品が動く`)
  assert.deepEqual(errors, [])
  await page.close()
  console.log(`ok ${width} px（部品 ${before.length} 個）`)
}

try {
  await Promise.all([run(1300), run(390)])
} finally {
  await browser.close()
}
