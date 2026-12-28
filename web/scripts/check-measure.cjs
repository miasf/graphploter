// ［計測］（遠近感を全部外す見方）の確かめ: 辺の長さ・元に戻る・長押しで覗く・読み直し・ボタンの位置
// 使い方: node scripts/check-measure.cjs --base http://localhost:5185
const { chromium } = require('playwright-core')
const at = process.argv.indexOf('--base')
const base = at > 0 ? process.argv[at + 1] : 'http://localhost:5185'
let failed = 0
const check = (name, ok, got = '') => {
  if (!ok) failed++
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${got === '' ? '' : `  ${got}`}`)
}
/** 箱の縦の 4 辺の、画面での長さの差（画素） */
const spread = (page) => page.evaluate(() => {
  const v = window.__viewer
  const V = v.camera.position.constructor
  const px = (x, y, z) => { const q = v.toWorld(new V(x, y, z)).project(v.camera); return [(q.x * v.viewW) / 2, (q.y * v.viewH) / 2] }
  v.camera.updateMatrixWorld(true)
  const d = v.domain
  const L = []
  for (const x of [d.xmin, d.xmax]) for (const y of [d.ymin, d.ymax]) { const a = px(x, y, d.zmin), b = px(x, y, d.zmax); L.push(Math.hypot(a[0] - b[0], a[1] - b[1])) }
  return Math.max(...L) - Math.min(...L)
})
const type = (page, latex) => page.evaluate((l) => { const m = [...document.querySelectorAll('math-field')].reverse().find((f) => f.value === ''); m.value = l; m.dispatchEvent(new InputEvent('input', { bubbles: true })) }, latex)
const box = async (page) => { const b = await page.locator('.nd-look .measure').boundingBox(); return [b.x, b.y, b.width].map((v) => v.toFixed(1)).join() }
const dims = async (page, label) => { await page.click('.nd-menu .arrow'); await page.locator('.nd-menu [role=menuitemradio]', { hasText: label }).first().click(); await page.waitForTimeout(1200) }
const pressed = (page) => page.evaluate(() => ({ m: document.querySelector('.nd-look .measure')?.getAttribute('aria-pressed') ?? null, r: [...document.querySelectorAll('.nd-look [role=radio]')].filter((b) => b.getAttribute('aria-checked') === 'true').map((b) => b.textContent).join() }))

;(async () => {
  const b = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=40,40'] })
  for (const [name, w, h] of [['PC', 1400, 860], ['スマホの幅', 390, 780]]) {
    const ctx = await b.newContext({ viewport: { width: w, height: h } })
    const page = await ctx.newPage()
    const open = async () => { await page.goto(base, { waitUntil: 'domcontentloaded' }); await page.waitForFunction(() => !!window.__viewer?.domain, null, { timeout: 30000 }); await page.waitForTimeout(800) }
    await open()
    await type(page, '(\\cos u,\\sin u,\\cos v,\\sin v)')
    await page.waitForTimeout(1500)
    const deep = await spread(page)
    check(`${name} 3D: はじめは遠近感あり`, deep > 5, deep.toFixed(2))
    await page.click('.nd-menu .arrow')
    await page.locator('[role=menuitemcheckbox]').click()
    await page.waitForTimeout(400)
    check(`${name} 3D: 計測では、奥の辺も手前の辺も同じ長さ（1 画素未満）`, (await spread(page)) < 1, (await spread(page)).toFixed(3))
    await page.locator('.nd-look .measure').click()
    await page.waitForTimeout(400)
    check(`${name} 3D: 戻すと、元の遠近感`, Math.abs((await spread(page)) - deep) < 0.01, (await spread(page)).toFixed(2))

    await dims(page, '4D')
    const place = await box(page)
    check(`${name} 4D: はじめは透視`, (await pressed(page)).r === '透視' && (await pressed(page)).m === 'false')
    const before = await spread(page)
    await page.locator('.nd-look .measure').click()
    await page.waitForTimeout(800)
    const on = await pressed(page)
    check(`${name} 4D: 計測だけが選ばれている`, on.m === 'true' && on.r === '', JSON.stringify(on))
    check(`${name} 4D: 平行投影`, (await spread(page)) < 1, (await spread(page)).toFixed(3))
    check(`${name} 4D: ボタンの位置が動かない`, (await box(page)) === place, `${place} → ${await box(page)}`)
    // 長押し: 押している間だけ元の見方、離すと計測のまま
    await page.locator('.nd-look .measure').hover()
    await page.mouse.down()
    await page.waitForTimeout(900)
    check(`${name} 4D: 長押しの間は元の見方`, Math.abs((await spread(page)) - before) < 0.01, (await spread(page)).toFixed(2))
    await page.mouse.up()
    await page.waitForTimeout(500)
    check(`${name} 4D: 離すと計測に戻る`, (await spread(page)) < 1 && (await pressed(page)).m === 'true')
    await page.waitForTimeout(1500)
    await open()
    check(`${name} 4D: 読み直しても計測のまま`, (await pressed(page)).m === 'true' && (await spread(page)) < 1)
    await page.locator('.nd-look .measure').click()
    await page.waitForTimeout(600)
    const back = await pressed(page)
    // 開いたときのカメラの引きは、その時の見方の外枠に合わせる（計測では外枠が広がらない）ので、長さそのものは比べない
    const strength = await page.evaluate(() => window.__viewer.perspective)
    check(`${name} 4D: 計測を終えると、透視と強さが元のまま`, back.r === '透視' && Math.abs(strength - 0.41) < 1e-9, `${strength}`)
    await page.locator('.nd-look .measure').click()
    await page.locator('.nd-look [role=radio]', { hasText: '座標を保つ' }).click()
    await page.waitForTimeout(500)
    const keep = await pressed(page)
    check(`${name} 4D: 計測の間にほかを選ぶと、そちらに替わる`, keep.m === 'false' && keep.r === '座標を保つ', JSON.stringify(keep))
    await ctx.close()
  }
  await b.close()
  console.log(failed ? `${failed} 件 NG` : '全部 ok')
  process.exit(failed ? 1 : 0)
})()
