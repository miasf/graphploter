// サンプルの一覧の画面の確かめ（文書 38 の SG4）: 開閉で押した見出しが動かない・題がはみ出さない・検索と絞り込みで検索窓が動かない・押すと行が入る・
// 前の版で覚えた開閉の読み替えと、自分のサンプルが変わらないこと。
//
//   node scripts/check-samples.cjs [--base URL] [--size 1300x860] [--out 絵の置き場]
//
// 指の幅（700 未満）では、指の画面として開いてタップする。違う所があれば NG を出し、終了コード 1
const { chromium } = require('playwright-core')
const arg = (name, value) => { const i = process.argv.indexOf(name); return i < 0 ? value : process.argv[i + 1] }
const base = arg('--base', 'http://localhost:5191')
const [w, h] = arg('--size', '1300x860').split('x').map(Number)
const dir = arg('--out', '')
const phone = w < 700
let bad = 0
const ok = (name, pass, more = '') => { if (!pass) bad++; console.log(pass ? 'ok ' : 'NG ', name, more) }
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] })
  const ctx = await browser.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: 1, hasTouch: phone, isMobile: phone })
  const page = await ctx.newPage()
  const errors = []
  page.on('pageerror', (e) => errors.push(e.message))
  page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text().slice(0, 200)) })
  // 前の版で覚えた開閉と、自分のサンプル・共有のリンクの元（保存の中身）を先に置く
  const shelf = JSON.stringify({ version: 1, samples: [{ id: 'm1', label: '数列', created: 1, items: [{ latex: 'y=x^2', color: '#c74440' }] }] })
  await page.addInitScript((shelf) => {
    if (localStorage.getItem('graphploter:samples')) return
    localStorage.setItem('graphploter:samples', shelf)
    localStorage.setItem('graphploter:sampleOpen', JSON.stringify(['自分のサンプル', '解析', '極限']))
  }, shelf)
  await page.goto(base + '/', { waitUntil: 'domcontentloaded' })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(1500)
  const opened = () => page.evaluate(() => [...document.querySelectorAll('.samples details[open] > summary')].map((s) => s.firstChild.textContent))
  console.log('開いている', JSON.stringify(await opened()), await page.evaluate(() => localStorage.getItem('graphploter:sampleOpen')))
  ok('自分の棚は同じ', (await page.evaluate(() => localStorage.getItem('graphploter:samples'))) === shelf)

  const sum = (t) => page.locator('.samples summary', { has: page.locator(`xpath=self::*[starts-with(normalize-space(.), "${t}")]`) }).first()
  ok('自分のサンプルが出る', (await page.locator('.samples .star').innerText()) === '★ 数列')
  // 開く・閉じるで、押した見出しの位置が変わらない
  const press = async (loc, name) => {
    await loc.scrollIntoViewIfNeeded()
    await page.waitForTimeout(250)
    const before = await loc.boundingBox()
    await page.waitForTimeout(450) // 誤タップの守り（tapGuard.ts）が解けるまで
    await (phone ? loc.tap() : loc.click())
    await page.waitForTimeout(250)
    const after = await loc.boundingBox()
    ok(name, Math.abs(before.y - after.y) < 0.6 && Math.abs(before.x - after.x) < 0.6, `${before.y.toFixed(1)} → ${after.y.toFixed(1)}`)
  }
  for (const t of ['グラフと曲線・曲面', '線型代数', '応用（物理・信号・数値計算）', '幾何と位相']) await press(sum(t), `分野を開く ${t}`)
  for (const t of ['らせんと転がる円の曲線', '行列式', '数で解く・つなぐ・誤差を見る', '曲面の曲がり方と、まっすぐな線']) await press(sum(t), `欄を開く ${t}`)
  if (dir) await page.screenshot({ path: `${dir}/samples-${w}-open.png` })
  for (const t of ['行列式', '線型代数', 'グラフと曲線・曲面', '幾何と位相']) await press(sum(t), `閉じる ${t}`)

  // 全部開いて、題が切れない・はみ出さない
  const cut = await page.evaluate(() => {
    const all = [...document.querySelectorAll('.samples details')]
    const was = all.map((d) => d.open)
    all.forEach((d) => (d.open = true))
    const panel = document.querySelector('.samples').getBoundingClientRect()
    const rows = [...document.querySelectorAll('.samples summary, .samples .chip')].map((s) => {
      const r = document.createRange(); r.selectNodeContents(s)
      const b = r.getBoundingClientRect()
      return { t: s.textContent.trim().slice(0, 40), lines: s.tagName === 'SUMMARY' ? Math.round(s.getBoundingClientRect().height) : 0, over: s.scrollWidth > s.clientWidth + 1 || b.right > panel.right + 1 }
    })
    const res = { over: rows.filter((x) => x.over), heights: [...new Set(rows.map((x) => x.lines))], tall: rows.filter((x) => x.lines > 50).map((x) => x.t) }
    all.forEach((d, i) => (d.open = was[i]))
    return res
  })
  ok('題がはみ出さない', cut.over.length === 0, JSON.stringify(cut))

  // 検索と絞り込み: 欄の上の検索窓と選択の位置が動かない
  const search = page.locator('.samples input[type="search"]')
  const select = page.locator('.samples select')
  const count = () => page.locator('.samples > summary span').innerText()
  console.log('全部', await count())
  await search.scrollIntoViewIfNeeded()
  await page.waitForTimeout(600)
  const at = async () => [await search.boundingBox(), await select.boundingBox()].map((b) => `${b.x.toFixed(1)},${b.y.toFixed(1)},${b.width.toFixed(1)}`).join(' ')
  const start = await at()
  for (const q of ['4次元', '4 次元', '3D', '動く', '音', '楕円', '無いもの', '']) {
    await search.fill(q)
    await page.waitForTimeout(250)
    ok(`検索「${q}」 ${await count()}`, (await at()) === start, (await at()) === start ? '' : `${start} → ${await at()}`)
  }
  for (const v of ['目印:4次元', '目印:3D', '目印:動く', '目印:音', '分野:線型代数', '欄:行列式', '']) {
    await select.selectOption(v)
    await page.waitForTimeout(250)
    ok(`絞り込み「${v}」 ${await count()}`, (await at()) === start, (await at()) === start ? '' : `${start} → ${await at()}`)
    if (v === '目印:音') if (dir) await page.screenshot({ path: `${dir}/samples-${w}-sound.png` })
  }
  // サンプルを押して、行が入る
  await search.fill('ジャイロイド')
  await page.waitForTimeout(600)
  const rows0 = await page.locator('li[data-item-id]').count()
  await page.locator('.samples button.chip').first()[phone ? 'tap' : 'click']()
  await page.waitForTimeout(3000)
  const values = await page.evaluate(() => [...document.querySelectorAll('aside math-field')].map((m) => m.value).filter(Boolean))
  ok('サンプルを押すと行が入る', values.length > 0, `${rows0} → ${await page.locator('li[data-item-id]').count()} ${values[0]}`)
  if (dir) await page.screenshot({ path: `${dir}/samples-${w}-added.png` })
  // 開き直しても、読み替えた記憶のまま
  const saved = await page.evaluate(() => localStorage.getItem('graphploter:sampleOpen'))
  await page.reload({ waitUntil: 'domcontentloaded' })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  ok('開き直しても同じ記憶', (await page.evaluate(() => localStorage.getItem('graphploter:sampleOpen'))) === saved, saved)
  console.log('console の誤り', JSON.stringify(errors.filter((e) => !/net::|Failed to load/.test(e))), 'NG', bad)
  await browser.close()
  process.exit(bad ? 1 : 0)
})()
