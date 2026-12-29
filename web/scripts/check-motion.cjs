// 複素の時間・経路の変形・随伴族の曲面・複素ベクトルの回転の図（src/lib/views/motionRow.ts）を、Chrome で実際に操作して確かめる（幅 1280 と 390）。
//
//   node scripts/check-motion.cjs [--base http://localhost:5191] [--shots 絵を置く所] [--only 1280|390]
//
// ボタンを押す前後で、行とボタンの位置（押した行より下は、欄が増える分だけ）が変わらないこと・スライダーと ▶ の間に行の位置が動かないこと・
// 行き先の点をつかめること・元に戻す・開き直しと共有リンクで残ることを見る。
// 開発サーバーは別に立てておく。画面の無い所では xvfb-run -a を前に付ける。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const only = opt('--only', '')
let failures = 0
const check = (name, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) failures++
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    期待: ${JSON.stringify(want)}\n    結果: ${JSON.stringify(got)}`}`)
}

async function open(browser, mobile, url = '/') {
  const page = await (await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true } : { viewport: { width: 1280, height: 860 } })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + url, { timeout: 60000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}

/** 計算が終わって、行の文が 0.6 秒変わらなくなるまで */
async function calm(page) {
  let last = ''
  for (let same = 0, k = 0; same < 3 && k < 200; k++) {
    const now = await page.evaluate(() => [...document.querySelectorAll('aside li.item')].map((e) => e.textContent.replace(/[\d.]+ ms/g, '')).join('|'))
    same = now === last && !now.includes('計算中') ? same + 1 : 0
    last = now
    await page.waitForTimeout(200)
  }
}

async function sample(page, text) {
  await page.evaluate(() => document.querySelector('.samples')?.scrollIntoView())
  await page.locator('.samples input[type="search"]').fill(text)
  await page.waitForTimeout(600)
  await page.locator('.samples button.chip', { hasText: text }).first().evaluate((el) => el.click())
  await page.locator('.samples input[type="search"]').fill('')
  await page.waitForTimeout(1500)
  // サンプルの ▶ は止める
  await page.evaluate(() => [...document.querySelectorAll('aside button')].filter((b) => b.textContent.trim() === '❚❚').forEach((b) => b.click()))
  await calm(page)
}

/** 行の上端（一覧の中の位置。スクロールに依らない） */
const tops = (page) =>
  page.evaluate(() => {
    const rows = [...document.querySelectorAll('aside li.item')]
    const y0 = rows[0].getBoundingClientRect().top
    return rows.map((r) => Math.round(r.getBoundingClientRect().top - y0))
  })
const rowText = (page, latex) =>
  page.evaluate((latex) => {
    const li = [...document.querySelectorAll('aside li.item')].find((e) => e.querySelector('math-field')?.value.replace(/\\left|\\right|\s/g, '').includes(latex))
    return li?.textContent.replace(/\s+/g, ' ').trim() ?? ''
  }, latex)
async function slide(page, name, v) {
  await page.evaluate(
    ([name, v]) => {
      const li = [...document.querySelectorAll('aside li.item')].find((e) => e.querySelector('math-field')?.value.startsWith(`${name}=`))
      const r = li.querySelector('input[type=range]')
      if (!r) throw Error(`スライダー ${name} が無い: ${li.textContent.slice(0, 300)}`)
      r.value = String(v)
      r.dispatchEvent(new Event('input', { bubbles: true }))
      r.dispatchEvent(new Event('change', { bubbles: true }))
    },
    [name, v],
  )
}
const shot = (page, name) => (shots ? page.screenshot({ path: `${shots}/${name}.png` }) : null)
/** ボタンの、行の中の位置と幅 */
const button = (page, text) =>
  page.evaluate((text) => {
    const b = [...document.querySelectorAll('aside li.item button')].find((b) => text.includes(b.textContent.trim()))
    if (!b) return null
    const [r, l] = [b.getBoundingClientRect(), b.closest('li').getBoundingClientRect()]
    return [Math.round(r.top - l.top), Math.round(r.left - l.left), Math.round(r.width)]
  }, text)
const press = async (page, text) => {
  await page.locator('aside li.item button', { hasText: text }).first().click()
  await calm(page)
}
/** 保存した行の、この図の設定 */
const saved = (page) =>
  page.evaluate(() => {
    window.dispatchEvent(new Event('pagehide'))
    const id = localStorage.getItem('graphploter:current')
    const raw = Object.entries(localStorage).find(([key, v]) => id && key.includes(id) && v.includes('"items"'))?.[1]
    return JSON.parse(raw).items.filter((i) => i.view).map((i) => i.view)
  })

