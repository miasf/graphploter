// 4 次元以上の空間から見た図の点を押したときの、重なっている元の点（src/lib/ndFiber.ts・OriginList.svelte）を、Chrome で操作して確かめる。
//
//   node scripts/check-nd-fiber.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 球面の断面 w = 0.6 を押すと w = 0.6・−0.6。押すとその断面へ移り、札は動かない。元の断面へ戻れる。世界を回すと札は消える。
// 重なる曲線・5 次元の球面の円・媒介変数の曲面の札・幅 390。開発サーバーは別に立てておく（画面の無い機械では xvfb-run -a を付ける）
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const failures = []
const check = (name, ok, got) => {
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    結果: ${JSON.stringify(got)}`}`)
}
async function open(browser, latex, dims, mobile) {
  const context = await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true } : { viewport: { width: 1280, height: 860 } })
  await context.addInitScript(() => localStorage.setItem('graphploter.pick3d', '1'))
  const page = await context.newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/', { timeout: 120000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(500)
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  const up = page.locator('aside button', { hasText: `次元を ${dims} にする` })
  await up.first().waitFor({ timeout: 20000 })
  await up.first().evaluate((b) => b.click())
  await page.locator('.nd-menu .arrow').evaluate((b) => b.click())
  await page.locator('.nd-menu .item', { hasText: `${dims}D` }).first().evaluate((b) => b.click())
  await page.locator('.nd-menu .arrow').evaluate((b) => b.getAttribute('aria-expanded') === 'true' && b.click())
  await page.waitForTimeout(3000)
  return page
}
const look = async (page, name) => {
  await page.locator('.nd-look [role=radio]', { hasText: name }).evaluate((b) => b.click())
  await page.waitForTimeout(1500)
}
/** 図の座標 p の所を押す */
async function pick(page, p) {
  const at = await page.evaluate((p) => {
    const v = window.__viewer
    const q = v.toScreen(v.toWorld(v.camera.position.clone().set(...p)))
    const r = v.renderer.domElement.getBoundingClientRect()
    return [r.left + q.x, r.top + q.y]
  }, p)
  await page.mouse.click(...at)
  await page.waitForTimeout(1200)
}
/** 印を付けた画面の点の近くで、カメラに向いた球面の点（半径 r） */
const facing = (page, r) => page.evaluate((r) => { const c = window.__viewer.camera.position; const s = r / Math.hypot(c.x, c.y, c.z); return [c.x * s, c.y * s, c.z * s] }, r)
const card = (page) => page.evaluate(() => {
  const e = document.querySelector('.pick-label .origins')
  if (!e || e.closest('.pick-label').hidden) return null
  const b = e.closest('.pick-label').getBoundingClientRect()
  return { head: e.querySelector('p').textContent, labels: [...e.querySelectorAll('li')].map((l) => (l.querySelector('button') ?? l.querySelector('b')).textContent), pressed: [...e.querySelectorAll('li button')].map((l) => l.getAttribute('aria-pressed') === 'true'), note: e.querySelector('small')?.textContent, box: [b.left, b.top, b.right, b.bottom].map(Math.round), text: e.closest('.pick-label').innerText }
})
const go = async (page, k) => { await page.locator('.origins li button').nth(k).click(); await page.waitForTimeout(1500) }
const shot = (page, name) => shots && page.screenshot({ path: `${shots}/${name}.png` })
const run = async (name, f) => { try { await f() } catch (e) { check(name, false, e.message.slice(0, 400)) } }

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false })
  await run('球面', async () => {
    const page = await open(browser, 'x^2+y^2+z^2+w^2=1', 4)
    await look(page, '座標を保つ')
    // w = 0 の断面の球面は、影の縁: 1 点
    await pick(page, await facing(page, 1))
    let c = await card(page)
    check('縁では 1 点で、触れるだけ', c?.head === '元の点は 1 つ' && c.text.includes('触れるだけ'), c)
    await shot(page, 'rim')
    await look(page, '透視')
    check('見方を替えると、札は消える', (await card(page)) === null, await card(page))
    await pick(page, await facing(page, 1))
    c = await card(page)
    check('透視では、半径 1 の所に 2 点', c?.head === '重なっている元の点 2 つ' && c.labels.length === 2 && c.labels.includes('w = 0'), c)
    const other = c.labels.findIndex((l) => l !== 'w = 0')
    await go(page, other)
    const d = await card(page)
    check('押すと断面が移り、札は動かない', d?.pressed[other] && !d.pressed[1 - other] && d.box.join() === c.box.join(), [c.box, d])
    await shot(page, 'moved')
    await page.locator('.origins .back').click()
    await page.waitForTimeout(1200)
    const e = await card(page)
    check('元の断面へ戻る', e?.pressed[1 - other] && !e.pressed[other] && e.box.join() === c.box.join(), e)
    await page.locator('.nd-turn input').evaluate((i) => { i.value = '30'; i.dispatchEvent(new Event('input', { bubbles: true })) })
    await page.waitForTimeout(1500)
    check('世界を回すと、札は消える', (await card(page)) === null)
    await shot(page, 'turned')
    check('誤りが無い（球面）', page.errors.length === 0, page.errors)
    await page.context().close()
  })
  await run('曲線', async () => {
    const page = await open(browser, '\\left(\\cos t,0,\\sin 2t,\\sin t\\right)', 4)
    await look(page, '座標を保つ')
    await pick(page, [0, 0, 0])
    const c = await card(page)
    check('重なる曲線の 2 点と t', c?.head === '重なっている元の点を 2 つ見つけた' && c.labels.join() === 'w = 1,w = −1' && c.text.includes('t = 1.571') && c.text.includes('t = 4.712'), c)
    await go(page, 1)
    const d = await card(page)
    check('射影と断面の札が w = −1 で開く', await page.evaluate(() => !!document.querySelector('.shadow-card')) && d?.pressed[1], d)
    await shot(page, 'curve')
    await page.locator('.origins .back').click()
    await page.waitForTimeout(600)
    check('戻ると札が閉じる', await page.evaluate(() => !document.querySelector('.shadow-card')))
    check('誤りが無い（曲線）', page.errors.length === 0, page.errors)
    await page.context().close()
  })
  await run('5 次元', async () => {
    // 断面 w = w₂ = 0 は半径 1 の球面。その上は、中心 (1, 0)・半径 1 の円
    const page = await open(browser, 'x^2+y^2+z^2+(w-1)^2+w_2^2=2', 5)
    await look(page, '座標を保つ')
    await pick(page, await facing(page, 1))
    await page.waitForTimeout(1500)
    const c = await card(page)
    check('5 次元の球面の内側は曲線', c?.head === '重なっている元の点: (w, w₂) は曲線' && /w: 0 〜 2/.test(c.note) && c.labels[0].startsWith('例'), c)
    await go(page, 0)
    const d = await card(page)
    check('例の点を通る断面へ移る', d?.pressed[0] && d.box.join() === c.box.join(), d)
    await shot(page, 'five')
    check('誤りが無い（5 次元）', page.errors.length === 0, page.errors)
    await page.context().close()
  })
  await run('幅 390', async () => {
    const page = await open(browser, 'x^2+y^2+z^2+w^2=1', 4, true)
    await pick(page, await facing(page, 1))
    const c = await card(page)
    check('幅 390 でもはみ出さない', !!c && c.box[0] >= 0 && c.box[2] <= 390 && c.box[1] >= 0 && (await page.evaluate(() => document.documentElement.scrollWidth)) <= 390, c)
    const free = await page.evaluate(() => [...document.querySelectorAll('.origins button')].every((b) => { const r = b.getBoundingClientRect(); return b.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)) }))
    check('幅 390 でも、札のボタンがほかの操作に隠れない', free)
    await shot(page, 'phone')
    check('誤りが無い（幅 390）', page.errors.length === 0, page.errors)
    await page.context().close()
  })
  await browser.close()
  console.log(failures.length ? `${failures.length} 個が不合格` : '全部通過')
  process.exit(failures.length ? 1 : 0)
})()
