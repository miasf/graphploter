// 超立方体を 6 つの向きで比べる札（src/lib/ndSix.ts・NdSix.svelte）を、Chrome で実際に操作して確かめる。
//
//   node scripts/check-nd-six.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: ▾ のメニューから開く。6 枚が同じ角。つまみ・印・▶・頂点と辺の選びで、札の中の位置が動かない。表の数（手計算）。
// 本体の世界の回転に写す・元に戻す。5 次元で軸を選ぶ。幅 390 ではみ出さない。開発サーバーは別に立てておく（画面が無ければ xvfb-run -a）。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const failures = []
const check = (name, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`}`)
}
const card = '.nd-six'
async function open(browser, mobile) {
  const page = await (await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true } : { viewport: { width: 1280, height: 900 } })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/')
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}
async function dims(page, label) {
  await page.click('.nd-menu .arrow')
  await page.locator('.nd-menu .item', { hasText: label }).first().click()
  await page.waitForTimeout(500)
}
async function openCard(page) {
  await page.click('.nd-menu .arrow')
  await page.locator('.nd-menu .six', { hasText: '6 つの向き' }).click()
  await page.waitForSelector(card)
}
/** 札の中の、押すもの・図・表の位置 */
const places = (page) => page.evaluate((c) => [c, ...['.head', '.big', '.thumb', '.controls button', '.controls input', '.choose select', '.table'].map((s) => `${c} ${s}`)].flatMap((s) => [...document.querySelectorAll(s)].map((e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(Math.round).join() })), card)
const rows = (page) => page.evaluate((c) => [...document.querySelectorAll(`${c} tbody tr`)].map((r) => [...r.children].map((e) => e.textContent.trim())), card)
const captions = (page) => page.evaluate((c) => [...document.querySelectorAll(`${c} .thumb`)].map((e) => [...e.querySelectorAll('b, span')].map((x) => x.textContent.replace('変化 ', '')).join(' ')), card)
const angle = (page) => page.evaluate((c) => document.querySelector(`${c} output`).textContent, card)
const mark = (page, d) => page.locator(`${card} .marks button`, { hasText: new RegExp(`^${d}°$`) }).click()
const pick = (page, value) => page.selectOption(`${card} .choose select`, value)
const lit = (page) => page.evaluate((c) => [document.querySelectorAll(`${c} svg circle.lit`).length, document.querySelectorAll(`${c} svg line.lit`).length], card)
const outside = (page) => page.evaluate((c) => { const w = innerWidth, h = innerHeight; const r = document.querySelector(c).getBoundingClientRect(); return [r.left < 0 || r.right > w || r.top < 0 || r.bottom > h, document.documentElement.scrollWidth > w, document.querySelector(`${c} .body`).scrollWidth > document.querySelector(`${c} .body`).clientWidth] }, card)
const world = (page) => page.evaluate(() => [document.querySelector('.nd-turn select').value, document.querySelector('.nd-turn output').textContent, document.querySelector('.nd-turn .tool[aria-label="世界の回転と視点を戻す"]').disabled])
const shot = async (page, name) => { if (shots) await page.screenshot({ path: `${shots}/${name}.png` }) }

