// 5 次元からの 2 段の透視と、押した点の札の「段ごとの像と倍率」（src/lib/ndStages.ts）を、Chrome で操作して確かめる。
//
//   node scripts/check-nd-stages.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: サンプルの 2 点が 45° で 1 点に重なり、札に途中の像と倍率が出る。30° では離れる。
// 点・線・媒介変数の面・陰関数の断面の頂点が、定義の式 1/(1 − u/D₁ − w/D₂) で写した所にあり、軸の目盛りとも合う。
// 右上の欄の位置が、2 段目・強さを選ぶ前後で動かない（幅 1300・390）。元に戻す。開発サーバーは別に立てておく（画面の無い機械では xvfb-run -a）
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
const run = async (name, f) => { try { await f() } catch (e) { check(name, false, e.message.slice(0, 500)) } }
async function fresh(browser, width, height) {
  const context = await browser.newContext({ viewport: { width, height }, ...(width < 500 ? { hasTouch: true, isMobile: true } : {}) })
  await context.addInitScript(() => localStorage.setItem('graphploter.pick3d', '1'))
  const page = await context.newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/', { timeout: 120000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}
const shot = (page, name) => shots && page.screenshot({ path: `${shots}/${name}.png` })
async function sample(page, text) {
  const ok = await page.evaluate(async (text) => {
    const find = () => [...document.querySelectorAll('button')].find((b) => b.textContent.includes(text))
    for (let i = 0; i < 12 && !find(); i++) {
      for (const b of document.querySelectorAll('button[aria-expanded="false"], summary')) if (/サンプル|幾何と位相|4 次元の図形の射影と断面/.test(b.textContent)) b.click()
      await new Promise((r) => setTimeout(r, 400))
    }
    find()?.click()
    return !!find()
  }, text)
  if (!ok) throw new Error(`サンプルが見つからない: ${text}`)
  await page.waitForTimeout(5000)
}
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(1500)
}
const select = async (page, v) => { await page.locator('.nd-turn select').selectOption(v); await page.waitForTimeout(700) }
const slide = async (page, v) => {
  await page.locator('.nd-turn input').evaluate((i, v) => { i.value = String(v); i.dispatchEvent(new Event('input', { bubbles: true })) }, v)
  await page.waitForTimeout(1800)
}
const place = (page) => page.evaluate(() => Object.fromEntries([...document.querySelectorAll('.nd-menu .arrow, .nd-look, .nd-look button, .nd-look select, .nd-look input, .nd-look output, .nd-share li')].map((e, k) => {
  const r = e.getBoundingClientRect()
  return [`${k} ${e.tagName}`, [r.x, r.y, r.width, r.height].map((v) => +v.toFixed(2)).join()]
})))
async function press(page, p) {
  const at = await page.evaluate((p) => {
    const v = window.__viewer
    const q = v.toScreen(v.toWorld(v.camera.position.clone().set(...p)))
    const r = v.renderer.domElement.getBoundingClientRect()
    return [r.left + q.x, r.top + q.y]
  }, p)
  await page.mouse.click(...at)
  await page.waitForTimeout(1500)
}
const card = (page) => page.evaluate(() => {
  const e = document.querySelector('.pick-label .origins')
  if (!e || e.closest('.pick-label').hidden) return null
  const b = e.closest('.pick-label').getBoundingClientRect()
  const s = e.querySelector('.nd-stages')
  return { head: e.querySelector('p').textContent, stages: s && Object.fromEntries([...s.querySelectorAll('dt')].map((d) => [d.textContent, d.nextElementSibling.querySelector('b').textContent])), more: s && [...s.querySelectorAll('small')].map((x) => x.textContent), choose: s && [...s.querySelectorAll('option')].map((o) => o.textContent), box: [b.left, b.top, b.right, b.bottom].map(Math.round) }
})
/** 描いてある図の頂点（行の順。世界の座標に戻したもの）と、軸の目盛り */
const drawn = (page) => page.evaluate(() => {
  const v = window.__viewer
  const back = v.root.matrixWorld.clone().invert()
  const V = v.camera.position.clone()
  const rows = [...v.plots].map(([, p]) => {
    const out = []
    const seen = new Set()
    const M = v.root.matrixWorld.clone()
    const visit = (o) => {
      if (!o || typeof o !== 'object' || seen.has(o)) return
      seen.add(o)
      const g = o.geometry
      if (o.isInstancedMesh && o.geometry) {
        // 点の印: 1 つずつの場所
        for (let k = 0; k < o.count; k++) { o.getMatrixAt(k, M); out.push(V.setFromMatrixPosition(M).applyMatrix4(o.matrixWorld).applyMatrix4(back).toArray()) }
      } else if (g && o.matrixWorld) {
        for (const a of [g.attributes.instanceStart, g.attributes.instanceEnd].filter(Boolean).concat(g.attributes.instanceStart ? [] : g.attributes.position ? [g.attributes.position] : [])) {
          const used = g.index ? new Set(g.index.array) : null
          for (let k = 0; k < a.count; k++) if (!used || used.has(k)) out.push(V.set(a.getX(k), a.getY(k), a.getZ(k)).applyMatrix4(o.matrixWorld).applyMatrix4(back).toArray())
        }
      }
      for (const c of o.children ?? []) visit(c)
    }
    for (const o of Object.values(p)) if (Array.isArray(o)) o.forEach(visit)
    else visit(o)
    return out.filter((q) => q.every(Number.isFinite))
  })
  return { rows, ticks: v.ndFrame.axes.map((a) => ({ name: a.name, ticks: a.ticks.map((t) => [Number(t.text.replace('−', '-')), t.at]) })) }
})
/** 定義の式で: xw を deg 度回し、奥行き w（距離 d1）・w₂（距離 d2）の 2 段で写す */
const D = 12.5
const image = (deg, d1, d2) => (p) => {
  const [s, c] = [Math.sin((deg * Math.PI) / 180), Math.cos((deg * Math.PI) / 180)]
  const [x, u] = [c * p[0] - s * p[3], s * p[0] + c * p[3]]
  const first = 1 / (1 - u / d1)
  const second = 1 / (1 - (p[4] * first) / d2)
  return [x, p[1], p[2]].map((v) => v * first * second)
}
const far = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2])
const nearest = (rows, q) => Math.min(...rows.flat().map((p) => far(p, q)))

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false })
  for (const [name, width, height] of [['幅 1300', 1300, 860], ['幅 390', 390, 844]]) {
    await run(name, async () => {
      const page = await fresh(browser, width, height)
      await sample(page, '2 段の透視投影で重なる 2 点')
      await shot(page, `${width}-sample`)
      const wide = width > 500
      const bad = await page.evaluate(() => [...document.querySelectorAll('aside .error, aside [role=alert]')].map((e) => e.textContent.trim()).filter(Boolean).concat(/はここでは使えません|の値がありません|が決まっていません/.test(document.querySelector('aside').textContent) ? ['使えない変数'] : []))
      check(`${name}: サンプルの行に誤りが無い`, bad.length === 0, bad)
      if (wide) {
        await press(page, [0, 1, 0.5])
        const c = await card(page)
        await shot(page, 'card')
        check('45° では 2 点が重なる', /^重なっている元の点(を)? 2 つ/.test(c?.head), c)
        check('途中の像と倍率', c?.stages && c.stages['全体の倍率'] === '1' && c.stages['画面の 3 座標'] === '(0, 1, 0.5)' && Number(c.stages['1 段目の倍率']) > 0 && c.stages['途中の像'].split(',').length === 4, c)
        const one = c?.stages?.['途中の像']
        await page.locator('.nd-stages select').selectOption('1')
        const d = await card(page)
        check('もう 1 つの点を選ぶと、途中の像は違い、札は動かない', d?.stages['途中の像'] !== one && d?.stages['画面の 3 座標'] === '(0, 1, 0.5)' && d.box.join() === c.box.join(), [c, d])
      } else {
        await press(page, [0, 1, 0.5])
        const c = await card(page)
        await shot(page, 'card-390')
        check('幅 390 の札がはみ出さない', !!c && c.box[0] >= 0 && c.box[2] <= 390 && c.box[1] >= 0 && c.box[3] <= height, c)
        const free = await page.evaluate(() => { const e = document.querySelector('.pick-label').getBoundingClientRect(); const bar = Math.max(...[...document.querySelectorAll('.nd-look')].map((x) => x.getBoundingClientRect().bottom)); return [e.top, bar] })
        check('幅 390 の札が右上の欄に重ならない', free[0] >= free[1], free)
      }
      const a = await place(page)
      for (const v of ['s', 's4', 'k1', 'k2', 'd4', 'd3', '3', '0.3']) {
        await select(page, v)
        const b = await place(page)
        const moved = Object.keys({ ...a, ...b }).filter((k) => a[k] !== b[k])
        check(`${name}: ${v} を選んでも欄が動かない`, moved.length === 0, moved.map((k) => [k, a[k], b[k]]))
      }
      check(`${name}: 横にはみ出さない`, (await page.evaluate(() => document.documentElement.scrollWidth)) <= width)
      check(`${name}: 誤りが無い`, page.errors.length === 0, page.errors)
      await page.context().close()
    })
  }
  await run('行と軸', async () => {
    const page = await fresh(browser, 1300, 860)
    await sample(page, '2 段の透視投影で重なる 2 点')
    await type(page, String.raw`\left(1,0,0,1,1\right)`)
    await type(page, String.raw`\left(u,v,0,\frac{u}{2},-\frac{v}{2}\right)`)
    await type(page, 'x^2+y^2+z^2+w^2+w_2^2=1')
    await page.waitForTimeout(3000)
    for (const deg of [45, 30, -60]) {
      await select(page, '0.3')
      await slide(page, deg)
      const f = image(deg, D, D)
      const got = await drawn(page)
      const ticks = got.ticks.flatMap(({ ticks }, k) => ticks.map(([v, at]) => far(at, f([0, 1, 2, 3, 4].map((j) => (j === k ? v : 0))))))
      check(`${deg}°: 目盛り ${ticks.length} 個が、その座標の点の像`, ticks.length > 8 && Math.max(...ticks) < 1e-6, Math.max(...ticks))
      const r = Math.SQRT2
      const want = [[1, 1, 0.5, 1, -r], [-1, 1, 0.5, -1, r], [1, 0, 0, 1, 1], [0, 0, 0, 0, 0], [1, 1, 0, 0.5, -0.5], [1.5, 0.5, 0, 0.75, -0.25]]
      // 線分の端・点・面の上の点に、頂点か描いた点がある（面は格子の間の分だけ離れる）
      const gaps = want.map((p, k) => nearest(got.rows, f(p)) - (k < 4 ? 0 : 0.2))
      check(`${deg}°: 点・線・面が式の像の所にある`, gaps.slice(0, 3).every((g) => g < 0.03) && gaps.slice(4).every((g) => g <= 0), gaps)
      // 陰関数の断面 w = w₂ = 0 の頂点: 逆に戻すと x² + y² + z² = 1
      const [s, c] = [Math.sin((deg * Math.PI) / 180), Math.cos((deg * Math.PI) / 180)]
      const ball = got.rows.map((rows) => rows.map(([X, Y, Z]) => { const x = X / (c + (s * X) / D); const m = 1 - (s * x) / D; return Math.abs(Math.hypot(x, Y * m, Z * m) - 1) })).filter((e) => e.length > 200 && Math.max(...e) < 0.05)
      check(`${deg}°: 陰関数の断面の頂点が全部、球面の像の上`, ball.length >= 1, got.rows.map((q) => q.length))
      await shot(page, `rows-${deg}`)
    }
    // 1 段に戻すと、2 段目の座標は倍率を変えない
    await select(page, 's')
    const one = await drawn(page)
    const w2 = one.ticks[4].ticks
    check('1 段では w₂ の軸が点に縮む', w2.length === 0, w2)
    await page.keyboard.press('Control+z')
    await page.waitForTimeout(1500)
    const again = await drawn(page)
    check('元に戻すと 2 段', nearest(again.rows, image(-60, D, D)([1, 0, 0, 1, 1])) < 0.03, nearest(again.rows, image(-60, D, D)([1, 0, 0, 1, 1])))
    // 保存して開き直す
    await page.waitForTimeout(1500)
    await page.reload()
    await page.waitForFunction(() => !!window.__viewer?.ndFrame, null, { timeout: 60000 })
    await page.waitForTimeout(6000)
    const opened = await drawn(page)
    check('開き直しても 2 段', nearest(opened.rows, image(-60, D, D)([1, 0, 0, 1, 1])) < 0.03, nearest(opened.rows, image(-60, D, D)([1, 0, 0, 1, 1])))
    check('誤りが無い（行と軸）', page.errors.length === 0, page.errors)
    await page.context().close()
  })
  await run('例の後', async () => {
    const page = await fresh(browser, 1300, 860)
    await sample(page, '2 段の透視投影で重なる 2 点')
    await sample(page, '平方根のリーマン面（複素数の媒介変数表示）')
    check('次の例を開くと、前の見方（3D）に戻る', (await page.evaluate(() => !window.__viewer.ndFrame)))
    await page.context().close()
  })
  await browser.close()
  console.log(failures.length ? `${failures.length} 個が不合格` : '全部通過')
  process.exit(failures.length ? 1 : 0)
})()
