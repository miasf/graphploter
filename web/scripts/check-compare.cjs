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
    localStorage.setItem('graphploter.pick3d', '1')
    window.__made = 0
    window.__replies = 0
    window.__sent = 0
    window.__rows = new Set()
    const asked = new Map()
    const Own = window.Worker
    window.Worker = class extends Own {
      constructor(...a) {
        super(...a)
        this.addEventListener('message', (e) => {
          const id = asked.get(e.data?.requestId)
          if (id !== undefined) { asked.delete(e.data.requestId); window.__sent-- }
          if (id !== undefined) window.__rows.add(id)
          if (!e.data?.mesh) return
          window.__replies++
          if (!e.data.reprojected) { window.__made++; (window.__log ??= []).push(`${id} ${e.data.kind} ${window.__asks?.get(e.data.requestId)}`) }
        })
      }
      postMessage(m, ...rest) {
        if (m?.requestId !== undefined && m.source !== undefined) { asked.set(m.requestId, m.itemId); window.__sent++; (window.__asks ??= new Map()).set(m.requestId, `res ${m.resolution} flags ${m.flags} 奥行き ${m.space?.nd?.distance} 回転 ${Array.from(m.space?.nd?.turn ?? []).slice(0, 4).map((v) => +v.toFixed(2))} ${Math.round(performance.now())} ms`) }
        super.postMessage(m, ...rest)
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
  // 初めの計算（計算担当の準備を含む）が全部の行に届くまで
  await page.waitForFunction((n) => window.__rows.size >= n, list.filter((l) => !/^[a-z]=[0-9.]+$/.test(l)).length, { timeout: 60000 })
  await settle(page)
}
const settle = async (page) => {
  let last = -1
  for (let k = 0; k < 40; k++) {
    await wait(page, 350)
    const [now, open] = await page.evaluate(() => [window.__replies, window.__sent])
    if (now === last && open <= 0) break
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
  await page.selectOption('.compare-bar > select', value)
  await settle(page)
}
/** 描いた絵そのもの（隠れた所も含む）の画素 */
const pixels = (page) => page.evaluate(() => { const v = window.__viewer; v.renderScene(true); return v.renderer.domElement.toDataURL('image/png') })
const shot = async (page, name) => { if (shots) await page.screenshot({ path: `${shots}/${name}.png` }) }
/** 押すもの・欄の位置。始めの値（still）は、値の欄などが遅れて届くので、動かなくなるまで待ってから読む */
const still = async (page) => { let last = ''; for (let k = 0; k < 30; k++) { const now = JSON.stringify(await places(page)); if (now === last) break; last = now; await wait(page, 700) } return JSON.parse(last) }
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
    const at = await still(page)
    const before = await pixels(page)
    const made = await page.evaluate(() => window.__made)
    await shot(page, '3d-0')
    await menu(page, '見方を比べる')
    check('3D: 右の選び', await page.evaluate(() => [...document.querySelectorAll('.compare-bar > select option')].map((o) => o.value)), ['flat', 'top', 'front', 'side'])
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
    const g = await page.locator('.edge .grip').boundingBox()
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
    await page.locator('.compare-bar .close').click()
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
    check('3D: 開き直しても比べている', await page.evaluate(() => [window.__viewer.compare.spec.from, document.querySelector('.compare-bar > select').value]), ['top', 'top'])
    await settle(page)
    // PNG
    const png = await page.evaluate(() => { const v = window.__viewer; const i = new Image(); return new Promise((r) => { i.onload = () => r([i.width, i.height, v.renderer.domElement.width, v.renderer.domElement.height]); i.src = v.picture() }) })
    check('3D: 画像は 2 枚並んだ大きさ', [png[0], png[1]], [png[2], png[3]])
    if (shots) writeFileSync(`${shots}/3d-picture.png`, Buffer.from((await page.evaluate(() => window.__viewer.picture())).split(',')[1], 'base64'))
    // 2D へ・3D へ
    await page.click('.mode-toggle')
    await settle(page)
    check('2D では 1 枚', await page.evaluate(() => [window.__viewer.compare, document.querySelector('.compare-bar')]), [null, null])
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
      await page.evaluate((deg) => { const e = document.querySelector('.nd-turn input'); e.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true })); e.value = deg; e.dispatchEvent(new Event('input', { bubbles: true })); e.dispatchEvent(new PointerEvent('pointerup', { bubbles: true })); e.dispatchEvent(new Event('change', { bubbles: true })) }, deg)
      await settle(page)
    }
    await turn(30)
    const at = await still(page)
    const before = await pixels(page)
    await shot(page, '4d-0')
    const made = await page.evaluate(() => window.__made)
    await menu(page, '見方を比べる')
    check('4D: 初めは「透視なし」', await page.evaluate(() => document.querySelector('.compare-bar > select').value), 'look')
    check('4D: 欄が動かない', await places(page), at)
    // 点 (1, 2, −1, 2) の像を、定義の式で求めて比べる
    const seen = () => page.evaluate(() => {
      const v = window.__viewer
      const out = { left: null, right: null }
      for (const [id, p] of v.plots) if (p.kind === 'curve' && p.dots.count === 1 && id % 2 ** 40 === id % 2 ** 42) out[id >= 2 ** 42 ? 'right' : 'left'] = p.dots.userData.pos.map((x) => +x.toFixed(4))
      return out
    })
    const image = (q, deg, dist) => { const a = (deg * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a); const x = c * q[0] - s * q[3], w = s * q[0] + c * q[3]; const m = dist ? 1 - w / dist : 1; return [x / m, q[1] / m, q[2] / m].map((v) => +v.toFixed(4)) }
    const D = 10 / (0.8 * 0.4) // 基準の半幅は、表示範囲の一番広い半幅 10
    const q = [1, 2, -1, 2]
    check('4D 透視なし: 左は透視の像・右は落とした像', await seen(), { left: image(q, 30, D), right: image(q, 30, 0) })
    await shot(page, '4d-look')
    await choose(page, 'swap')
    check('4D 軸の入れ替え x⇄w', (await seen()).right, image([2, 2, -1, 1], 30, D))
    await shot(page, '4d-swap')
    await page.selectOption('.pair select >> nth=0', '1')
    await settle(page)
    check('4D 軸の入れ替え y⇄w', (await seen()).right, image([1, 2, -1, 2], 30, D))
    await choose(page, 'top')
    check('4D: 式を計算し直さない', await page.evaluate((n) => window.__log.slice(n), made), [])
    const shut = async () => {
      await page.locator('.compare-bar .close').click()
      await settle(page)
      check('4D: 写しが残らない', await page.evaluate(() => [[...window.__viewer.plots.keys()].some((k) => k >= 2 ** 42), window.__viewer.compare]), [false, null])
    }
    await shut()
    check('4D: 閉じた絵は、開く前と 1 画素も違わない', (await pixels(page)) === before, true)
    check('4D: 閉じても欄が動かない', await places(page), at)
    await menu(page, '見方を比べる')
    await choose(page, 'before')
    check('4D 前の回転（回す前）', (await seen()).right, image(q, 0, D))
    await turn(70)
    check('4D 回すと、右は回す前の 30°', await seen(), { left: image(q, 70, D), right: image(q, 30, D) })
    await shot(page, '4d-before')
    check('4D: 右の写しは行ごとに 1 つ', await page.evaluate(() => [...window.__viewer.plots.keys()].filter((k) => k >= 2 ** 42).length), 3)
    for (const k of [0, 1]) check(`4D: 窓 ${k} に図が出る`, (await inked(page, k)) > 0.02, true)
    await shut()
    // 元に戻す: 閉じたのを戻すと、また比べる。覚えた右の回転も一緒に戻る
    await menu(page, '見方を比べる')
    await choose(page, 'swap')
    await page.locator('.compare-bar .close').click()
    await wait(page, 900)
    await page.locator('button', { hasText: '元に戻す' }).first().click()
    await settle(page)
    check('4D: 元に戻すと、比べている所へ戻る', await page.evaluate(() => document.querySelector('.compare-bar > select')?.value ?? null), 'swap')
    // 行を隠す・色を替えると、両方で変わる
    const vis = () => page.evaluate(() => [...window.__viewer.plots].map(([id, p]) => [id >= 2 ** 42, (p.kind === 'curve' ? p.line : p.group).visible]).filter(([, v]) => !v).length)
    await page.locator('[aria-label="非表示にする"]').first().click()
    await wait(page, 400)
    check('4D: 行を隠すと、両方で消える', await vis(), 2)
    await page.locator('[aria-label="表示する"]').first().click()
    await settle(page)
    check('4D: 戻すと、両方に出る', await vis(), 0)
    check('4D: console の誤り', page.errors, [])
    await page.context().close()
  },
  async 押す(browser) {
    // t = π/2・3π/2 の点 (2, 0, 0, ±5) は w だけ違う: 透視（左）では分かれ、透視なし（右）では重なる
    const page = await open(browser, { width: 1300, height: 860 })
    await rows(page, ['\\left(2+2\\cos t,0,2\\sin 2t,5\\sin t\\right)'])
    await menu(page, '4D')
    await menu(page, '見方を比べる')
    const at = await still(page)
    /** 窓 k の、図の座標 p の画面の点を押す */
    const press = async (k, p) => {
      const [x, y] = await page.evaluate(([k, p]) => {
        const v = window.__viewer
        const r = v.renderer.domElement.getBoundingClientRect()
        const V = v.camera.position.constructor
        const pane = v.compare.layout.view[k]
        const s = k ? v.inRight(() => v.toScreen(new V(...p))) : v.toScreen(new V(...p))
        return [r.left + pane.x + s.x, r.top + pane.y + s.y]
      }, [k, p])
      await page.mouse.click(x, y)
      await settle(page)
    }
    const marks = () => page.evaluate(() => { const v = window.__viewer; const f = (p) => p.toArray().map((x) => +x.toFixed(3)); return { left: v.pickAt && f(v.pickAt), right: v.compare.picks.children.map((m) => f(m.position)), labels: [...document.querySelectorAll('.pick-label')].filter((l) => !l.hidden && l.style.visibility !== 'hidden').length } })
    // 1 − 5/31.25 = 0.84 → 2/0.84 = 2.381、1 + 0.16 = 1.16 → 1.724。押した点は画素の分ずれるので、0.02 まで
    await press(0, [2 / 0.84, 0, 0])
    const close = (p, q) => !!p && p.every((v, i) => Math.abs(v - q[i]) < 0.02)
    const one = await marks()
    check('押す: 左の w = 5 の点は、右では (2, 0, 0)。札は 1 つ', [close(one.left, [2 / 0.84, 0, 0]), one.right.length, close(one.right[0], [2, 0, 0]), one.labels], [true, 1, true, 1])
    await shot(page, 'pick-left')
    await press(1, [2, 0, 0])
    const both = await marks()
    check('押す: 右では 2 点が重なっている', [both.right.length, both.right.every((p) => close(p, [2, 0, 0])), both.labels], [2, true, 1])
    check('押す: 左にも印が出る', close(both.left, [2 / 0.84, 0, 0]) || close(both.left, [2 / 1.16, 0, 0]), true)
    await shot(page, 'pick-right')
    // 逆に、右を透視にすると、左で重なる 2 点が右で分かれる
    await page.locator('.nd-look button', { hasText: '座標を保つ' }).click()
    await settle(page)
    await press(0, [2, 0, 0])
    const apart = await marks()
    check('押す: 左で重なる 2 点が、右で分かれて光る', [close(apart.left, [2, 0, 0]), apart.right.length, [0.84, 1.16].every((m) => apart.right.some((p) => close(p, [2 / m, 0, 0]))), apart.labels], [true, 2, true, 1])
    await shot(page, 'pick-apart')
    check('押す: 欄が動かない', await places(page), at)
    check('押す: console の誤り', page.errors, [])
    await page.context().close()
  },
  async 動かす(browser) {
    const page = await open(browser, { width: 1300, height: 860 })
    await rows(page, ['a=1', '\\left(a,2,-1,2\\right)', '\\left(2\\cos t,2\\sin t,0,a\\right)', 'x^2+y^2+z^2+w^2=16'])
    await menu(page, '4D')
    await menu(page, '見方を比べる')
    const dot = () => page.evaluate(() => { const f = (from) => { for (const [id, p] of window.__viewer.plots) if (p.kind === 'curve' && p.dots.count === 1 && id >= 2 ** 42 === from) return p.dots.userData.pos.map((x) => +x.toFixed(4)) }; return { left: f(false), right: f(true) } })
    const D = 10 / 0.32
    const at = (q) => q.map((v) => +(v / (1 - 2 / D)).toFixed(4))
    check('動かす: 初め', await dot(), { left: at([1, 2, -1]), right: [1, 2, -1] })
    const before = await still(page)
    // スライダーを引く: 途中のコマでも、右の写しが付いてくる
    const seen = await page.evaluate(async () => {
      const i = document.querySelector('.row input[type=range], li input[type=range]')
      const out = []
      for (const v of [1.5, 2, 2.5, 3]) {
        i.value = String(v)
        i.dispatchEvent(new Event('input', { bubbles: true }))
        await new Promise((r) => setTimeout(r, 400))
        const [[, p]] = [...window.__viewer.plots].filter(([id, p]) => id >= 2 ** 42 && p.kind === 'curve' && p.dots.count === 1)
        out.push(+p.dots.userData.pos[0].toFixed(3))
      }
      i.dispatchEvent(new Event('change', { bubbles: true }))
      return out
    })
    check('動かす: 右の点がスライダーに付いてくる', seen.at(-1) > seen[0] && seen.every((v, k) => k === 0 || v >= seen[k - 1]), true)
    await settle(page)
    const end = await dot()
    check('動かす: 止まると、両方が同じ値の点', [end.right[0], end.left], [3, at([3, 2, -1])])
    check('動かす: 欄が動かない', await places(page), before)
    // 向きを覚えて、右に出す（xw 90°: x の向きに −w、または w が出る）
    await page.evaluate(() => { const e = document.querySelector('.nd-turn input'); e.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true })); e.value = 90; e.dispatchEvent(new Event('input', { bubbles: true })); e.dispatchEvent(new PointerEvent('pointerup', { bubbles: true })); e.dispatchEvent(new Event('change', { bubbles: true })) })
    await settle(page)
    await choose(page, 'before')
    check('動かす: 前の回転は 0°', (await dot()).right, at([3, 2, -1]))
    // 範囲の箱を画面に固定しても、右に図が残る
    await menu(page, '画面に固定')
    check('動かす: 箱を画面に固定しても、写しは左の行と同じ', await page.evaluate(() => { const k = [...window.__viewer.plots.keys()]; const f = (r) => k.filter((i) => i >= 2 ** 42 === r).map((i) => i % 2 ** 42).sort().join(); return f(true) !== '' && f(true) === f(false) }), true)
    // 行を消すと、写しも消える
    await page.locator('[aria-label*="削除"], [title*="削除"], .remove').last().click().catch(() => {})
    await settle(page)
    check('動かす: 左に無い行の写しは残らない', await page.evaluate(() => { const k = [...window.__viewer.plots.keys()]; return k.filter((i) => i >= 2 ** 42 && !k.includes(i - 2 ** 42)).length }), 0)
    check('動かす: console の誤り', page.errors, [])
    await page.context().close()
  },
  async 小さい画面(browser) {
    for (const [name, size] of [['390', { width: 390, height: 844 }], ['844', { width: 844, height: 390 }]]) {
      const page = await open(browser, size, true)
      await rows(page, ['z=\\sin x\\cos y', '\\left(1,1,1,2\\right)'])
      await menu(page, '4D')
      const at = await still(page)
    const before = await pixels(page)
      await menu(page, '見方を比べる')
      check(`${name}: 欄が動かない`, await places(page), at)
      check(`${name}: 帯が画面からはみ出さない`, await page.evaluate(() => { const r = document.querySelector('.compare-bar').getBoundingClientRect(), v = document.querySelector('.viewer').getBoundingClientRect(); return [r.left >= 0, r.right <= innerWidth, r.top >= v.top, r.bottom <= v.bottom, document.documentElement.scrollWidth <= innerWidth] }), [true, true, true, true, true])
      check(`${name}: 分ける向き`, await page.evaluate(() => { const v = window.__viewer, r = document.querySelector('.viewer').getBoundingClientRect(); return v.compare.layout.stacked === r.height > r.width }), true)
      check(`${name}: 両方に図が出る`, [(await inked(page, 0)) > 0.02, (await inked(page, 1)) > 0.02], [true, true])
      await shot(page, `${name}-two`)
      await choose(page, 'swap')
      check(`${name}: 軸の欄が出てもはみ出さない`, await page.evaluate(() => { const b = document.querySelector('.compare-bar'), r = b.getBoundingClientRect(); return [r.left >= 0, r.right <= innerWidth, b.scrollWidth <= b.clientWidth + 1] }), [true, true, true])
      await page.locator('.two button', { hasText: '仕切り' }).click()
      await wait(page, 300)
      const v = await page.locator('.edge').boundingBox()
      await page.locator('.edge .grip').focus()
      for (let k = 0; k < 8; k++) await page.keyboard.press('ArrowLeft')
      await wait(page, 200)
      const u = await page.locator('.edge').boundingBox()
      check(`${name}: 仕切りがキーでも動く`, Math.abs(u.x - v.x) + Math.abs(u.y - v.y) > 20, true)
      check(`${name}: 仕切りを動かしても欄が動かない`, await places(page), at)
      await shot(page, `${name}-wipe`)
      await page.locator('.compare-bar .close').click()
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
