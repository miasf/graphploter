// 4 次元以上の行の、射影と断面の並べ見（src/lib/shadowSection.ts・ShadowCard.svelte）を、手元の Chrome で実際に操作して確かめる。
//
//   node scripts/check-shadow-card.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 式の下の「断面 w = 0」を押すと開き、一覧の位置が動かない。座標の一覧。影の 1 点の上の値（球なら ±√(4 − r²)）。
// 切る値が本体のスライダーと同じ。斜めに切る・図へ・戻す。断面を並べる。影の図形（クラインの壺）。幅 390。
// 回す（2 つの面の同時の回転・速さの比・保存と取り消し）。
// 開発サーバーは別に立てておく。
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
async function open(browser, mobile) {
  const page = await (await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true } : { viewport: { width: 1280, height: 900 } })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/', { timeout: 120000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}
/** 式を打って、4 次元にする */
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(150)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  const up = page.locator('aside button', { hasText: '次元を 4 にする' })
  await up.first().waitFor({ timeout: 20000 })
  await up.first().evaluate((b) => b.click())
  await page.waitForSelector('.shadow-open', { state: 'attached', timeout: 20000 })
  await calm(page)
}
const places = (page) => page.evaluate(() => [...document.querySelectorAll('aside li.item, aside .shadow-open')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.top), Math.round(r.height)] }))
/** 計算が終わり、一覧の位置が 2 秒変わらなくなるまで待つ（計算の途中だけ出る行があるので） */
const calm = async (page) => {
  for (let same = 0, last = ''; same < 4; ) {
    const now = (await page.evaluate(() => document.querySelector('aside').innerText.includes('計算中'))) ? '' : JSON.stringify(await places(page))
    if (process.env.DBG && last && now !== last) console.log('    動いた:', now, await text(page, 'aside li.item'))
    same = now && now === last ? same + 1 : 0
    last = now
    await page.waitForTimeout(500)
  }
}
const inCard = (page) => page.evaluate(() => [...document.querySelectorAll('.shadow-card .bar, .shadow-card .coords, .shadow-card .over')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.top), Math.round(r.height)] }))
const text = (page, s) => page.evaluate((s) => (document.querySelector(s)?.innerText ?? '').replace(/\s+/g, ' ').trim(), s)
const press = async (page, sel, label, wait = 1500) => {
  await page.evaluate(([s, t]) => [...document.querySelectorAll(s)].find((b) => !t || b.textContent.trim() === t).click(), [sel, label])
  await page.waitForTimeout(wait)
}
const ready = (page) => page.waitForFunction(() => document.querySelector('.shadow-card') && ![...document.querySelectorAll('.shadow-card .over')].some((e) => e.innerText.includes('計算中')), null, { timeout: 20000 })
const pick = async (page, x, y) => {
  const box = await page.locator('.shadow-card canvas').first().boundingBox()
  await page.mouse.click(box.x + box.width * x, box.y + box.height * y)
  await page.waitForTimeout(500)
  await ready(page)
}
const titles = (page) => page.evaluate(() => [...document.querySelectorAll('.shadow-card .title')].map((e) => e.innerText))
const values = async (page) => (await page.evaluate(() => [...document.querySelectorAll('.shadow-card .value')].map((e) => Number(e.innerText.replace('−', '-').replace('約 ', '')))))