async function tour(page, name) {
  check(`${name}: 3D のメニューには出ない`, await page.evaluate(() => { document.querySelector('.nd-menu .arrow').click(); return new Promise((r) => setTimeout(() => { const n = [...document.querySelectorAll('.nd-menu .six')].filter((e) => e.textContent.includes('6 つの向き')).length; document.querySelector('.nd-menu .arrow').click(); r(n) }, 100)) }), 0)
  await dims(page, '4D')
  await openCard(page)
  check(`${name}: はみ出さない`, await outside(page), [false, false, false])
  const before = await places(page)
  check(`${name}: 0° は、どの面でも変化なし`, await captions(page), ['xy', 'xz', 'yz', 'xw', 'yw', 'zw'].map((p) => `${p} 0/32`))
  check(`${name}: 透視ありの 0° は 16 点`, (await rows(page)).map((r) => r[1]), Array(6).fill('16'))
  await shot(page, `${name}-0`)
  await mark(page, 30)
  check(`${name}: 30° で、w が混ざらない 3 枚は変化 0`, (await rows(page)).slice(0, 3).map((r) => r[2]), ['0', '0', '0'])
  check(`${name}: w が混ざる 3 枚は変わる`, (await rows(page)).slice(3).every((r) => Number(r[2]) > 0), true)
  await pick(page, 'edge.0')
  check(`${name}: 辺は 6 枚＋大きい 1 枚で光る`, await lit(page), [14, 7])
  await shot(page, `${name}-edge`)
  await pick(page, 'vertex.15')
  check(`${name}: 頂点も 7 枚で光る`, await lit(page), [7, 0])
  await page.click(`${card} .play`)
  await page.waitForTimeout(700)
  const moving = await places(page)
  await page.click(`${card} .play`)
  const stopped = await angle(page)
  check(`${name}: ▶ で角が動く`, stopped !== '30°', true)
  check(`${name}: 動かす前・間・後で位置が同じ`, [moving, await places(page)].map((p) => JSON.stringify(p) === JSON.stringify(before)), [true, true])
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false })
  {
    const page = await open(browser, false)
    await tour(page, 'pc')
    // 透視なし（座標を保つ）: 8 点、xw 30° の x の辺は cos 30°、w の辺は sin 30°
    await page.locator('.nd-look button', { hasText: '座標を保つ' }).click()
    await mark(page, 0)
    await pick(page, '')
    check('透視なしの 0° は 8 点', (await rows(page)).map((r) => r[1]), Array(6).fill('8'))
    await pick(page, 'vertex.0')
    check('重なった頂点を書く', (await rows(page))[0], ['xy', '(−1, −1, −1)', '−1', '1', '2 つの頂点が重なっている: (−1, −1, −1, 1) と'])
    await pick(page, '')
    await mark(page, 30)
    check('xw 30° の辺', (await rows(page))[3], ['xw', '16', '16', '0.866', '1', '1', '0.5'])
    await mark(page, 45)
    check('xw 45° は 12 点', (await rows(page))[3].slice(1, 3), ['12', '16'])
    // 大きい図を直に押す: 真ん中の上のほうまで探して、何かが選ばれる。ドラッグは選びを変えず、7 枚の視点を回す
    const box = await page.locator(`${card} .big`).boundingBox()
    const spot = await page.evaluate((c) => { const k = [...document.querySelectorAll(`${c} .big circle`)][3]; return [Number(k.getAttribute('cx')), Number(k.getAttribute('cy'))] }, card)
    await page.mouse.click(box.x + spot[0] + 1, box.y + spot[1] + 1)
    const chosen = await page.inputValue(`${card} .choose select`)
    check('図の頂点を押すと選ばれる', chosen.startsWith('vertex.'), true)
    const lines = () => page.evaluate((c) => [...document.querySelectorAll(`${c} svg`)].map((s) => s.querySelector('line').getAttribute('x1')), card)
    const old = await lines()
    await page.mouse.move(box.x + 100, box.y + 100)
    await page.mouse.down()
    await page.mouse.move(box.x + 160, box.y + 120, { steps: 5 })
    await page.mouse.up()
    check('ドラッグで 7 枚とも回り、選びは同じ', [(await lines()).every((v, k) => v !== old[k]), await page.inputValue(`${card} .choose select`)], [true, chosen])
    // 本体に写す・元に戻す
    await page.locator(`${card} .thumb`).nth(5).click()
    await mark(page, 30)
    await page.click(`${card} .apply`)
    await page.selectOption('.nd-turn select', '2.3')
    check('zw 30° を本体に写す', await world(page), ['2.3', '30°', false])
    await page.waitForTimeout(1500)
    await shot(page, 'pc-applied')
    await page.click(`${card} .close`)
    await page.evaluate(() => document.activeElement?.blur())
    await page.keyboard.press('Control+z')
    await page.waitForTimeout(800)
    check('元に戻すで戻る', await world(page), ['2.3', '0°', true])
    // 5 次元: x・y・z・w₂ を選ぶ
    await dims(page, '5D')
    await page.locator('.nd-look button', { hasText: '透視' }).click()
    await openCard(page)
    await page.selectOption(`${card} .axes select >> nth=3`, '4')
    check('5D の面', (await captions(page)).map((t) => t.split(' ')[0]), ['xy', 'xz', 'yz', 'xw₂', 'yw₂', 'zw₂'])
    check('奥行きでない w₂ は、透視でも 8 点', (await rows(page)).map((r) => r[1]), Array(6).fill('8'))
    const five = await places(page)
    await mark(page, 45)
    await pick(page, 'edge.31')
    check('5D でも位置が同じ', JSON.stringify(await places(page)) === JSON.stringify(five), true)
    await shot(page, 'pc-5d')
    await page.click('.mode-toggle')
    await page.waitForTimeout(500)
    check('2D にすると閉じる', await page.locator(card).count(), 0)
    check('pc: 誤りなし', page.errors, [])
  }
  {
    const page = await open(browser, true)
    await tour(page, 'phone')
    check('phone: 表を開いてもはみ出さない', await outside(page), [false, false, false])
    await shot(page, 'phone-vertex')
    await page.evaluate((c) => { const b = document.querySelector(`${c} .body`); b.scrollTop = b.scrollHeight }, card)
    await shot(page, 'phone-table')
    await page.click(`${card} .close`)
    check('phone: 閉じる', await page.locator(card).count(), 0)
    check('phone: 誤りなし', page.errors, [])
  }
  await browser.close()
  console.log(failures.length ? `${failures.length} 件失敗` : 'すべて成功')
  process.exit(failures.length ? 1 : 0)
})()
