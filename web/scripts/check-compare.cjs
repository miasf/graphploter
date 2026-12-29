// 2 つの見方を並べて比べる（src/lib/compareView.ts・comparePane.ts・CompareBar.svelte）を、Chrome で実際に操作して確かめる。
//
//   node scripts/check-compare.cjs [--base http://localhost:5191] [--shots 絵を置く所] [--only 名前の一部]
//
// 見ること: ▾ のメニューから開く。閉じたときの絵が、開く前と 1 画素も違わない。右の窓が選んだ見方で写る（元の点を定義の式で写した所と比べる）。
// 左右の計算し直しが無い（計算担当は、覚えた点を写すだけ）。選んだ点は両方で光り、札は 1 つ。仕切り・保存・元に戻す。
// 幅 390・844×390・1300 で、式の一覧と右上の欄が動かない。開発サーバーは別に立てておく（画面が無ければ xvfb-run -a）。
const { chromium } = require('playwright-core')
const { writeFileSync } = require('node:fs')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const only = opt('--only', '')
const failures = []
const check = (name, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`}`)
}
const wait = (page, ms) => page.waitForTimeout(ms)

async function open(browser, size, touch) {
  const page = await (await browser.newContext({ viewport: size, ...(touch ? { hasTouch: true, isMobile: true } : {}) })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  // 計算担当の返事のうち、点から計算し直したものの数
  await page.addInitScript(() => {
    window.__made = 0
    window.__replies = 0
    const Own = window.Worker
    window.Worker = class extends Own {
      constructor(...a) {
        super(...a)
        this.addEventListener('message', (e) => {
          if (!e.data?.mesh) return
          window.__replies++
          if (!e.data.reprojected) window.__made++
        })
      }
    }
  })
  await page.goto(base + '/')
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await wait(page, 800)
  return page
}
/** 行を入れる（空の欄に 1 つずつ） */
async function rows(page, list) {
  await page.evaluate(async (list) => {
    for (const latex of list) {
      const boxes = [...document.querySelectorAll('math-field')]
      let f = boxes.find((b) => !b.value)
      if (!f) {
        document.querySelector('.add').click()
        await new Promise((r) => setTimeout(r, 200))
        f = [...document.querySelectorAll('math-field')].find((b) => !b.value)
      }
      f.value = latex
      f.dispatchEvent(new Event('input', { bubbles: true }))
      await new Promise((r) => setTimeout(r, 300))
    }
    document.activeElement?.blur?.()
  }, list)
  await settle(page)
}
const settle = async (page) => {
  let last = -1
  for (let k = 0; k < 40; k++) {
    await wait(page, 350)
    const now = await page.evaluate(() => window.__replies)
    if (now === last) break
    last = now
  }
  await wait(page, 500)
}
const menu = async (page, text) => {
  await page.click('.nd-menu .arrow')
  await page.locator('.nd-menu .menu button', { hasText: text }).first().click()
  await settle(page)
}
const choose = async (page, value) => {
  await page.selectOption('.bar > select', value)
  await settle(page)
}
/** 描いた絵そのもの（隠れた所も含む）の画素 */
const pixels = (page) => page.evaluate(() => { const v = window.__viewer; v.renderScene(true); return v.renderer.domElement.toDataURL('image/png') })
const shot = async (page, name) => { if (shots) await page.screenshot({ path: `${shots}/${name}.png` }) }
const places = (page) => page.evaluate(() => ['.panel', '.row', 'math-field', '.mode-toggle', '.nd-menu .arrow', '.nd-look', '.nd-turn', '.nd-share'].flatMap((s) => [...document.querySelectorAll(s)].map((e) => { const r = e.getBoundingClientRect(); return `${s} ${[r.left, r.top, r.width, r.height].map((v) => Math.round(v * 10) / 10).join()}` })))
/** 右の窓の所の、背景でない画素の割合 */
const inked = (page, k) => page.evaluate((k) => {
  const v = window.__viewer
  v.renderScene(true)
  const src = v.renderer.domElement
  const c = document.createElement('canvas')
  c.width = src.width; c.height = src.height
  const g = c.getContext('2d')
  g.drawImage(src, 0, 0)
  const s = src.width / v.canvasW
  const p = v.compare.layout.clip[k]
  const d = g.getImageData(p.x * s, p.y * s, p.w * s, p.h * s).data
  let n = 0
  for (let i = 0; i < d.length; i += 4) if (Math.abs(d[i] - 247) + Math.abs(d[i + 1] - 247) + Math.abs(d[i + 2] - 244) > 24) n++
  return n / (d.length / 4)
}, k)
const saved = (page) => page.evaluate(() => {
  for (let i = 0; i < localStorage.length; i++) { const t = localStorage.getItem(localStorage.key(i)); if (t?.includes('"compare"')) return JSON.parse(t).compare ?? JSON.parse(t).state?.compare ?? 'ある' }
  return null
})

const tests = {
  async 三次元(browser) {
    const page = await open(browser, { width: 1300, height: 860 })
    await rows(page, ['z=x^2-y^2', 'x^2+y^2+z^2=9', '\\left(3\\cos t,3\\sin t,\\frac{t}{2}\\right)', '\\left(1,2,3\\right)'])
    const [before, at] = [await pixels(page), await places(page)]
    const made = await page.evaluate(() => window.__made)
    await shot(page, '3d-0')
    await menu(page, '見方を比べる')
    check('3D: 右の選び', await page.evaluate(() => [...document.querySelectorAll('.bar > select option')].map((o) => o.value)), ['flat', 'top', 'front', 'side'])
    check('3D: 欄が動かない', await places(page), at)
    await shot(page, '3d-flat')
    for (const w of ['top', 'front', 'side']) {
      await choose(page, w)
      await shot(page, `3d-${w}`)
      const ink = [await inked(page, 0), await inked(page, 1)]
      check(`3D ${w}: 両方に図が出る`, ink.map((v) => v > 0.05), [true, true])
    }
    check('3D: 計算し直さない', await page.evaluate(() => window.__made), made)
    check('3D: 写しは作らない', await page.evaluate(() => [...window.__viewer.plots.keys()].filter((k) => k >= 2 ** 42).length), 0)
    check('3D: 止まっていれば描き続けない', await page.evaluate(async () => { const v = window.__viewer; let n = 0; const f = v.renderPanes.bind(v); v.renderPanes = () => { n++; f() }; await new Promise((r) => setTimeout(r, 700)); delete v.renderPanes; return n }), 0)
    // 仕切り
    await page.locator('.two button', { hasText: '仕切り' }).click()
    const g = await page.locator('.grip').boundingBox()
    await page.mouse.move(g.x + g.width / 2, g.y + 200)
    await page.mouse.down()
    for (const dx of [-60, -150, -240]) { await page.mouse.move(g.x + g.width / 2 + dx, g.y + 200); await wait(page, 60); check(`3D: 仕切りを ${dx} 動かす間、欄が動かない`, await places(page), at) }
    await page.mouse.up()
    await shot(page, '3d-wipe')
    await wait(page, 1200)
    const kept = await saved(page)
    check('3D: 保存に入る', [kept?.with, kept?.wipe, kept?.at > 0.1 && kept?.at < 0.4], ['side', true, true])
    // 右の窓で回す: 左と同じ視点が動く
    const eye = () => page.evaluate(() => window.__viewer.camera.position.toArray().map((v) => +v.toFixed(6)))
    await page.locator('.bar .close').click()
    await wait(page, 500)
    check('3D: 閉じた絵は、開く前と 1 画素も違わない', (await pixels(page)) === before, true)
    check('3D: 閉じても欄が動かない', await places(page), at)
    // もう一度開き、保存して開き直す
    await menu(page, '見方を比べる')
    await choose(page, 'top')
    const e0 = await eye()
    await page.mouse.move(1150, 300)
    await page.mouse.down({ button: 'left' })
    await page.mouse.move(1050, 340, { steps: 5 })
    await page.mouse.up()
    await wait(page, 900)
    check('3D: 右の窓のドラッグでも視点が動く', JSON.stringify(await eye()) !== JSON.stringify(e0), true)
    await wait(page, 1200)
    await page.reload()
    await page.waitForFunction(() => !!window.__viewer?.compare, null, { timeout: 60000 })
    check('3D: 開き直しても比べている', await page.evaluate(() => [window.__viewer.compare.spec.from, document.querySelector('.bar > select').value]), ['top', 'top'])
    await settle(page)
    // PNG
    const png = await page.evaluate(() => { const v = window.__viewer; const i = new Image(); return new Promise((r) => { i.onload = () => r([i.width, i.height, v.renderer.domElement.width, v.renderer.domElement.height]); i.src = v.picture() }) })
    check('3D: 画像は 2 枚並んだ大きさ', [png[0], png[1]], [png[2], png[3]])
    if (shots) writeFileSync(`${shots}/3d-picture.png`, Buffer.from((await page.evaluate(() => window.__viewer.picture())).split(',')[1], 'base64'))
    // 2D へ・3D へ
    await page.click('.mode-toggle')
    await settle(page)
    check('2D では 1 枚', await page.evaluate(() => [window.__viewer.compare, document.querySelector('.bar')]), [null, null])
    await page.click('.mode-toggle')
    await settle(page)
    check('3D に戻ると、また比べる', await page.evaluate(() => !!window.__viewer.compare), true)
    check('3D: console の誤り', page.errors, [])
    await page.context().close()
  },
  async 四次元(browser) {
    const page = await open(browser, { width: 1300, height: 860 })
    await rows(page, ['\\left(2\\cos u,2\\sin u,2\\cos v,2\\sin v\\right)', '\\left(1,2,-1,2\\right)', 'x^2+y^2+z^2+w^2=16'])
    await menu(page, '4D')
    // 世界を xw に 30° 回す
    const turn = async (deg) => {
      await page.evaluate((deg) => { const e = document.querySelector('.nd-turn input'); e.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true })); e.value = deg; e.dispatchEvent(new Event('input', { bubbles: true })) }, deg)
      await settle(page)
    }
    await turn(30)
    const [before, at] = [await pixels(page), await places(page)]
    await shot(page, '4d-0')
    const made = await page.evaluate(() => window.__made)
    await menu(page, '見方を比べる')
    check('4D: 初めは「透視なし」', await page.evaluate(() => document.querySelector('.bar > select').value), 'look')
    check('4D: 欄が動かない', await places(page), at)
    // 点 (1, 2, −1, 2) の像を、定義の式で求めて比べる
    const seen = () => page.evaluate(() => {
      const v = window.__viewer
      const out = { left: null, right: null }
      for (const [id, p] of v.plots) if (p.kind === 'curve' && p.dots.count === 1 && id % 2 ** 40 === id % 2 ** 42) out[id >= 2 ** 42 ? 'right' : 'left'] = p.dots.userData.pos.map((x) => +x.toFixed(4))
      return out
    })
    const image = (q, deg, dist) => { const a = (deg * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a); const x = c * q[0] - s * q[3], w = s * q[0] + c * q[3]; const m = dist ? 1 - w / dist : 1; return [x / m, q[1] / m, q[2] / m].map((v) => +v.toFixed(4)) }
    const D = 5 / (0.8 * 0.4)
    const q = [1, 2, -1, 2]
    check('4D 透視なし: 左は透視の像・右は落とした像', await seen(), { left: image(q, 30, D), right: image(q, 30, 0) })
    await shot(page, '4d-look')
    await choose(page, 'swap')
    check('4D 軸の入れ替え x⇄w', (await seen()).right, image([2, 2, -1, 1], 30, D))
    await shot(page, '4d-swap')
    await page.selectOption('.pair select >> nth=0', '1')
    await settle(page)
    check('4D 軸の入れ替え y⇄w', (await seen()).right, image([1, 2, -1, 2], 30, D))
    await choose(page, 'before')
    check('4D 前の回転（回す前）', (await seen()).right, image(q, 0, D))
    await turn(70)
    check('4D 回すと、右は回す前の 30°', await seen(), { left: image(q, 70, D), right: image(q, 30, D) })
    await shot(page, '4d-before')
    check('4D: 式を計算し直さない', await page.evaluate(() => window.__made), made)
    check('4D: 右の写しは行ごとに 1 つ', await page.evaluate(() => [...window.__viewer.plots.keys()].filter((k) => k >= 2 ** 42).length), 3)
    for (const k of [0, 1]) check(`4D: 窓 ${k} に図が出る`, (await inked(page, k)) > 0.05, true)
    // 行を隠す・色を替えると、両方で変わる
    const vis = () => page.evaluate(() => [...window.__viewer.plots].map(([id, p]) => [id >= 2 ** 42, (p.kind === 'curve' ? p.line : p.group).visible]).filter(([, v]) => !v).length)
    await page.locator('.dot, .swatch, .color-dot, [aria-label*="表示"]').first().click().catch(() => {})
    await wait(page, 400)
    check('4D: 行を隠すと、両方で消える', await vis(), 2)
    await page.locator('.dot, .swatch, .color-dot, [aria-label*="表示"]').first().click().catch(() => {})
    await wait(page, 400)
    // 元に戻す: 回転 → 前の回転の選び …
    await page.keyboard.press('Control+z')
    await settle(page)
    await page.locator('.bar .close').click()
    await wait(page, 500)
    check('4D: 写しが残らない', await page.evaluate(() => [[...window.__viewer.plots.keys()].some((k) => k >= 2 ** 42), window.__viewer.compare]), [false, null])
    await turn(30)
    check('4D: 閉じた絵は、開く前と 1 画素も違わない', (await pixels(page)) === before, true)
    check('4D: 閉じても欄が動かない', await places(page), at)
    check('4D: console の誤り', page.errors, [])
    await page.context().close()
  },
  async 小さい画面(browser) {
    for (const [name, size] of [['390', { width: 390, height: 844 }], ['844', { width: 844, height: 390 }]]) {
      const page = await open(browser, size, true)
      await rows(page, ['z=\\sin x\\cos y', '\\left(1,1,1,2\\right)'])
      await menu(page, '4D')
      const [before, at] = [await pixels(page), await places(page)]
      await menu(page, '見方を比べる')
      check(`${name}: 欄が動かない`, await places(page), at)
      check(`${name}: 帯が画面からはみ出さない`, await page.evaluate(() => { const r = document.querySelector('.bar').getBoundingClientRect(), v = document.querySelector('.viewer').getBoundingClientRect(); return [r.left >= 0, r.right <= innerWidth, r.top >= v.top, r.bottom <= v.bottom, document.documentElement.scrollWidth <= innerWidth] }), [true, true, true, true, true])
      check(`${name}: 分ける向き`, await page.evaluate(() => { const v = window.__viewer, r = document.querySelector('.viewer').getBoundingClientRect(); return v.compare.layout.stacked === r.height > r.width }), true)
      check(`${name}: 両方に図が出る`, [(await inked(page, 0)) > 0.02, (await inked(page, 1)) > 0.02], [true, true])
      await shot(page, `${name}-two`)
      await choose(page, 'swap')
      check(`${name}: 軸の欄が出てもはみ出さない`, await page.evaluate(() => { const b = document.querySelector('.bar'), r = b.getBoundingClientRect(); return [r.left >= 0, r.right <= innerWidth, b.scrollWidth <= b.clientWidth + 1] }), [true, true, true])
      await page.locator('.two button', { hasText: '仕切り' }).click()
      await wait(page, 300)
      const v = await page.locator('.edge').boundingBox()
      await page.locator('.grip').focus()
      for (let k = 0; k < 8; k++) await page.keyboard.press('ArrowLeft')
      await wait(page, 200)
      const u = await page.locator('.edge').boundingBox()
      check(`${name}: 仕切りがキーでも動く`, Math.abs(u.x - v.x) + Math.abs(u.y - v.y) > 20, true)
      check(`${name}: 仕切りを動かしても欄が動かない`, await places(page), at)
      await shot(page, `${name}-wipe`)
      await page.locator('.bar .close').click()
      await wait(page, 500)
      check(`${name}: 閉じた絵は、開く前と 1 画素も違わない`, (await pixels(page)) === before, true)
      check(`${name}: console の誤り`, page.errors, [])
      await page.context().close()
    }
  },
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false })
  for (const [name, run] of Object.entries(tests)) {
    if (only && !name.includes(only)) continue
    try { await run(browser) } catch (e) { failures.push(name); console.log(`NG  ${name}: ${e.stack.slice(0, 800)}`) }
  }
  await browser.close()
  console.log(failures.length ? `\n${failures.length} 個の不合格: ${failures.join(' / ')}` : '\nすべて成功')
  process.exit(failures.length ? 1 : 0)
})()
