// 定義域に描いた線の像（src/lib/lineImage.ts）と、射影の奥行きの向き（src/lib/ndMix.ts）を、Chrome で操作して確かめる。
//
//   node scripts/check-line-image.cjs [--base http://localhost:5191] [--shots 絵を置く所] [--only pc|phone|depth]
//
// 見ること: 指・マウスで線を描くと、同じ色の像が全部の図に出る。元に戻す・やり直す・線を消す・開き直しで残る。表示範囲を動かしても線は同じ。
// スライダーを動かすと像が変わり、下の行・札のボタンの位置は変わらない（前後の位置の数を出す）。幅 1300 と 390×844。
// 奥行きの向き: 図の頂点が、手計算の倍率で動く。もとの射影に戻る。右上の欄の位置は変わらない。
// 開発サーバーは別に立てておく（画面の無い機械では xvfb-run -a）
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const only = opt('--only', '')
const failures = []
const check = (name, ok, got) => {
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    結果: ${JSON.stringify(got)}`}`)
}
const run = async (name, f) => { if (only && only !== name) return; try { await f() } catch (e) { check(name, false, e.message.slice(0, 600)) } }
async function fresh(browser, width, height) {
  const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 2, ...(width < 500 ? { hasTouch: true, isMobile: true } : {}) })
  const page = await context.newPage()
  page.setDefaultTimeout(8000)
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/', { timeout: 120000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}
const shot = (page, name) => shots && page.screenshot({ path: `${shots}/${name}.png` })
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(1200)
}
async function sample(page, text) {
  const ok = await page.evaluate(async (text) => {
    const find = () => [...document.querySelectorAll('button')].find((b) => b.textContent.includes(text))
    for (let i = 0; i < 12 && !find(); i++) {
      for (const b of document.querySelectorAll('button[aria-expanded="false"], summary')) if (/サンプル|幾何と位相|複素解析|等角写像|4 次元の図形の射影と断面/.test(b.textContent)) b.click()
      await new Promise((r) => setTimeout(r, 300))
    }
    find()?.click()
    return !!find()
  }, text)
  if (!ok) throw new Error(`サンプルが見つからない: ${text}`)
  await page.waitForTimeout(3500)
}
/** 札の図ごとの、色 color に近い画素の数（canvas の中を数える） */
const inked = (page, color) => page.evaluate((color) => {
  const want = [1, 3, 5].map((k) => parseInt(color.slice(k, k + 2), 16))
  return [...document.querySelectorAll('.line-card canvas')].map((c) => {
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
    let n = 0
    for (let i = 0; i < d.length; i += 4) if (want.every((v, k) => Math.abs(d[i + k] - v) < 24)) n++
    return n
  })
}, color)
/** 札の図の中身の指紋 */
const prints = (page) => page.evaluate(() => [...document.querySelectorAll('.line-card canvas')].map((c) => {
  const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data
  let h = 0
  for (let i = 0; i < d.length; i += 4) h = (Math.imul(h, 31) + d[i] * 65536 + d[i + 1] * 256 + d[i + 2]) | 0
  return h
}))
const boxes = (page, selector) => page.evaluate((s) => [...document.querySelectorAll(s)].map((e) => { const r = e.getBoundingClientRect(); return [r.x, r.y, r.width, r.height].map((v) => +v.toFixed(1)).join() }), selector)
const rowTops = (page) => page.evaluate(() => [...document.querySelectorAll('li[data-item-id]')].map((e) => +e.getBoundingClientRect().top.toFixed(1)))
const slideRow = (page, v) => page.evaluate((v) => {
  const i = document.querySelector('li[data-item-id] input[type="range"]')
  i.value = String(v)
  i.dispatchEvent(new Event('input', { bubbles: true }))
}, v)
/** 定義域の図の中の割合 (a, b)（左上が 0）を順に通る線を描く */
async function draw(page, points, steps = 12) {
  const b = await page.locator('.line-card canvas.domain').boundingBox()
  const at = points.map(([x, y]) => [b.x + b.width * x, b.y + b.height * y])
  if (await page.evaluate(() => matchMedia('(pointer: coarse)').matches)) {
    // 指: CDP の touch（ページには touch 由来のポインターとして届く）
    const cdp = await page.context().newCDPSession(page)
    const send = (type, p) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: p ? [{ x: p[0], y: p[1] }] : [] })
    await send('touchStart', at[0])
    for (let k = 1; k < at.length; k++) for (let s = 1; s <= steps; s++) await send('touchMove', at[k].map((v, d) => at[k - 1][d] + ((v - at[k - 1][d]) * s) / steps))
    await send('touchEnd')
  } else {
    await page.mouse.move(...at[0])
    await page.mouse.down()
    for (const p of at.slice(1)) await page.mouse.move(...p, { steps })
    await page.mouse.up()
  }
  await page.waitForTimeout(500)
}
/** 計算エンジンの準備ができて、像が出るまで（説明に最後の点の値が出る） */
const counted = async (page) => {
  await page.waitForFunction(() => document.querySelector('.line-card .said')?.textContent.includes('↦'), null, { timeout: 40000 })
  await page.waitForTimeout(800)
}
const cardButton = (page, name) => page.locator('.line-card').getByRole('button', { name, exact: true })
const strokesOf = (page) => page.evaluate(() => {
  for (const k of Object.keys(localStorage)) {
    try {
      const rows = JSON.parse(localStorage[k])?.items
      const lines = rows?.find((r) => r.lines)?.lines
      if (rows) return lines?.strokes ?? []
    } catch { /* ほかの鍵 */ }
  }
  return null
})
const [RED, BLUE] = ['#c74440', '#2d70b3']

