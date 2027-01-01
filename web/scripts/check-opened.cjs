// 足した番号を開く行（src/lib/views/OpenTerms.svelte・OpenedSettings.svelte、計算エンジンは core/src/views/opened.rs）を、Chrome で実際に操作して確かめる。
//
//   node scripts/check-opened.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// ボタンを押す前後で欄とボタンの位置が動かないこと・升と棒を押すと成分と番号が替わること・⚙ の見方・スライダーで行の高さが揺れないこと・
// 元に戻す・読み直した後も同じであることを見る。画面の無い所では xvfb-run -a を前に付ける。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const failures = []
const check = (name, ok, more = '') => {
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `  ${JSON.stringify(more)}`}`)
}
const R = String.raw

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false })
  const errors = []
  const start = async (size, more = {}) => {
    const page = await (await browser.newContext({ viewport: size, deviceScaleFactor: 1, ...more })).newPage()
    page.on('pageerror', (e) => errors.push(e.message))
    page.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 300)))
    await page.goto(base + '/')
    await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
    await page.waitForTimeout(2000)
    const toggle = page.locator('button.mode-toggle').first()
    if ((await toggle.innerText()).trim() !== '2D') await toggle.click()
    await page.waitForTimeout(1200)
    return page
  }
  const type = async (page, latex) => {
    await page.evaluate((l) => {
      const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
      mf.value = l
      mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
    }, latex)
    await page.waitForTimeout(400)
    await page.locator('button.add', { hasText: '式を追加' }).click()
    await page.waitForTimeout(400)
  }
  /** k 番目（0 から）の行。空の欄は数えない（式を足す間に、間に残ることがある） */
  const row = (page, k) => page.locator('aside li.item:not(:has(math-field.blank))').nth(k)
  const mark = (page) => page.evaluate(() => document.querySelectorAll('aside li.item').forEach((li) => { const f = li.querySelector('math-field'); f?.classList.toggle('blank', f.value === '') }))
  /** 行の文。落ち着く（0.5 秒変わらない）まで待つ */
  const text = async (page, k) => {
    let last = ''
    await mark(page)
    for (let n = 0; n < 80; n++) {
      await page.waitForTimeout(250)
      const now = await row(page, k).evaluate((li) => {
        const c = li.cloneNode(true)
        c.querySelectorAll('.kind-ghost, .ghost').forEach((g) => g.remove())
        return c.textContent.replace(/\s+/g, ' ')
      })
      if (now === last && n > 2 && !now.includes('計算中')) return now
      last = now
    }
    return last
  }
  const box = (l) => l.evaluate((e) => { const r = e.getBoundingClientRect(); return [r.x, r.y, r.width, r.height].map(Math.round) })
  const shot = (page, name) => (shots ? page.screenshot({ path: `${shots}/${name}.png` }) : null)
  /** 開いた図の、答えの升（左から x・上から y）を押す */
  const tap = async (page, x, y) => {
    const at = await page.evaluate(([x, y]) => {
      const v = window.__viewer
      const cells = [...v.scenes.views.values()].map((s) => s.scene.cells).find(Boolean)
      if (!cells) return null
      const [x0, x1, y0, y1] = cells.rect
      const p = v.camera.position.clone().set(x0 + ((x1 - x0) * (x + 0.5)) / cells.w, y1 - ((y1 - y0) * (y + 0.5)) / cells.h, 0)
      const s = v.toWorld(p).project(v.flatCamera ?? v.camera)
      const r = v.renderer.domElement.getBoundingClientRect()
      return [r.x + ((s.x + 1) / 2) * r.width, r.y + ((1 - s.y) / 2) * r.height]
    }, [x, y])
    if (at) await page.mouse.click(at[0], at[1])
    await page.waitForTimeout(500)
    return at
  }
  const labels = (page) => page.evaluate(() => [...window.__viewer.scenes.views.values()].flatMap((s) => s.scene.labels.map((l) => l.text)))
  const settings = (page, k) => row(page, k).locator('button.settings-icon').click()
  const closeSettings = async (page) => {
    await page.keyboard.press('Escape')
    await page.waitForTimeout(400)
  }

  // 1. 行列の積
  let page = await start({ width: 1200, height: 800 })
  for (const l of [R`A=\begin{pmatrix}1&2\\3&4\end{pmatrix}`, R`B=\begin{pmatrix}5&6\\7&8\end{pmatrix}`, R`C_{ij}=\sum_kA_{ik}B_{kj}`]) await type(page, l)
  await text(page, 2)
  await shot(page, '0-typed')
  const button = row(page, 2).locator('button', { hasText: '番号ごとに開く' })
  const field = row(page, 2).locator('math-field').first()
  const before = [await box(button), await box(field)]
  await shot(page, '1-before')
  await button.click()
  let t = await text(page, 2)
  check('開くと、項と答え', t.includes(' = 5 + 14 = 19'), t)
  check('ボタンと式の欄は動かない', JSON.stringify([await box(button), await box(field)]) === JSON.stringify(before), [before, await box(button), await box(field)])
  await shot(page, '2-open')
  const hit = await tap(page, 4, 3)
  t = await text(page, 2)
  check('答えの升を押すと、その成分', t.includes(' = 6 + 16 = 22'), { hit, t })
  await shot(page, '3-cell')

  // 2. ⚙: k を止める
  await settings(page, 2)
  await page.waitForTimeout(400)
  await shot(page, '4-settings')
  const range = page.locator('input[aria-label^="k を止める"]')
  await range.evaluate((e) => { e.value = '1'; e.dispatchEvent(new Event('input', { bubbles: true })) })
  await page.waitForTimeout(700)
  await shot(page, '5-layer')
  await closeSettings(page)
  t = await text(page, 2)
  check('k = 1 だけの 1 枚', t.includes('k = 1 だけの 1 枚: C₁₁ = 5、C₁₂ = 6、C₂₁ = 15、C₂₂ = 18'), t)

  // 3. 読み直しても同じ・閉じると元の図
  await page.waitForTimeout(800)
  await page.reload()
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  t = await text(page, 2)
  check('読み直しても開いたまま', t.includes('k = 1 だけの 1 枚'), t)
  await button.click()
  t = await text(page, 2)
  check('閉じると、元の図', !t.includes('ごとの項') && t.includes('番号ごとに開く'), t)
  await page.keyboard.press('Control+z')
  t = await text(page, 2)
  check('元に戻すと、また開く', t.includes('k = 1 だけの 1 枚'), t)

  // 4. 道の図: 見方を替える・スライダーで高さが揺れない
  page = await start({ width: 1200, height: 800 })
  for (const l of ['n=3', R`P=\left(\frac1n,1-\frac1n\right)`, R`Q=\begin{pmatrix}\frac12&\frac12\\\frac14&\frac34\end{pmatrix}`, R`\max_kP_kQ_{kj}`]) await type(page, l)
  await text(page, 3)
  await row(page, 3).locator('button', { hasText: '番号ごとに開く' }).click()
  t = await text(page, 3)
  check('同点の両方を言う', t.includes('決めた番号は k = 1 と k = 2（同点）'), t)
  await shot(page, '6-paths')
  await settings(page, 3)
  const way = page.locator('select[aria-label="足し方と掛け方"]')
  const place = await box(way)
  for (const [k, want] of [['cheap', '5/6'], ['reach', '真'], ['count', '2'], ['chance', '1/3']]) {
    await way.selectOption(k)
    await page.waitForTimeout(700)
    await shot(page, `7-${k}`)
    const told = await labels(page)
    check(`見方 ${k}`, told.some((l) => l.endsWith(`= ${want}`)), told)
    check(`見方の欄は動かない（${k}）`, JSON.stringify(await box(way)) === JSON.stringify(place), [place, await box(way)])
  }
  await closeSettings(page)
  await page.waitForTimeout(500)
  const slider = row(page, 0).locator('input[type=range]').first()
  const heights = new Set()
  for (const v of [1, 2, 3, 4, 5, 6]) {
    await slider.evaluate((e, v) => { e.value = String(v); e.dispatchEvent(new Event('input', { bubbles: true })) }, v)
    await page.waitForTimeout(400)
    heights.add((await box(row(page, 3)))[3])
  }
  check('スライダーを動かす間、行の高さは縮まない', [...heights].every((h, k, a) => k === 0 || h >= a[k - 1]) && heights.size <= 2, [...heights])

  // 5. 幅 390
  page = await start({ width: 390, height: 844 }, { hasTouch: true, isMobile: true })
  for (const l of [R`A=\begin{pmatrix}1&2\\3&4\end{pmatrix}`, R`A^2`]) await type(page, l)
  await text(page, 1)
  await row(page, 1).locator('button', { hasText: '番号ごとに開く' }).scrollIntoViewIfNeeded()
  await row(page, 1).locator('button', { hasText: '番号ごとに開く' }).click()
  t = await text(page, 1)
  check('幅 390', t.includes('(AA)₁₁ = 1 + 6 = 7'), t)
  check('はみ出さない', await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), '')
  await shot(page, '8-mobile')

  check('console の誤り', errors.length === 0, errors)
  await browser.close()
  if (failures.length) {
    console.log(`${failures.length} 件失敗: ${failures.join('・')}`)
    process.exitCode = 1
  }
})()
