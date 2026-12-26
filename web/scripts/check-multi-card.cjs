// 多変数関数の定義の行の、点の値の札（src/lib/multiPoint.ts・MultiCard.svelte）を、手元の Chrome で実際に操作して確かめる。
//
//   node scripts/check-multi-card.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 帯の文を押すと開き、一覧の位置が動かない。値・|F|・ヤコビ行列（数と式）が合う。図の点を押すと、全部の成分の値。
// |F| の等値面・霧。曲線の成分ごとのグラフ。保存して開き直す・取り消し。幅 390。開発サーバーは別に立てておく。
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
  await page.goto(base + '/')
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}
const places = (page) => page.evaluate(() => [...document.querySelectorAll('aside li.item, .multi-strip .buttons, .multi-strip .read')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.top), Math.round(r.height)] }))
/** 計算が終わり、位置が 2 秒変わらなくなるまで待つ */
const calm = async (page) => {
  for (let same = 0, last = ''; same < 4; ) {
    const now = (await page.evaluate(() => document.querySelector('aside').innerText.includes('計算中') || !document.querySelector('aside li.item .status .info'))) ? '' : JSON.stringify(await places(page))
    same = now && now === last ? same + 1 : 0
    last = now
    await page.waitForTimeout(500)
  }
}
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(150)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  await calm(page)
}
const text = (page, s) => page.evaluate((s) => (document.querySelector(s)?.innerText ?? '').replace(/\s+/g, ' ').trim(), s)
const press = async (page, sel, label, wait = 1200) => {
  await page.evaluate(([s, t]) => [...document.querySelectorAll(s)].find((b) => !t || b.textContent.trim() === t).click(), [sel, label])
  await page.waitForTimeout(wait)
}
/** 札の値（見出し → 数） */
const values = (page) => page.evaluate(() => [...document.querySelectorAll('.multi-card .value, .multi-card .tag')].map((e) => Number(e.innerText.split('=')[1].trim().replace('−', '-').replace('…', 'NaN'))))
/** ヤコビ行列の、画面の文字（数式の部品の中の文字だけ） */
const matrix = (page) => page.evaluate(() => [...document.querySelectorAll('.multi-card .matrix .ML__mathit, .multi-card .matrix .ML__cmr')].map((e) => e.textContent).join(''))
const setField = async (page, label, v) => {
  await page.evaluate(([l, v]) => { const f = document.querySelector(`.multi-card math-field[aria-label="${l}"]`); f.focus(); f.value = v; f.dispatchEvent(new InputEvent('input', { bubbles: true })); f.blur() }, [label, v])
  await page.waitForTimeout(900)
}
const inCard = (page) => page.evaluate(() => [...document.querySelectorAll('.multi-card .bar, .multi-card .matrix')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.top), Math.round(r.height)] }))
const label = (page) => page.evaluate(() => [...document.querySelectorAll('main *')].filter((e) => e.children.length === 0 && /^[A-Za-z]\(.*\) = /.test(e.textContent) && !e.closest('.multi-card') && !e.hidden).map((e) => e.textContent)[0] ?? '')

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=2000,50'] })
  {
    const page = await open(browser)
    await type(page, 'F\\left(x,y,z\\right)=\\left(xy,yz,x+2z\\right)')
    const at = await places(page)
    await press(page, '.multi-strip .read', '', 2500)
    check('開いても一覧の位置は同じ', await places(page), at)
    check('初めの点 (1, 1, 1) の値と大きさ', await values(page), [1, 1, 3, 3.317])
    const card = await inCard(page)
    await setField(page, 'x の値', '2')
    await setField(page, 'z の値', '-1')
    check('点を書き換えた値', await values(page), [2, -1, 0, 2.236])
    check('札を開いている間は、図には印だけ', [await label(page), await page.evaluate(() => window.__viewer.pickShown)], ['', true])
    // J = (y, x, 0; 0, z, y; 1, 0, 2)、det = 2yz + xy = 0 …… (2, 1, −1) で 2·1·(−1) + 2·1 = 0
    check('ヤコビ行列（数）', [await matrix(page), await text(page, '.multi-card .note')], ['1012−10012', 'det J = 0'])
    await press(page, '.multi-card button', '式', 500)
    await page.waitForFunction(() => document.querySelector('.multi-card .note').innerText === '', null, { timeout: 60000 })
    check('ヤコビ行列（式）', await matrix(page), 'y01xz00y2')
    check('札の中の位置は同じ', await inCard(page), card)
    await press(page, '.multi-card button', '等値面', 3000)
    check('|F| の等値面', [await text(page, '.multi-strip .read'), (await text(page, 'aside li.item .status')).split(' · ')[0]], ['|F| = c の点の全部（逆像）', '陰関数'])
    check('|F| の図でも一覧の位置は同じ', await places(page), at)
    if (shots) await page.screenshot({ path: `${shots}/card-norm.png` })
    // 面の上を押す: 値の大きさが c と同じ
    await page.mouse.click(860, 420)
    await page.waitForTimeout(1500)
    const c = Number(await text(page, '.multi-strip .line .value'))
    check('面の上を押すと |F| = c', Math.abs((await values(page))[3] - c) < 0.01 * c, true)
    await press(page, '.multi-card button', '霧', 3000)
    check('|F| の霧でも一覧の位置は同じ', [await text(page, '.multi-strip .read'), await places(page)], ['領域の各点の |F|', at])
    const before = await values(page)
    await page.waitForTimeout(1500)
    await page.reload()
    await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
    await calm(page)
    check('開き直しても |F| の霧', [await text(page, '.multi-strip .read'), await places(page)], ['領域の各点の |F|', at])
    await press(page, '.multi-strip .read', '', 2500)
    check('開き直しても同じ点', await values(page), before)
    await press(page, 'aside li.item button[aria-label="削除"]', '')
    check('行を消すと札も消える', await page.locator('.multi-card').count(), 0)
    await press(page, '.undo-delete', '', 2500)
    check('消した行を戻すと、同じ図・同じ点', [await text(page, '.multi-strip .read'), await places(page)], ['領域の各点の |F|', at])
    if ((await page.locator('.multi-card').count()) === 0) await press(page, '.multi-strip .read', '', 2500)
    check('消した行を戻した後の値', await values(page), before)
    await press(page, '.multi-card button', '霧', 2500)
    check('もう 1 回で初めの図', await text(page, '.multi-strip .read'), '今は矢印（ベクトル場）')
    await press(page, '.multi-card .close', '')
    check('閉じると札も点も消える', [await page.locator('.multi-card').count(), await label(page), await places(page)], [0, '', at])
    // 札を閉じていても、図の点を押せば、全部の成分の値
    await press(page, '.multi-strip button', '成分 2', 3000)
    await page.mouse.click(800, 380)
    await page.waitForTimeout(1500)
    const got = /^F\((.*), (.*), (.*)\) = \((.*), (.*), (.*)\)\n\|F\| = (.*)$/.exec((await label(page)).replace(/−/g, '-'))?.slice(1).map(Number)
    check('図の点を押すと、全部の成分の値と大きさ', !!got && [got[0] * got[1] - got[3], got[1] * got[2] - got[4], got[0] + 2 * got[2] - got[5], Math.hypot(got[3], got[4], got[5]) - got[6]].every((d) => Math.abs(d) < 0.05), true)
    check('押しても一覧の位置は同じ', await places(page), at)
    check('組の関数: console の誤り', page.errors, [])
    await page.context().close()
  }
  {
    const page = await open(browser)
    await type(page, 'f\\left(x,y,z,w\\right)=xw+yz')
    await press(page, '.multi-strip .read', '', 2500)
    check('1 つの値: 値と勾配', [await values(page), await matrix(page)], [[2], '1111'])
    check('1 つの値: |f| の図は無い', await page.evaluate(() => document.querySelector('.multi-card').innerText.includes('を図に')), false)
    await setField(page, 'w の値', '3')
    check('4 つ目の引数は、行のつまみと同じ', [await values(page), await page.evaluate(() => document.querySelector('.multi-strip input[aria-label="w の値"]').value)], [[4], '3'])
    await press(page, '.multi-card button', '式', 500)
    await page.waitForFunction(() => document.querySelector('.multi-card .note').innerText === '', null, { timeout: 60000 })
    check('1 つの値: 勾配の式', await matrix(page), 'wzyx')
    check('1 つの値: console の誤り', page.errors, [])
    await page.context().close()
  }
  {
    const page = await open(browser)
    await type(page, 'p\\left(s\\right)=\\left(\\cos s,\\sin s,\\cos2s,\\frac{s}{4}\\right)')
    const at = await places(page)
    await press(page, '.multi-strip .read', '', 3000)
    check('曲線: 開いても一覧の位置は同じ', await places(page), at)
    check('曲線: グラフは成分 4 つと大きさ', await page.locator('.multi-card .chart path').count(), 5)
    const box = await page.locator('.multi-card .chart svg').nth(3).boundingBox()
    // 右端（s = 2π）まで引く
    await page.mouse.move(box.x + 20, box.y + 20)
    await page.mouse.down()
    await page.mouse.move(box.x + box.width + 30, box.y + 20, { steps: 5 })
    await page.mouse.up()
    await page.waitForTimeout(900)
    const v = await values(page)
    check('曲線: グラフを引くと、全部の成分の値が動く', v.map((x, k) => Math.abs(x - [1, 0, 1, Math.PI / 2, Math.hypot(1, 1, Math.PI / 2)][k]) < 0.02), [true, true, true, true, true])
    await press(page, '.multi-card button', '式', 500)
    await page.waitForFunction(() => document.querySelector('.multi-card .note').innerText === '', null, { timeout: 60000 })
    // 分数は、部品の並びでは分母が先
    check('曲線: 速度の式は、書いた文字で', await matrix(page), '−sinscoss−2sin2s41')
    if (shots) await page.screenshot({ path: `${shots}/card-curve.png` })
    check('曲線: console の誤り', page.errors, [])
    await page.context().close()
  }
  {
    const page = await open(browser)
    await type(page, 'F\\left(x,y\\right)=\\left(x\\cos y,x\\sin y,y\\right)')
    const at = await places(page)
    await press(page, '.multi-strip .read', '', 2500)
    check('曲面: (1, 1) での値', await values(page), [0.5403, 0.8415, 1, 1.414])
    await press(page, '.multi-card button', '高さ', 3000)
    check('曲面: 高さ = |F|', [await text(page, '.multi-strip .read'), await places(page)], ['高さ = |F|', at])
    if (shots) await page.screenshot({ path: `${shots}/card-surface.png` })
    check('曲面: console の誤り', page.errors, [])
    await page.context().close()
  }
  for (const [name, latex] of [['組', 'F\\left(x,y,z\\right)=\\left(xy,yz,x+2z\\right)'], ['曲線', 'p\\left(t\\right)=\\left(\\cos t,\\sin t,\\cos2t,\\sin2t\\right)']]) {
    const page = await open(browser, true)
    await type(page, latex)
    const at = await places(page)
    await press(page, '.multi-strip .read', '', 2500)
    check(`390 ${name}: 開いても一覧の位置は同じ`, await places(page), at)
    const over = () => page.evaluate(() => {
      const c = document.querySelector('.multi-card').getBoundingClientRect()
      const hit = [...document.querySelectorAll('button')].filter((b) => !b.closest('.multi-card, aside') && b.offsetParent).filter((b) => { const r = b.getBoundingClientRect(); return r.width > 0 && r.left < c.right && r.right > c.left && r.top < c.bottom && r.bottom > c.top })
      return [hit.map((b) => b.innerText || b.ariaLabel), c.left >= 0 && c.right <= 390 && c.top >= 0, c.bottom <= document.querySelector('aside').getBoundingClientRect().top + 1]
    })
    check(`390 ${name}: 小さな窓は重ならない`, await over(), [[], true, true])
    if (shots) await page.screenshot({ path: `${shots}/card-m-${name === '組' ? 1 : 3}.png` })
    await page.evaluate(() => document.activeElement?.blur())
    await page.waitForTimeout(700)
    await press(page, '.multi-card .size', '')
    check(`390 ${name}: 大きくしても重ならない・指の幅`, [await over(), await page.evaluate(() => [...document.querySelectorAll('.multi-card button')].every((b) => { const r = b.getBoundingClientRect(); return r.height >= 43.5 && r.width >= 43.5 }))], [[[], true, true], true])
    if (shots) await page.screenshot({ path: `${shots}/card-m-${name === '組' ? 2 : 4}.png` })
    check(`390 ${name}: console の誤り`, page.errors, [])
    await page.context().close()
  }
  await browser.close()
  console.log(failures.length ? `失敗 ${failures.length} 件` : '全部通った')
  process.exit(failures.length ? 1 : 0)
})()