async function openCard(page, k) {
  const row = page.locator('li[data-item-id]').nth(k)
  await row.locator('button[aria-label*="設定"], button[title*="設定"], button.gear').first().click()
  await page.waitForTimeout(500)
  const link = page.locator('.lines-open')
  for (const tab of await page.locator('[role="tab"]').all()) {
    if (await link.count()) break
    if ((await tab.isVisible()) && (await tab.isEnabled())) await tab.click()
    await page.waitForTimeout(200)
  }
  const before = await boxes(page, '.lines-open')
  await link.click()
  await page.waitForTimeout(700)
  const after = await boxes(page, '.lines-open')
  check('開いても、押したボタンの位置は同じ', before[0].split(',').slice(0, 2).join() === after[0].split(',').slice(0, 2).join(), [before, after])
  const back = page.getByRole('button', { name: /式一覧/ })
  if (await back.count()) await back.first().click()
  await page.waitForTimeout(400)
}

async function lines(browser, width, height, name) {
  const page = await fresh(browser, width, height)
  await type(page, 'a=1')
  await type(page, String.raw`f\left(z\right)=\left(z^2,\frac{a}{z}\right)`)
  await type(page, 'y=x')
  await openCard(page, 1)
  const card = (await boxes(page, '.line-card'))[0].split(',').map(Number)
  check(`${name} 札が画面に収まる`, card[0] >= 0 && card[1] >= 0 && card[0] + card[2] <= width && card[1] + card[3] <= height, card)
  const covered = await page.evaluate(() => [...document.querySelectorAll('.line-card button, .line-card canvas')].filter((e) => {
    const r = e.getBoundingClientRect()
    return ![[0.5, 0.5], [0.1, 0.15], [0.9, 0.15], [0.9, 0.85]].every(([a, b]) => e.contains(document.elementFromPoint(r.x + r.width * a, r.y + r.height * b)))
  }).map((e) => e.getAttribute('aria-label') ?? e.textContent))
  check(`${name} 札のボタンと図が、ほかの欄に隠れない`, covered.length === 0, covered)
  check(`${name} 図は定義域と 2 つの成分`, (await page.locator('.line-card canvas').count()) === 3, null)
  const parts = '.line-card canvas, .line-card button, .line-card p'
  const [b0, r0] = [await boxes(page, parts), await rowTops(page)]

  await draw(page, [[0.6, 0.35], [0.85, 0.35]])
  let ink = await inked(page, RED)
  check(`${name} 線 1 本: 定義域と全部の像に赤`, ink.length === 3 && ink.every((n) => n > 60), ink)
  await draw(page, [[0.2, 0.7], [0.8, 0.8]])
  ink = await inked(page, BLUE)
  check(`${name} 2 本目は青`, ink.every((n) => n > 60), ink)
  console.log(`    説明: ${(await page.locator('.line-card .said').allTextContents()).join(' / ')}`)
  await shot(page, `${name}-2`)
  check(`${name} 描いても札の中の位置は同じ`, JSON.stringify(await boxes(page, parts)) === JSON.stringify(b0), null)

  // スライダー: 1/z の側だけ変わる。下の行の位置は同じ
  const [p0, t0] = [await prints(page), await rowTops(page)]
  const tops = []
  for (const v of [0.4, -0.7, 3, -4, 2]) {
    await slideRow(page, v)
    await page.waitForTimeout(350)
    tops.push(await rowTops(page))
  }
  const p1 = await prints(page)
  check(`${name} スライダーで変わるのは a/z の図だけ`, p0[0] === p1[0] && p0[1] === p1[1] && p0[2] !== p1[2], [p0, p1])
  check(`${name} スライダーで下の行が動かない`, tops.every((t) => JSON.stringify(t) === JSON.stringify(t0)), [t0, tops])
  check(`${name} 札の中の位置も動かない`, JSON.stringify(await boxes(page, parts)) === JSON.stringify(b0), null)
  console.log(`    行の上端: 描く前 ${r0}、描いた後 ${t0}、スライダー 5 回の後 ${tops.at(-1)}`)

  // 元に戻す・やり直す・線を消す・全部消す
  await page.waitForTimeout(1500)
  await cardButton(page, '線を消す').click()
  const b = await page.locator('.line-card canvas.domain').boundingBox()
  const tap = async (x, y) => (width < 500 ? page.touchscreen.tap(b.x + b.width * x, b.y + b.height * y) : page.mouse.click(b.x + b.width * x, b.y + b.height * y))
  await tap(0.7, 0.35)
  await page.waitForTimeout(500)
  check(`${name} 押した線（赤）だけ消える`, (await inked(page, RED))[0] < 60 && (await inked(page, BLUE))[0] > 60, [await inked(page, RED), await inked(page, BLUE)])
  await page.waitForTimeout(1200)
  await cardButton(page, '元に戻す').click()
  await page.waitForTimeout(900)
  check(`${name} 元に戻す`, (await inked(page, RED)).every((n) => n > 60), await inked(page, RED))
  await cardButton(page, 'やり直す').click()
  await page.waitForTimeout(900)
  check(`${name} やり直す`, (await inked(page, RED))[0] < 60, await inked(page, RED))
  await cardButton(page, '元に戻す').click()
  await page.waitForTimeout(900)
  await cardButton(page, '描く').click()

  await draw(page, [[0.3, 0.3], [0.7, 0.7]])

  // 表示範囲を動かしても、線の座標は同じ
  await page.waitForTimeout(1500)
  const s0 = await strokesOf(page)
  await page.evaluate(() => { const v = window.__viewer; v.setFlatView?.({ x0: -20, x1: 20, y0: -20, y1: 20 }, true) })
  await page.waitForTimeout(1500)
  const s1 = await strokesOf(page)
  check(`${name} 3 本を覚えている`, s0?.length === 3, s0?.length)
  check(`${name} 表示範囲を動かしても同じ線`, JSON.stringify(s0) === JSON.stringify(s1), null)
  // 開き直し
  await page.reload()
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(3000)
  await counted(page)
  check(`${name} 開き直しても、札と線がある`, (await page.locator('.line-card').count()) === 1 && (await inked(page, BLUE)).every((n) => n > 5), await inked(page, BLUE).catch(() => null))
  await cardButton(page, '全部消す').click()
  await page.waitForTimeout(500)
  check(`${name} 全部消す`, (await inked(page, BLUE)).every((n) => n < 5), await inked(page, BLUE))
  // サンプルの青い線分は、0 をちょうど通る: c/z の像は切れ、説明が出る
  await sample(page, '定義域の曲線の像（ℂ から ℂ² への写像')
  await counted(page)
  const said = await page.locator('.line-card .note').textContent()
  check(`${name} 0 を通ると、切った所があると言う`, said.includes('切っています'), said)
  await shot(page, `${name}-sample`)
  check(`${name} console の誤り 0`, page.errors.length === 0, page.errors)
  await page.context().close()
}