const CASES = [
  { find: '複素時間の微分方程式', row: 'dw', name: '複素の時間でたどる', slider: 'q', values: [0.3, 1.3, 2], says: '終わりの値は同じ' },
  { find: '経路の変形とコーシー', row: 'gamma_s}', name: '経路を動かして見る', slider: 's', values: [0, 0.5, 0.8, 1], says: 'を越える' },
  { find: '複素ベクトルの位相回転', row: 'mathbf{v})', name: '元のベクトルを残す', slider: '\\theta', values: [0, 1.5, 4], says: '楕円' },
  { find: '懸垂面から螺旋面への等長変形', row: 'S(u,v)', name: '長さを並べる', slider: '\\theta', values: [0, 0.6, 1.57], says: '平均曲率はどの' },
]

/** 開いた後、図の文が出て落ち着くまで（20 秒まで） */
async function said(page, c) {
  for (let k = 0; k < 100 && !(await rowText(page, c.row)).includes(c.says); k++) await page.waitForTimeout(200)
  await calm(page)
}

async function run(browser, mobile) {
  const at = mobile ? '幅 390' : '幅 1280'
  const size = mobile ? 390 : 1280
  for (const c of CASES) {
    const page = await open(browser, mobile)
    await sample(page, c.find)
    const text = await rowText(page, c.row)
    check(`${at} ${c.name}: 文`, text.includes(c.says), true)
    if (!text.includes(c.says)) console.log(text.slice(0, 600))
    await shot(page, `${c.slider.replace('\\', '')}-${c.name}-${size}`)
    // スライダーを動かしても、行の位置は変わらない
    const before = await tops(page)
    for (const v of c.values) {
      await slide(page, c.slider, v)
      await calm(page)
      check(`${at} ${c.name}: ${c.slider} = ${v} で行の位置`, await tops(page), before)
      if (v === 0.5 || v === 0.6) await shot(page, `${c.name}-${v}-${size}`)
    }
    // 切って、入れ直す: ボタンは同じ所・同じ幅。その上の行は動かない
    const place = await button(page, [c.name, '元の図に戻す'])
    const upper = (await tops(page)).slice(0, 2)
    await press(page, '元の図に戻す')
    check(`${at} ${c.name}: 切ったときのボタンの位置`, await button(page, [c.name, '元の図に戻す']), place)
    check(`${at} ${c.name}: 切ったときの上の行`, (await tops(page)).slice(0, 2), upper)
    await shot(page, `${c.name}-off-${size}`)
    // 元に戻す
    await page.evaluate(() => document.activeElement?.blur())
    await page.keyboard.press('Control+z')
    await calm(page)
    check(`${at} ${c.name}: 元に戻す`, (await rowText(page, c.row)).includes(c.says), true)
    check(`${at} ${c.name}: 横のはみ出し`, await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), true)
    // 開き直し・共有リンク
    const kept = await saved(page)
    check(`${at} ${c.name}: 保存`, kept.some((v) => v.motion === true), true)
    const url = await page.evaluate(async () => {
      const { shareUrl } = await import('/src/lib/persist.ts')
      const id = localStorage.getItem('graphploter:current')
      return shareUrl(JSON.parse(Object.entries(localStorage).find(([key, v]) => id && key.includes(id) && v.includes('"items"'))[1]))
    })
    await page.reload()
    await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
    await said(page, c)
    check(`${at} ${c.name}: 開き直した後`, [await saved(page), (await rowText(page, c.row)).includes(c.says)], [kept, true])
    check(`${at} ${c.name}: 誤り`, page.errors, [])
    await page.context().close()
    const other = await open(browser, mobile, url.slice(new URL(url).origin.length))
    await said(other, c)
    check(`${at} ${c.name}: 共有リンク`, [await saved(other), (await rowText(other, c.row)).includes(c.says)], [kept, true])
    await other.context().close()
  }
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  for (const mobile of [false, true]) if (!only || only === (mobile ? '390' : '1280')) await run(browser, mobile)
  await browser.close()
  console.log(failures ? `NG ${failures} 件` : 'すべて成功')
  process.exit(failures ? 1 : 0)
})()
