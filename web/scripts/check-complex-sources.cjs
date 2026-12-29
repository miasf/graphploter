// 複素数を媒介変数にした図形 σ∈ℂ ; Q(σ) = (σ, σ²)（src/lib/complexSpans.ts・core/src/declare/source.rs）を、Chrome で確かめる。
//
//   node scripts/check-complex-sources.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 行を順に打ったときの説明（軸の割り当て・範囲の行）、「次元を 4 にする」、範囲の行を足す・消す、サンプル 3 つ。
// 開発サーバーは別に立てておく。画面の無い所では xvfb-run -a を前に付ける。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
let bad = 0
const has = (name, text, ...words) => {
  const no = words.filter((w) => !String(text).includes(w))
  if (no.length > 0) bad++
  console.log(`${no.length === 0 ? 'ok' : 'NG'}  ${name}${no.length === 0 ? '' : `: ${JSON.stringify(no)} が無い ← ${text}`}`)
}

async function open(browser) {
  const page = await (await browser.newContext({ viewport: { width: 1280, height: 820 }, deviceScaleFactor: 2 })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/')
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}
async function type(page, ...rows) {
  for (const latex of rows) {
    await page.evaluate((l) => {
      const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
      mf.value = l
      mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
    }, latex)
    await page.waitForTimeout(120)
    await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加')).click())
    await page.waitForTimeout(120)
  }
  await page.waitForTimeout(1500)
}
const texts = (page) => page.evaluate(() => [...document.querySelectorAll('aside li')].map((li) => li.innerText.replace(/\s+/g, ' ').trim()))
const click = (page, text) => page.evaluate((t) => {
  const b = [...document.querySelectorAll('button')].find((b) => b.textContent.includes(t))
  b?.click()
  return !!b
}, text)
const shot = (page, name) => (shots ? page.screenshot({ path: `${shots}/${name}.png` }) : null)

async function main() {
  const browser = await chromium.launch({ channel: 'chrome', headless: false }).catch(() => chromium.launch({ executablePath: '/opt/pw-browsers/chromium', headless: false }))
  const R = String.raw
  let page = await open(browser)
  await type(page, R`\sigma\in\mathbb C`, R`Q\left(\sigma\right)=\left(\sigma,\sigma^2\right)`)
  let rows = (await texts(page)).join(' / ')
  has('次元が足りない', rows, '4 つの実の座標')
  has('ボタン', String(await click(page, '次元を 4 にする')), 'true')
  await page.waitForTimeout(2500)
  rows = (await texts(page)).join(' / ')
  has('軸の割り当て', rows, 'x = Re σ, y = Im σ, z = Re(σ²), w = Im(σ²)', '曲面')
  await shot(page, 'square')
  await type(page, R`\left|\sigma\right|\le2`)
  await page.waitForTimeout(1500)
  rows = (await texts(page)).join(' / ')
  has('範囲の行', rows, 'σ の範囲（Q の図に掛けています）', '範囲 |σ| ≤ 2 の中だけ')
  await shot(page, 'disc')
  console.log('console の誤り', JSON.stringify(page.errors))
  await page.close()

  page = await open(browser)
  await type(page, 'τ\\in\\mathbb C', 'a=0', R`F(τ)=(τ-\frac{τ^3}{3},i(τ+\frac{τ^3}{3}),τ^2)`, R`G(τ)=\operatorname{Re}(e^{ia}F(τ))`, R`|τ|\le1.5`)
  await page.waitForTimeout(1500)
  rows = (await texts(page)).join(' / ')
  has('F は誤りにしない・G は 3 次元', rows, '定義。', '実 3 次元の中', 'τ の範囲（')
  await shot(page, 'real-part')
  await page.close()

  for (const name of ['平方根のリーマン面', 'エンネパー曲面の等長変形', '1/σ の4次元のグラフと極']) {
    page = await open(browser)
    await page.evaluate(() => [...document.querySelectorAll('button')].find((b) => /サンプル/.test(b.textContent))?.click())
    await page.waitForTimeout(600)
    const found = await page.evaluate((t) => {
      const b = [...document.querySelectorAll('button')].find((b) => (b.textContent + (b.title ?? '')).includes(t))
      b?.click()
      return !!b
    }, name)
    await page.waitForTimeout(5000)
    has(`サンプル ${name}`, String(found), 'true')
    rows = (await texts(page)).join(' / ')
    has('　説明', rows, '実 2 つの媒介変数')
    has('　誤りが無い', JSON.stringify(page.errors), '[]')
    await shot(page, `sample-${name.slice(0, 6).replace('/', '')}`)
    await page.close()
  }
  await browser.close()
  console.log(bad === 0 ? '全部通りました' : `${bad} 個の失敗`)
  process.exit(bad === 0 ? 0 : 1)
}
main()
