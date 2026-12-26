// 回転した図の、画面でしか確かめられない所を、手元の Chrome で実際に操作して確かめる。
//
//   node scripts/check-rotation.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 表示範囲を変えた後も光線（GPU）の箱が表示範囲と同じ・軸からわずかに外れた段差の立体の面に点々が出ない・
// メッシュでも範囲の端で切れた立体が閉じている（ふたがある）・4 次元の点が回した先に出る。
// 開発サーバー（vite）は別に立てておく。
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
async function open(browser, query = '') {
  const page = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  await page.goto(`${base}/${query}`, { timeout: 120000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}
const type = (page, latex) =>
  page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
/** 行の文と図が 1.2 秒変わらなくなるまで */
async function calm(page) {
  for (let same = 0, last = '', n = 0; same < 4 && n < 200; n++) {
    const now = await page.evaluate(() => {
      const v = window.__viewer
      return JSON.stringify([
        [...document.querySelectorAll('aside li.item')].map((e) => e.innerText.replace(/\d+ ms/, '')),
        [...v.gpu3d].map(([k, g]) => [k, g.ready || '組み立て中', g.deciding, g.ray.uPA.value.map((a) => a.toArray())]),
        [...v.plots].map(([k, q]) => [k, (q.group ?? q.line)?.children.map((c) => c.geometry?.attributes?.position?.count)]),
      ])
    })
    same = now === last && !now.includes('計算中') && !now.includes('組み立て中') ? same + 1 : 0
    last = now
    await page.waitForTimeout(300)
  }
}
async function settings(page, category) {
  if (!(await page.locator('.settings-card').count())) await page.evaluate(() => [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === '設定').click())
  await page.waitForSelector('.settings-card', { state: 'attached' })
  await page.evaluate(() => document.querySelector('.settings-card .back')?.click())
  await page.waitForSelector('.settings-card .cat', { state: 'attached' })
  await page.evaluate((c) => [...document.querySelectorAll('.settings-card .cat')].find((b) => b.querySelector('.cat-label').textContent.trim() === c).click(), category)
  await page.waitForTimeout(200)
}
/** 数の欄に書く。focus の知らせが来てから */
async function put(page, label, value) {
  const set = (v) =>
    page.evaluate(([l, v]) => {
      const f = [...document.querySelectorAll('.settings-card math-field')].find((f) => f.getAttribute('aria-label') === l)
      if (v === null) return f.focus()
      for (const x of ['', v]) { f.value = x; f.dispatchEvent(new InputEvent('input', { bubbles: true })) }
    }, [label, v])
  await set(null)
  await page.waitForTimeout(150)
  await set(String(value))
  await page.waitForTimeout(60)
  await page.evaluate(() => document.activeElement?.blur())
  await page.waitForTimeout(60)
}
/** 表示範囲を [-h, h] に（狭める向きなので、どの順でも逆転しない） */
async function range(page, h) {
  await settings(page, '表示範囲')
  await page.waitForSelector('.settings-card .ranges', { state: 'attached' })
  const labels = await page.evaluate(() => [...document.querySelectorAll('.settings-card .ranges math-field')].map((f) => f.getAttribute('aria-label')))
  for (let k = 0; k < 6; k++) await put(page, labels[k], k % 2 ? h : -h)
}
async function turn(page, plane, degrees) {
  await settings(page, '回転')
  await page.waitForSelector('.rotation', { state: 'attached' })
  await page.evaluate(() => { for (const c of document.querySelectorAll('.settings-card .member input')) if (!c.checked) c.click() })
  await put(page, `${plane} 平面の回転角（度）`, degrees)
}
const close = (page) => page.evaluate(() => document.querySelector('.settings-card .close')?.click())
/** 行の描き方（⚙ の「描画の方法」） */
async function method(page, mode) {
  await page.evaluate(() => document.querySelector('aside li.item button[aria-label="式の設定"]').click())
  await page.locator(`aside li.item option[value="${mode}"]`).first().waitFor({ state: 'attached', timeout: 20000 })
  await page.evaluate((m) => { const s = document.querySelector(`aside li.item option[value="${m}"]`).closest('select'); s.value = m; s.dispatchEvent(new Event('change', { bubbles: true })) }, mode)
  await page.waitForTimeout(300)
  await page.evaluate(() => document.querySelector('aside li.item button[aria-label="式の設定"]').click())
}
/** 空間の点のまわり 24 × 24 画素の、いちばん多い色（各成分 ±6）の割合 */
async function flatness(page, point) {
  const at = await page.evaluate((q) => {
    const v = window.__viewer
    const p = v.camera.position.clone().set(...q).applyMatrix4(v.root.matrixWorld).project(v.camera)
    const r = v.renderer.domElement.getBoundingClientRect()
    return [r.left + ((p.x + 1) / 2) * r.width, r.top + ((1 - p.y) / 2) * r.height]
  }, point)
  const png = (await page.screenshot({ clip: { x: at[0] - 12, y: at[1] - 12, width: 24, height: 24 } })).toString('base64')
  return page.evaluate(async (b) => {
    const img = new Image()
    img.src = 'data:image/png;base64,' + b
    await img.decode()
    const c = Object.assign(document.createElement('canvas'), { width: img.width, height: img.height }).getContext('2d')
    c.drawImage(img, 0, 0)
    const d = c.getImageData(0, 0, img.width, img.height).data
    let best = 0
    for (let i = 0; i < d.length; i += 4 * 29) {
      let n = 0
      for (let j = 0; j < d.length; j += 4) if ([0, 1, 2].every((k) => Math.abs(d[i + k] - d[j + k]) <= 6)) n++
      best = Math.max(best, n)
    }
    return +(best / (d.length / 4)).toFixed(3)
  }, png)
}
const boxOf = (page) => page.evaluate(() => { const v = window.__viewer; const g = [...v.gpu3d.values()][0]; return g?.ready ? [g.ray.uBoxLo.value.toArray(), g.ray.uBoxHi.value.toArray(), [v.domain.xmin, v.domain.ymin, v.domain.zmin], [v.domain.xmax, v.domain.ymax, v.domain.zmax]] : null })
const near = (a, b, e) => a.length === b.length && a.every((v, k) => Math.abs(v - b[k]) <= e)

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=40,40'] })
  try {
    {
      const page = await open(browser)
      await type(page, '\\lfloor x\\rfloor+\\lfloor y\\rfloor+\\lfloor z\\rfloor=1')
      await calm(page)
      await method(page, 'gpu')
      await calm(page)
      await range(page, 2)
      await calm(page)
      const b = await boxOf(page)
      check('表示範囲を変えると、光線の箱も同じ範囲になる', !!b && near(b[0], b[2], 0.02) && near(b[1], b[3], 0.02), b)
      await turn(page, 'xy', 89.99)
      await calm(page)
      await close(page)
      // 範囲を狭めても視点はそのままなので、図が画面いっぱいになるように戻す
      await page.evaluate(() => document.querySelector('button[aria-label="視点を最初の位置に戻す"]').click())
      await page.waitForTimeout(2000)
      if (shots) await page.screenshot({ path: `${shots}/rotation-gpu.png` })
      // 立方体 0 ≤ x < 1, 0 ≤ y < 1, 1 ≤ z < 2 を回した先の、手前を向く 2 面（y' = 0 と x' = 0）の真ん中
      for (const p of [[-0.5, 0, 1.5], [0, 0.5, 1.5]]) {
        const f = await flatness(page, p)
        check(`89.99° の面に点々が無い（${p}）`, f > 0.9, f)
      }
      check('ページの誤りなし（GPU）', page.errors.length === 0, page.errors)
      await page.context().close()
    }
    {
      const page = await open(browser, '?gpu3d=0')
      await type(page, '\\lfloor x\\rfloor+\\lfloor y\\rfloor+\\lfloor z\\rfloor=1')
      await calm(page)
      await range(page, 1.7)
      await turn(page, 'xy', 30)
      await calm(page)
      const caps = await page.evaluate(() => { const q = [...window.__viewer.plots.values()][0]; const a = q.cap?.geometry.attributes.position; if (!a) return null; const on = [0, 0, 0]; for (let i = 0; i < a.count; i++) [a.getX(i), a.getY(i), a.getZ(i)].forEach((v, k) => { if (Math.abs(Math.abs(v) - 1.7) < 2e-3) on[k]++ }); return on })
      check('メッシュでも、範囲の端で切れた立体にふたがある', !!caps && caps.every((n) => n > 2), caps)
      await close(page)
      if (shots) await page.screenshot({ path: `${shots}/rotation-mesh.png` })
      check('ページの誤りなし（メッシュ）', page.errors.length === 0, page.errors)
      await page.context().close()
    }
    {
      const page = await open(browser)
      await settings(page, '次元')
      await page.evaluate(() => document.querySelector('[aria-label="次元を増やす"]').click())
      await type(page, '(x,y,z,w)=(2,1,0,0)')
      await calm(page)
      await turn(page, 'xy', 90)
      await calm(page)
      const at = await page.evaluate(() => { const out = []; for (const q of window.__viewer.plots.values()) (q.group ?? q.line)?.traverse((c) => { const a = c.geometry?.attributes?.instanceStart; if (a) out.push([a.getX(0), a.getY(0), a.getZ(0)]) }); return out })
      check('4 次元の点が、回した先 (-1, 2, 0) に出る', at.length === 1 && near(at[0], [-1, 2, 0], 1e-4), at)
      await turn(page, 'xw', 90)
      await calm(page)
      const row = await page.evaluate(() => document.querySelector('aside li.item').innerText)
      check('断面から外れたら、そう言う', row.includes('この断面には解がありません'), row)
      check('ページの誤りなし（点）', page.errors.length === 0, page.errors)
      await page.context().close()
    }
  } finally {
    await browser.close()
  }
  console.log(failures.length ? `NG ${failures.length} 件` : '全部通った')
  process.exitCode = failures.length ? 1 : 0
})()
