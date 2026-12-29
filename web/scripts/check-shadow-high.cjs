// 5 次元以上の行の、射影と断面の札（src/lib/hiddenSets.ts・ShadowCard.svelte・PairPane.svelte）を、手元の Chrome で実際に操作して確かめる。
//
//   node scripts/check-shadow-high.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 全部つぶす影の大きさ・つぶす座標の選び・影の点の上の組・断面の表・2 座標ずつ（1 点が全部で光る）。どの見方でも位置が動かない。幅 390。
// 開発サーバー（vite）は別に立てておく。4 次元は check-shadow-card.cjs。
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
/** 式を打って、dims 次元にする */
async function type(page, latex, dims) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(150)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  const up = page.locator('aside button', { hasText: `次元を ${dims} にする` })
  await up.first().waitFor({ timeout: 60000 })
  await up.first().evaluate((b) => b.click())
  await page.waitForSelector('.shadow-open', { state: 'attached', timeout: 60000 })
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
const ready = (page) => page.waitForFunction(() => document.querySelector('.shadow-card') && ![...document.querySelectorAll('.shadow-card .over')].some((e) => e.innerText.includes('計算中')), null, { timeout: 60000 })
const pick = async (page, x, y) => {
  const box = await page.locator('.shadow-card canvas').first().boundingBox()
  await page.mouse.click(box.x + box.width * x, box.y + box.height * y)
  await page.waitForTimeout(500)
  await ready(page)
}
const titles = (page) => page.evaluate(() => [...document.querySelectorAll('.shadow-card .title')].map((e) => e.innerText))