const vertices = (page) => page.evaluate(() => {
  const v = window.__viewer
  const out = []
  v.scene.traverse((o) => {
    const p = o.geometry?.getAttribute?.('instanceStart') ?? o.geometry?.getAttribute?.('position')
    const c = o.material?.color
    if (!p || !c || !o.visible) return
    let far = 0
    for (let i = 0; i < p.count; i++) if (Number.isFinite(p.getX(i))) far = Math.max(far, Math.hypot(p.getX(i), p.getY(i)))
    out.push([`#${c.getHexString()}`, +far.toFixed(5), p.count])
  })
  return out
})
async function depth(browser, width, height, name) {
  const page = await fresh(browser, width, height)
  await sample(page, '射影の奥行きの向きと 2 つの円の像')
  const bars = '.nd-menu .arrow, .nd-look:not(.nd-mix), .nd-look:not(.nd-mix) button, .nd-look select, .nd-look input, .nd-look output'
  const text = () => page.locator('.nd-mix b').textContent()
  // 円の像の半径（原点からの最大の距離）を、頂点から。half = 2 なので 1/D = 0.8·0.4/2 = 0.16
  const radii = async () => {
    const all = await vertices(page)
    // 点の玉などの、半径がちょうど 1 の部品は、曲線の半径が 1 でないときは数えない
    const of = (c) => all.filter((o) => o[0] === c && o[2] > 20).map((o) => o[1]).find((v) => v !== 1) ?? 1
    return [of(RED), of(BLUE)]
  }
  const want = (deg) => { const a = (deg * Math.PI) / 180; return [1 / (1 - 0.16 * Math.cos(a)), 1 / (1 - 0.16 * Math.sin(a))] }
  const near = (a, b) => a.every((v, k) => Math.abs(v / b[k] - 1) < 2e-3)
  const scale = await page.evaluate(() => { const v = window.__viewer; const p = v.toWorld(v.camera.position.clone().set(1, 0, 0)); const o = v.toWorld(v.camera.position.clone().set(0, 0, 0)); return Math.hypot(p.x - o.x, p.y - o.y, p.z - o.z) })
  const raw = await radii()
  console.log(`    縮尺 ${scale}、頂点 ${raw}`)
  check(`${name} 20° の式`, (await text()).includes('0.94w + 0.342w₂'), await text())
  const unit = raw[0] / want(20)[0]
  check(`${name} 20° の 2 つの半径の比`, Math.abs(raw[1] / raw[0] - want(20)[1] / want(20)[0]) < 2e-3, [raw, want(20)])
  const select = page.locator('.nd-turn select')
  await select.selectOption('m4')
  await page.waitForTimeout(400)
  const b0 = await boxes(page, bars)
  const r0 = await rowTops(page)
  for (const deg of [0, 45, 90, -90, 180]) {
    await page.locator('.nd-turn input').evaluate((i, v) => { i.value = String(v); i.dispatchEvent(new Event('input', { bubbles: true })) }, deg)
    await page.waitForTimeout(900)
    const r = (await radii()).map((v) => v / unit)
    check(`${name} ${deg}°: 半径 ${want(deg).map((v) => v.toFixed(4))}`, near(r, want(deg)), r)
    if (deg === 45) await shot(page, `${name}-45`)
  }
  check(`${name} 右上の欄の位置は同じ`, JSON.stringify(await boxes(page, bars)) === JSON.stringify(b0), [b0, await boxes(page, bars)])
  const r1 = await rowTops(page)
  check(`${name} 式の行の位置は同じ`, JSON.stringify(r0) === JSON.stringify(r1), [r0, r1])
  const mix = (await boxes(page, '.nd-mix'))[0].split(',').map(Number)
  check(`${name} 式の欄が画面に収まる`, mix[0] >= 0 && mix[0] + mix[2] <= width, mix)
  // スライダー
  const t0 = await rowTops(page)
  await slideRow(page, 1.7)
  await page.waitForTimeout(700)
  const t1 = await rowTops(page)
  check(`${name} スライダーで下の行が動かない`, JSON.stringify(t0) === JSON.stringify(t1), [t0, t1])
  console.log(`    行の上端: 前 ${t0}、後 ${t1}。右上の欄: ${b0.slice(0, 3).join(' / ')}`)
  await slideRow(page, 1)
  await page.getByRole('button', { name: 'もとの射影', exact: true }).click()
  await page.waitForTimeout(900)
  const back = (await radii()).map((v) => v / unit)
  check(`${name} もとの射影（奥行き w だけ）`, near(back, want(0)), back)
  // 座標を保つ見方から選んで、戻すと、座標を保つ見方
  await page.getByRole('radio', { name: '座標を保つ' }).click()
  await page.waitForTimeout(700)
  check(`${name} 奥行き無しでは、どちらも 1`, near((await radii()).map((v) => v / unit), [1, 1]), await radii())
  await page.locator('.nd-turn input').evaluate((i) => { i.value = '90'; i.dispatchEvent(new Event('input', { bubbles: true })) })
  await page.waitForTimeout(900)
  check(`${name} 向きを選ぶと透視`, near((await radii()).map((v) => v / unit), want(90)), await radii())
  await page.getByRole('button', { name: 'もとの射影', exact: true }).click()
  await page.waitForTimeout(900)
  check(`${name} 戻すと、奥行き無し`, near((await radii()).map((v) => v / unit), [1, 1]) && (await page.getByRole('radio', { name: '座標を保つ' }).getAttribute('aria-checked')) === 'true', await radii())
  check(`${name} console の誤り 0`, page.errors.length === 0, page.errors)
  await page.context().close()
}

;(async () => {
  // 画素を読むと、GPU で描いていたキャンバスが CPU の描き方に変わり、文字の縁の色が少し変わる。初めから CPU で描いて、前後を比べる
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--no-sandbox', '--disable-accelerated-2d-canvas'] })
  await run('pc', () => lines(browser, 1300, 860, 'pc'))
  await run('phone', () => lines(browser, 390, 844, 'phone'))
  await run('depth', () => depth(browser, 1300, 860, 'depth'))
  await run('depth-phone', () => depth(browser, 390, 844, 'depth-phone'))
  await browser.close()
  console.log(failures.length ? `\n${failures.length} 個が落ちた: ${failures.join('、')}` : '\nすべて合格')
  process.exit(failures.length ? 1 : 0)
})()