const angles = async (page) => ((await titles(page))[0].match(/−?[\d.]+°/g) ?? []).map((a) => Number(a.replace('−', '-').replace('°', '')))
const choose = async (page, label, name) => {
  await page.locator(`.shadow-card select[aria-label="${label}"]`).selectOption({ label: name })
  await page.waitForTimeout(400)
}
const setRatio = async (page, r) => {
  await page.evaluate((r) => { const f = document.querySelector('.shadow-card .twins math-field'); f.focus(); f.value = r; f.dispatchEvent(new InputEvent('input', { bubbles: true })) }, String(r))
  await page.waitForTimeout(600)
}
const slide = async (page, v) => {
  await page.evaluate((v) => { const r = document.querySelector('.shadow-card input[type=range]'); for (const x of v) { r.value = String(x); r.dispatchEvent(new Event('input', { bubbles: true })) } r.dispatchEvent(new Event('change', { bubbles: true })) }, v)
  await page.waitForTimeout(1500)
}
const twins = (page) => page.evaluate(() => [...document.querySelectorAll('.shadow-card select')].map((s) => s.selectedOptions[0].label).concat(document.querySelector('.shadow-card .twins math-field').value))
const near = (a, b, eps) => { const d = ((((a - b) % 360) + 540) % 360) - 180; return Math.abs(d) <= eps }

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=40,40'] })
  {
    const page = await open(browser)
    await type(page, 'x^2+y^2+z^2+w^2=4')
    const at = await places(page)
    await press(page, '.shadow-open', '', 3000)
    check('開いても一覧の位置は同じ', await places(page), at)
    check('座標の一覧', await text(page, '.shadow-card .coords'), 'x 横 y 奥 z 縦 w = 0')
    check('題', await titles(page), ['射影: w の向きにつぶす', '断面: w = 0'])
    const card = await inCard(page)
    await pick(page, 0.5, 0.5)
    const v = await values(page)
    check('球の真ん中の上は ±2', v.map((x) => Math.round(x * 10) / 10), [-2, 2])
    check('押しても札の中の位置は同じ', await inCard(page), card)
    await press(page, '.shadow-card .value', '')
    check('値を押すと、本体の断面も動く', [Math.abs(Number((await text(page, '.shadow-open')).replace(/^断面 w = ([−\d.]+).*$/, '$1').replace('−', '-')) - v[0]) < 0.01, await places(page)], [true, at])
    await pick(page, 0.02, 0.02)
    await press(page, '.shadow-card button', '斜めに切る', 2500)
    check('斜めに切る: 題', (await titles(page))[1], '断面: x + y + z + w = 0')
    check('斜めに切っても札の中の位置は同じ', await inCard(page), card)
    check('斜めに切っても、本体は変わらない', (await text(page, '.shadow-open')).startsWith('断面 w = −'), true)
    await press(page, '.shadow-card button', '断面を並べる', 4000)
    const cuts = await page.evaluate(() => [...document.querySelectorAll('.shadow-card .frame span')].map((e) => Number(e.innerText.replace('−', '-'))))
    // 半径 2 の球を x + y + z + w = c で切れるのは |c| ≤ 4
    check('並べた断面は 8 枚で、同じ間隔・図形のある範囲', [cuts.length, cuts.every((c, k) => k === 0 || Math.abs(c - cuts[k - 1] - (cuts[1] - cuts[0])) < 0.03), Math.abs(cuts[0]) > 2.4 && Math.abs(cuts[0]) < 4], [8, true, true])
    check('並べても札の中の位置は同じ', await inCard(page), card)
    if (shots) await page.screenshot({ path: `${shots}/shadow-many.png` })
    await press(page, '.shadow-card button', '射影と断面')
    await press(page, '.shadow-card button', '図へ', 2500)
    const normal = () => page.evaluate(() => { const v = [...document.querySelectorAll('.shadow-card .normal .numbers math-field')].map((e) => Number(e.value.replace('−', '-'))); return v.map((x) => Math.round((x / Math.hypot(...v)) * 100) / 100) })
    check('図へ: 本体の図が切る向きに回り、断面の値も移る', [await normal(), await text(page, '.shadow-open'), await page.evaluate(() => [...document.querySelectorAll('.shadow-card button')].some((b) => b.innerText === '斜めに切る'))], [[0.5, 0.5, 0.5, 0.5], '断面 w = 0', true])
    check('図へ: 一覧の位置', (await places(page)).map((v) => v[0]), at.map((v) => v[0]))
    await press(page, '.shadow-card .close', '')
    check('閉じても一覧の位置は同じ', [await page.locator('.shadow-card').count(), await places(page)], [0, at])
    check('球: console の誤り', page.errors, [])
    await page.context().close()
  }
  {
    // 式に合わせて斜めに切って戻す・行を隠す・2D にする・行を消す
    const page = await open(browser)
    await type(page, 'x^2+y^2+z^2+w^2\\le4')
    await press(page, '.shadow-open', '', 3000)
    await pick(page, 0.5, 0.5)
    check('不等式: 点の上は区間', /の上: −2 ≤ w ≤ 2（区間・端を含む）$/.test((await text(page, ".shadow-card .over")).replace(" （", "（")), true)
    await press(page, '.shadow-card button', '斜めに切る', 2500)
    await press(page, '.shadow-card button', '戻す')
    check('戻す', (await titles(page))[1], '断面: w = 0')
    await page.evaluate(() => { const f = document.querySelector('.shadow-card .normal math-field'); f.focus(); f.value = '-1'; f.dispatchEvent(new InputEvent('input', { bubbles: true })) })
    await page.waitForTimeout(2000)
    check('切る向きの欄', (await titles(page))[1], '断面: −x + w = 0')
    await press(page, '.shadow-card button', '戻す')
    await page.evaluate(() => { const r = document.querySelector('.shadow-card input[type=range]'); r.value = '1'; r.dispatchEvent(new Event('input', { bubbles: true })) })
    await page.waitForTimeout(1200)
    check('切る値のスライダーは本体と同じ', [await text(page, '.shadow-open'), (await titles(page))[1]], ['断面 w = 1', '断面: w = 1'])
    await press(page, 'button.mode-toggle', null, 2500)
    if (shots) await page.screenshot({ path: `${shots}/shadow-2d.png` })
    check('2D でも誤りなし', page.errors, [])
    await press(page, 'button.mode-toggle', null, 2500)
    await page.evaluate(() => document.querySelector('aside li.item button[aria-label="削除"]').click())
    await page.waitForTimeout(800)
    check('行を消すと閉じる', [await page.locator('.shadow-card').count(), page.errors], [0, []])
    await page.context().close()
  }
  {
    const page = await open(browser)
    await type(page, '\\left(\\left(2+\\cos v\\right)\\cos u,\\left(2+\\cos v\\right)\\sin u,\\sin v\\cos\\frac{u}{2},\\sin v\\sin\\frac{u}{2}\\right)')
    const at = await places(page)
    await press(page, '.shadow-open', '', 3000)
    check('影の図形: 座標の一覧', await text(page, '.shadow-card .coords'), 'x 横 y 奥 z 縦 w 射影')
    check('影の図形: 位置', await places(page), at)
    await pick(page, 0.3, 0.55)
    const v = await values(page)
    check('影の図形: 点の上の値がある', v.length > 0 && v.every((x) => Math.abs(x) <= 1.001), true)
    if (shots) await page.screenshot({ path: `${shots}/shadow-klein.png` })
    check('影の図形: console の誤り', page.errors, [])
    await page.context().close()
  }
  {
    // 回す: 2 つの面の同時の回転と、速さの比
    const page = await open(browser)
    await type(page, '\\left(\\cos u,\\sin u,\\cos v,\\sin v\\right)')
    const at = await places(page)
    await press(page, '.shadow-open', '', 3000)
    const card = await inCard(page)
    await press(page, '.shadow-card button', '回す')
    check('回す: 札の中の位置は同じ', await inCard(page), card)
    check('回す: 初めの面と比', [await twins(page), await angles(page)], [['xw', 'yz', '1'], [0, 0]])
    await setRatio(page, -2)
    await slide(page, [10, 25, 30])
    check('回す: つまみで、2 つ目の面は比のとおり', await angles(page), [30, -60])
    await press(page, '.shadow-card .play', '', 2500)
    if (shots) await page.screenshot({ path: `${shots}/shadow-turn.png` })
    check('回す: 再生の間も位置は同じ', [await inCard(page), (await places(page)).map((v) => v[0])], [card, at.map((v) => v[0])])
    await press(page, '.shadow-card .play', '', 1500)
    const [a, b] = await angles(page)
    check('回す: 再生で進み、比のとおり', [!near(a, 30, 5), near(b + 60, -2 * (a - 30), 0.3)], [true, true])
    if (!near(b + 60, -2 * (a - 30), 0.3)) console.log('   ', a, b)
    await page.waitForTimeout(1500)
    check('回す: 止まっている', await angles(page), [a, b])
    await page.waitForTimeout(1500)
    await page.reload()
    await page.waitForSelector('.shadow-open', { state: 'attached', timeout: 30000 })
    await calm(page)
    // 開いていた札は、読み込み直しても開く
    await page.waitForSelector('.shadow-card', { timeout: 30000 })
    await page.waitForTimeout(3000)
    await press(page, '.shadow-card button', '回す')
    check('回す: 開き直しても、面・比・角が同じ', [await twins(page), await angles(page)], [['xw', 'yz', '-2'], [a, b]])
    await choose(page, '1 つ目の面', 'yz')
    check('回す: 1 つ目に 2 つ目の面を選ぶと入れ替わる', (await twins(page)).slice(0, 2), ['yz', 'xw'])
    await choose(page, '2 つ目の面', 'なし')
    check('回す: 1 つだけ', [(await angles(page)).length, await inCard(page)], [1, card])
    await slide(page, [90])
    check('回す: 1 つだけのつまみ', await angles(page), [90])
    await page.keyboard.press('Escape')
    await press(page, '.shadow-card .close', '')
    check('回す: 閉じても一覧の位置は同じ', (await places(page)).map((v) => v[0]), at.map((v) => v[0]))
    check('回す: console の誤り', page.errors, [])
    await page.context().close()
  }
  {
    const page = await open(browser, true)
    await type(page, 'x^2+y^2+z^2+w^2=4')
    const at = await places(page)
    await press(page, '.shadow-open', '', 3000)
    check('390: 開いても一覧の位置は同じ', await places(page), at)
    const over = () => page.evaluate(() => {
      const c = document.querySelector('.shadow-card').getBoundingClientRect()
      const hit = [...document.querySelectorAll('button')].filter((b) => !b.closest('.shadow-card, aside') && b.offsetParent).filter((b) => { const r = b.getBoundingClientRect(); return r.width > 0 && r.left < c.right && r.right > c.left && r.top < c.bottom && r.bottom > c.top })
      const sheet = document.querySelector('aside').getBoundingClientRect()
      return [hit.map((b) => b.innerText || b.ariaLabel), c.left >= 0 && c.right <= 390 && c.top >= 0, c.bottom <= sheet.top + 1]
    })
    check('390: 小さな窓は、ほかのボタン・シートに重ならない', await over(), [[], true, true])
    if (shots) await page.screenshot({ path: `${shots}/shadow-m1.png` })
    await page.evaluate(() => [...document.querySelectorAll('button')].find((b) => /キーボードを(閉|隠)/.test((b.getAttribute('aria-label') || '') + (b.title || '')))?.click())
    await page.waitForTimeout(900)
    await press(page, '.shadow-card .size', '')
    check('390: 大きくしても、ほかのボタン・シートに重ならない', await over(), [[], true, true])
    if (shots) await page.screenshot({ path: `${shots}/shadow-m2.png` })
    const card = await inCard(page)
    await press(page, '.shadow-card button', '回す')
    check('390: 回す', [await inCard(page), await over(), await page.evaluate(() => [...document.querySelectorAll('.shadow-card .bar')].every((b) => b.scrollWidth <= b.clientWidth))], [card, [[], true, true], true])
    if (shots) await page.screenshot({ path: `${shots}/shadow-m3.png` })
    check('390: console の誤り', page.errors, [])
    await page.context().close()
  }
  await browser.close()
  console.log(failures.length ? `失敗 ${failures.length} 件` : '全部通った')
  process.exit(failures.length ? 1 : 0)
})()