const view = async (page, v) => {
  await page.locator('.shadow-card select[aria-label="見方"]').selectOption(v)
  await page.waitForTimeout(500)
  await done(page)
}
/** 札の中の図が全部届き、絵が 1.5 秒変わらなくなるまで待つ */
const done = async (page) => {
  for (let same = 0, last = '', k = 0; same < 3 && k < 80; k++) {
    const now = await page.evaluate(() => [...document.querySelectorAll('.shadow-card canvas')].map((c) => { const d = c.toDataURL(); let h = 0; for (let i = 0; i < d.length; i++) h = (h * 31 + d.charCodeAt(i)) | 0; return h }).join())
    same = now === last ? same + 1 : 0
    last = now
    await page.waitForTimeout(500)
  }
}
const chips = (page) => page.evaluate(() => [...document.querySelectorAll('.shadow-card button.coord')].map((b) => b.innerText.replace(/\s+/g, ' ')))
const over = (page) => text(page, '.shadow-card .over')
const lit = (page) => page.evaluate(() => [...document.querySelectorAll('.shadow-card .pairs canvas')].map((c) => { const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data; let n = 0; for (let i = 0; i < d.length; i += 4) if (d[i] === 232 && d[i + 1] === 113 && d[i + 2] === 10) n++; return n > 20 }))
const covers = (page) => page.evaluate(() => { const c = document.querySelector('.shadow-card').getBoundingClientRect(); return [...document.querySelectorAll('button')].filter((b) => !b.closest('.shadow-card, aside') && b.offsetParent).filter((b) => { const r = b.getBoundingClientRect(); return r.width > 0 && r.left < c.right && r.right > c.left && r.top < c.bottom && r.bottom > c.top }).map((b) => b.innerText || b.ariaLabel) })

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=40,40'] })
  {
    // 計算エンジンの影の大きさ（札と同じ依頼で）: 開発サーバーのモジュールを直接呼ぶ
    const page = await open(browser)
    const radius = await page.evaluate(async () => {
      const [P, S] = await Promise.all(['plotClient', 'shadowSection'].map((m) => import(`${location.origin}/src/lib/${m}.ts`)))
      const size = async (source, dims, ks, range) => {
        const n = Math.max(5, dims)
        const base = { requestId: 0, itemId: 5, source, domain: { xmin: -3, xmax: 3, ymin: -3, ymax: 3, zmin: -3, zmax: 3 }, resolution: 48, implicitResolution: 28, ranges: {}, params: {}, stacks: {}, cut: null, complexMode: 'off', hidden: null, complexCoords: false, flags: 1,
          space: { dims, axes: [0, 1, 2], slice: Array(dims).fill(0), ranges: Array(dims).fill(null), samples: 24, rotation: Array((n * (n - 1)) / 2).fill(0), center: Array(n).fill(0), perspective: 0 } }
        const res = await P.requestSlicePane(S.shadowRequest(base, { h: 3, axes: [0, 1, 2], rotation: base.space.rotation, cut: null, placed: false, range, slot: ks.length, squash: ks.map((k) => ({ k, range })) }))
        if (!res.ok) return res.error
        const p = S.shapeOf(res.mesh).points
        let r = 0
        for (let k = 0; k < p.length; k += 3) r = Math.max(r, Math.hypot(p[k], p[k + 1], p[k + 2]))
        return r
      }
      const six = 'x^(2)+y^(2)+z^(2)+w^(2)+w_2^(2)+w_3^(2)=4'
      const off = 'x^(2)+y^(2)+z^(2)+(w-1)^(2)+(w_2-1)^(2)=1'
      return [await size(six, 6, [3, 4, 5], [-2.2, 2.2]), await size(off, 5, [3, 4], [-0.1, 2.1]), await size(off, 5, [3], [-0.1, 2.1])]
    })
    check('6 次元の球の影は半径 2・ずれた球は 1・w₂ = 0 に止めると 0', radius.map((r) => Math.round(r * 20) / 20), [2, 1, 0])
    if (failures.length) console.log('   ', radius)
    await page.context().close()
  }
  {
    const page = await open(browser)
    await type(page, 'x^2+y^2+z^2+\\left(w-1\\right)^2+\\left(w_2-1\\right)^2=1', 5)
    const at = await places(page)
    await press(page, '.shadow-open', '', 1500)
    await done(page)
    check('5 次元: 開いても一覧の位置は同じ', await places(page), at)
    check('つぶす座標の一覧と文', [await chips(page), await titles(page)], [['w つぶす', 'w₂ つぶす'], ['射影: w・w₂ の方向に沿って\n標本 1 座標 25 段', '断面: w = 0\nw₂ = 0']])
    const card = await inCard(page)
    await pick(page, 0.5, 0.5)
    check('影の点の上は、組の全体', /^\(w, w₂\) は曲線。例 \([−\d.]+, [−\d.]+\) w₂ = 0 なら w = 1 （1 点・縁で重なる） およそ w: 0 〜 2、w₂: 0 〜 2$/.test(await over(page)) || (await over(page)), true)
    const example = (await text(page, '.shadow-card .value')).match(/[−\d.]+/g).map((v) => Number(v.replace('−', '-')))
    // 押した所は影の真ん中の近く（x² + y² + z² は小さい）
    check('例の点は図形の上', Math.abs((example[0] - 1) ** 2 + (example[1] - 1) ** 2 - 1) < 0.05, true)
    check('押しても札の中の位置は同じ', await inCard(page), card)
    if (shots) await page.screenshot({ path: `${shots}/high-cut.png` })
    await press(page, '.shadow-card button.coord', 'w₂ つぶす')
    await done(page)
    check('w₂ を止めると、別の図（空に近い）', [await chips(page), (await titles(page))[0], await inCard(page)], [['w つぶす', 'w₂ = 0'], '射影: w の方向に沿って\nw₂ = 0', card])
    await press(page, '.shadow-card button.coord', 'w₂ = 0')
    await done(page)

    await view(page, 'table')
    check('断面の表: 位置と枚数', [await inCard(page), await page.locator('.shadow-card .grid canvas').count(), await page.evaluate(() => [...document.querySelectorAll('.shadow-card .grid > span:not(.side)')].map((e) => e.innerText))], [card, 25, ['0.4', '0.7', '1', '1.3', '1.6']])
    if (shots) await page.screenshot({ path: `${shots}/high-table.png` })
    await page.locator('.shadow-card .grid button').nth(1).click()
    await page.waitForTimeout(2500)
    check('表の図を押すと、本体もその 2 つの値で切る', [(await text(page, '.shadow-open')).slice(0, 20), (await titles(page))[1], (await places(page)).map((v) => v[0])], ['断面 w = 0.7, w₂ = 1.6', '断面: w = 0.7\nw₂ = 1.6', at.map((v) => v[0])])
    await page.locator('.shadow-card select[aria-label="切る値の座標"]').selectOption({ label: 'w₂' })
    await page.evaluate(() => { const r = document.querySelector('.shadow-card input[type=range]'); r.value = '1'; r.dispatchEvent(new Event('input', { bubbles: true })) })
    await page.waitForTimeout(1500)
    check('切る値のつまみで w₂ を動かす', await text(page, '.shadow-open'), '断面 w = 0.7, w₂ = 1')
    await pick(page, 0.5, 0.5)
    await view(page, 'pairs')
    check('2 座標ずつ: 位置・3 枚とも点が光る', [await inCard(page), await lit(page)], [card, [true, true, true]])
    await view(page, 'turn')
    check('回す: 位置', await inCard(page), card)
    await press(page, '.shadow-card .play', '', 2500)
    await press(page, '.shadow-card .play', '', 500)
    await done(page)
    await view(page, 'many')
    check('並べる: 位置と枚数', [await inCard(page), await page.locator('.shadow-card .frame').count()], [card, 8])
    await press(page, '.shadow-card .close', '')
    check('閉じても一覧の位置は同じ・console の誤り', [(await places(page)).map((v) => v[0]), page.errors], [at.map((v) => v[0]), []])
    await page.context().close()
  }
  {
    // 媒介変数の曲線: 1 点を選ぶと、3 枚で同じ点が光る（|（x, y）| = |（z, w）| = |（w₂, w₃）| = 1）
    const page = await open(browser)
    await type(page, '\\left(\\cos t,\\sin t,\\cos2t,\\sin2t,\\cos3t,\\sin3t\\right)', 6)
    await press(page, '.shadow-open', '', 1500)
    await done(page)
    const card = await inCard(page)
    await view(page, 'pairs')
    check('曲線: 選ぶ前は光らない・位置', [await lit(page), await inCard(page)], [[false, false, false], card])
    const b = await page.locator('.shadow-card .pairs canvas').first().boundingBox()
    // (x, y) = (0, 1) → t = π/2
    await page.mouse.click(b.x + b.width / 2, b.y + b.height * 0.1)
    await page.waitForTimeout(500)
    const spot = (await over(page)).split('=')[1].match(/[−\d.]+/g).map((v) => Number(v.replace('−', '-')))
    check('曲線: 選んだ点の全部の座標', [spot.map((v) => Math.round(v * 5) / 5 || 0), await lit(page)], [[0, 1, -1, 0, 0, -1], [true, true, true]])
    if (shots) await page.screenshot({ path: `${shots}/high-pairs.png` })
    check('曲線: console の誤り', page.errors, [])
    await page.context().close()
  }
  {
    const page = await open(browser)
    await type(page, '\\left\\{\\left(1,2,3,1,2,0\\right),\\left(0,1,0,-1,2,1\\right)\\right\\}', 6)
    await press(page, '.shadow-open', '', 1500)
    await view(page, 'pairs')
    const b = await page.locator('.shadow-card .pairs canvas').first().boundingBox()
    for (const [u, v] of [[0.3, 0.7], [0.4, 0.6], [0.3, 0.5], [0.5, 0.5], [0.4, 0.7]]) if (!(await over(page)).includes('=')) { await page.mouse.click(b.x + b.width * u, b.y + b.height * v); await page.waitForTimeout(300) }
    check('点の集合: 選んだ点の全部の座標', /= \((1, 2, 3, 1, 2, 0|0, 1, 0, −1, 2, 1)\)$/.test(await over(page)) || (await over(page)), true)
    check('点の集合: console の誤り', page.errors, [])
    await page.context().close()
  }
  {
    const page = await open(browser, true)
    await type(page, 'x^2+y^2+z^2+w^2+w_2^2+w_3^2=4', 6)
    const at = await places(page)
    await press(page, '.shadow-open', '', 1500)
    await done(page)
    check('390: 開いても一覧の位置は同じ・重ならない', [await places(page), await covers(page)], [at, []])
    await press(page, '.shadow-card .size', '')
    const card = await inCard(page)
    for (const v of ['cut', 'table', 'pairs', 'turn', 'many']) {
      await view(page, v)
      check(`390: ${v}`, [await inCard(page), await covers(page), await page.evaluate(() => [...document.querySelectorAll('.shadow-card .panes')].every((b) => b.scrollWidth <= b.clientWidth + 1))], [card, [], true])
      if (shots) await page.screenshot({ path: `${shots}/high-m-${v}.png` })
    }
    check('390: console の誤り', page.errors, [])
    await page.context().close()
  }
  await browser.close()
  console.log(failures.length ? `失敗 ${failures.length} 件` : '全部通った')
  process.exit(failures.length ? 1 : 0)
})()
