// 4 次元の不等式の影・媒介変数 3 つの図形の断面・図が空のときの文・格子の点を、手元の Chrome で実際に操作して確かめる。
//
//   node scripts/check-shadow-regions.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 次元が足りない行の「次元を 4 にする」。次元の設定で w を「範囲」にすると、不等式も等式と同じ操作で影になる。
// ⚙「描き方」の「断面」。空の図の説明。開発サーバーは別に立てておく。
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

/** 説明が出て、計算中でなくなるまで待つ */
const calm = async (page) => {
  for (let same = 0, last = ''; same < 3; ) {
    await page.waitForTimeout(500)
    const now = await page.evaluate(() => document.querySelector('aside').innerText)
    same = now === last && !now.includes('計算中') ? same + 1 : 0
    last = now
  }
}
const type = async (page, latex) => {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(150)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  await calm(page)
}
/** 式の行の文（見えない写しは除く） */
const row = (page, k) =>
  page.evaluate((k) => {
    const li = [...document.querySelectorAll('aside li.item')].filter((e) => e.querySelector('math-field')?.value)[k]
    if (!li) return ''
    const copy = li.cloneNode(true)
    copy.querySelectorAll('.kind-ghost').forEach((g) => g.remove())
    return (copy.textContent || '').replace(/\s+/g, ' ').trim()
  }, k)
const raise = async (page) => {
  const up = page.locator('aside button', { hasText: '次元を 4 にする' }).first()
  await up.waitFor({ timeout: 20000 })
  await up.evaluate((b) => b.click())
  await calm(page)
}
/** 右上の ⚙ → 次元 */
const dims = async (page) => {
  await page.evaluate(() => [...document.querySelectorAll('button')].find((b) => /^設定/.test(b.ariaLabel ?? '') || b.title.startsWith('設定'))?.click())
  await page.locator('button.cat', { hasText: '次元' }).first().click({ timeout: 10000 })
}
/** 描いた面の頂点の箱と、頂点の半径の範囲 */
const box = (page) =>
  page.evaluate(() => {
    let [lo, hi, near, count] = [[9, 9, 9], [-9, -9, -9], 9, 0]
    const add = (o) => {
      const at = o.isMesh && o.visible ? o.geometry?.attributes?.position : null
      if (!at) return
      const used = o.geometry.index ? new Set(o.geometry.index.array) : null
      for (let k = 0; k < at.count; k++) {
        if (used && !used.has(k)) continue
        const q = [at.getX(k), at.getY(k), at.getZ(k)]
        q.forEach((v, a) => ((lo[a] = Math.min(lo[a], v)), (hi[a] = Math.max(hi[a], v))))
        near = Math.min(near, Math.hypot(...q))
        count++
      }
    }
    for (const [, p] of window.__viewer.plots) for (const k of Object.keys(p)) if (p[k]?.isObject3D) p[k].traverse(add)
    return { lo, hi, near, count }
  })
const shot = async (page, name) => shots && (await page.screenshot({ path: `${shots}/${name}.png` }))

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=2000,50'] })
  const open = async (size = { width: 1280, height: 860 }) => {
    const page = await (await browser.newContext({ viewport: size })).newPage()
    page.errors = []
    page.on('pageerror', (e) => page.errors.push(e.message))
    page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
    await page.goto(base + '/')
    await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
    await page.waitForTimeout(800)
    return page
  }

  for (const [name, latex, reach, near] of [
    ['球', 'x^2+y^2+z^2+w^2\\le1', 1, 0.95],
    ['正十六胞体', '\\left|x\\right|+\\left|y\\right|+\\left|z\\right|+\\left|w\\right|\\le2', 2, 1.1],
  ]) {
    const page = await open()
    await type(page, latex)
    check(`${name}: 次元 3 では偽と言わない`, !(await row(page, 0)).includes('偽'), await row(page, 0))
    await raise(page)
    await dims(page)
    await page.locator('select[aria-label="w の表示"]').first().selectOption('-2')
    await calm(page)
    const [text, b] = [await row(page, 0), await box(page)]
    check(`${name}: w を範囲にした影`, text.includes('範囲で重ねた影') && text.includes('不等式の領域'), text)
    check(`${name}: 影の大きさ ${reach}`, [0, 1, 2].every((a) => Math.abs(b.hi[a] - reach) < 0.03 && Math.abs(b.lo[a] + reach) < 0.03), b)
    // 面は外側の 1 枚だけ（中が抜けていれば、内側の壁の頂点がある）
    check(`${name}: 中の抜けた所が無い`, b.near > near, b)
    check(`${name}: 誤りなし`, page.errors.length === 0, page.errors)
    await shot(page, `shadow-${name}`)
    await page.close()
  }

  {
    const page = await open()
    await type(page, '\\left(\\cos u\\cos v,\\cos u\\sin v,\\sin u\\cos t,\\sin u\\sin t\\right)')
    if (await page.locator('aside button', { hasText: '次元を 4 にする' }).count()) await raise(page)
    let select = page.locator('select[aria-label="媒介変数が3つ以上の図形の描き方"]')
    if (!(await select.count())) {
      await page.evaluate(() => [...document.querySelectorAll('aside li.item button')].find((b) => /設定|⚙/.test(b.ariaLabel + b.title + b.textContent))?.click())
      await page.waitForTimeout(500)
      select = page.locator('select[aria-label="媒介変数が3つ以上の図形の描き方"]')
    }
    const place = () => select.first().evaluate((e) => Math.round(e.getBoundingClientRect().top))
    const before = await place()
    await select.first().selectOption('section')
    await calm(page)
    const [text, b] = [await row(page, 0), await box(page)]
    check('断面: 面で描く', text.includes('w の断面') && b.count > 1000, [text, b])
    check('断面: 半径 1 の球面', b.near > 0.99 && Math.abs(b.hi[0] - 1) < 0.01, b)
    check('断面: 選んでも欄が動かない', (await place()) === before, [before, await place()])
    check('断面: 誤りなし', page.errors.length === 0, page.errors)
    await shot(page, 'section')
    await page.close()
  }

  {
    const page = await open()
    for (const [latex, want] of [
      ['x^2+y^2+z^2=-1', '空（成り立つ点が 1 つもありません）'],
      ['x+y+z\\ge100', '表示範囲の外にあります'],
    ]) {
      await type(page, latex)
      const k = (await page.evaluate(() => [...document.querySelectorAll('aside li.item')].filter((e) => e.querySelector('math-field')?.value).length)) - 1
      const text = await row(page, k)
      check(`空の図: ${latex}`, text.includes(want) && !text.includes('0 個の三角形'), text)
    }
    await shot(page, 'empty')
    check('空の図: 誤りなし', page.errors.length === 0, page.errors)
    await page.close()
  }

  {
    const page = await open()
    await type(page, 'G=\\mathbb{Z}\\left[i\\right]')
    await type(page, '\\left\\{z\\in G\\mid\\left|z\\right|\\le2\\right\\}')
    const text = await row(page, 1)
    check('格子の点', /有限集合|点 13 個/.test(text), text)
    await shot(page, 'lattice')
    check('格子の点: 誤りなし', page.errors.length === 0, page.errors)
    await page.close()
  }
  await browser.close()
  console.log(failures.length ? `NG ${failures.length} 個` : '全部 ok')
  process.exit(failures.length ? 1 : 0)
})()
