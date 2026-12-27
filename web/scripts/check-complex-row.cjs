// 複素数の行の「ℂ」（src/lib/complexRow.ts）を、手元の Chrome で実際に操作して確かめる。
//
//   node scripts/check-complex-row.cjs [--base http://localhost:5191] [--shots 絵を置く所] [--only 名前の一部]
//
// 見ること: ℂ・4 つの見方・高さの種類・点のドラッグ・▶ の前後で、式の一覧の行とボタンの位置が動かない。押した点の値。もう 1 回で元の図に戻る。
// 保存して開き直す・削除を戻す。2D ⇔ 3D。球 x² + y² + z² = 1 の形が変わらない。幅 390 と、数式キーボードを開いたとき。
// 開発サーバーは別に立てておく。画面の無い所では xvfb-run -a を前に付ける。
const { chromium } = require('playwright-core')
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

async function open(browser, mobile) {
  const page = await (await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true } : { viewport: { width: 1280, height: 820 } })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/')
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}
const settle = (page, ms = 900) => page.waitForTimeout(ms)
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(150)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  await page.waitForTimeout(150)
}
/** 式の一覧の行・入力欄・帯の、画面の上の位置 */
const places = (page) =>
  page.evaluate(() => [...document.querySelectorAll('aside li.item, aside li.item math-field, .complex-strip')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.top), Math.round(r.height)] }))
/** 押す前の計算（細かく描き直す・厳密値）が全部終わり、位置が 1.5 秒変わらなくなるまで待つ */
async function steady(page) {
  let last = ''
  for (let same = 0, k = 0; same < 5 && k < 60; k++) {
    const now = JSON.stringify(await places(page))
    same = now === last ? same + 1 : 0
    last = now
    await page.waitForTimeout(300)
  }
}
const buttons = (page, n = 0) =>
  page.evaluate((n) => [...document.querySelectorAll('.complex-strip')[n].querySelectorAll('button')].map((b) => { const r = b.getBoundingClientRect(); return [Math.round(r.left), Math.round(r.top)] }), n)
const strip = (page, text, n = 0) =>
  page.evaluate(([text, n]) => [...document.querySelectorAll('.complex-strip')[n].querySelectorAll('button')].find((b) => b.textContent.trim() === text).click(), [text, n])
const card = (page, text) => page.evaluate((text) => [...document.querySelectorAll('.complex-card button')].find((b) => b.textContent.trim() === text).click(), text)
const readout = (page, n = 0) => page.evaluate((n) => document.querySelectorAll('.complex-strip .read')[n].textContent, n)
/** 初めの 1 回だけ、画面のスレッドの計算エンジンの準備を待つ（値の所が … の間） */
const valueReady = (page) => page.waitForFunction(() => ![...document.querySelectorAll('.complex-strip .read')].some((r) => /…$/.test(r.textContent)), null, { timeout: 30000 })
/** 座標 (x, y)（高さ z）の、画面の上の位置 */
const screen = (page, x, y, z = 0) =>
  page.evaluate(([x, y, z]) => {
    const v = window.__viewer
    const p = v.toScreen(v.toWorld(v.controls.target.clone().set(x, y, v.flat ? 0 : z)))
    const r = v.renderer.domElement.getBoundingClientRect()
    return [p.x + r.left, p.y + r.top]
  }, [x, y, z])
/** 行ごとの図の形の指紋（頂点の数と、座標の和） */
const shapes = (page) =>
  page.evaluate(() => {
    const out = {}
    for (const [id, p] of window.__viewer.plots) {
      const g = p.geo ?? p.mesh?.geometry ?? p.line?.geometry
      const a = g?.attributes?.position?.array
      const c = g?.attributes?.complexValue?.array
      const sum = (t) => t && [t.length, Math.round([...t].reduce((s, v) => s + (Number.isFinite(v) ? Math.abs(v) : 0), 0) * 10) / 10]
      out[id] = { shape: sum(a), color: sum(c), lift: (p.group ?? p.line).scale.z }
    }
    return out
  })
const shot = async (page, name) => shots && (await page.screenshot({ path: `${shots}/${name}.png` }))
const mode = async (page, want) => {
  const b = page.locator('button.mode-toggle').first()
  if (((await b.innerText()).trim() === '2D') !== (want === '2D')) await b.click()
  await settle(page)
}

const ROWS = Object.fromEntries([['式', 'z^2+1'], ['定義', 'g\\left(w\\right)=\\frac{1}{w}'], ['和', '\\sum_{n=1}^{5}\\frac{z^n}{n}'], ['定数', 'f\\left(z\\right)=3+i']])
const cases = {
  ...Object.fromEntries(Object.entries(ROWS).map(([name, latex]) => [`位置（${name}）`, async (browser) => {
      for (const flat of [true, false]) {
        const page = await open(browser)
        await mode(page, flat ? '2D' : '3D')
        await type(page, latex)
        await type(page, 'x^2+y^2+z^2=1')
        await type(page, 'y=x')
        await settle(page, 1500)
        await steady(page)
        const [at, before] = [await places(page), await shapes(page)]
        const label = `${name}・${flat ? '2D' : '3D'}`
        await strip(page, 'ℂ')
        const c = await buttons(page)
        for (const v of [null, '高さ', '写像', '断面', '色']) {
          if (v) await strip(page, v)
          await page.waitForTimeout(60)
          check(`${label}: ${v ?? 'ℂ'} を押した直後の位置`, await places(page), at)
          await settle(page)
          check(`${label}: ${v ?? 'ℂ'} が落ち着いた後の位置`, await places(page), at)
          check(`${label}: ${v ?? 'ℂ'} の後のボタンの位置`, await buttons(page), c)
        }
        const during = await shapes(page)
        const others = Object.keys(before).slice(1)
        check(`${label}: ほかの行の図は同じ`, others.map((k) => during[k]), others.map((k) => before[k]))
        await strip(page, 'ℂ')
        await steady(page)
        check(`${label}: もう 1 回で位置も図も元に戻る`, [await places(page), await shapes(page)], [at, before])
        check(`${label}: console の誤り`, page.errors, [])
        await page.context().close()
      }
  }])),
  async サンプル(browser) {
    for (const [name, want] of [['円の像 —', ['ℂ', '写像', '円']], ['零点は谷、', ['ℂ', '高さ', '|f|']]]) {
      const page = await open(browser)
      await page.locator('.samples input[type="search"]').fill(name)
      await page.waitForTimeout(500)
      await page.locator('.samples button.chip', { hasText: name }).first().evaluate((b) => b.click())
      await page.waitForSelector('.complex-card', { timeout: 20000 })
      await page.waitForSelector('aside li.item input[type=range]', { timeout: 30000 })
      await settle(page, 2000)
      check(`${name}: ℂ を押した後の状態で始まる`, await page.evaluate(() => [...document.querySelectorAll('.complex-strip [aria-pressed=true], .complex-card [aria-pressed=true]')].map((b) => b.textContent)), want)
      await shot(page, `sample-${want[1]}`)
      const at = await places(page)
      // スライダー a を端まで動かしても、行の位置は同じ
      for (const end of ['min', 'max']) {
        await page.evaluate((end) => { const r = document.querySelector('aside li.item input[type=range]'); r.value = r[end]; r.dispatchEvent(new Event('input', { bubbles: true })) }, end)
        await settle(page)
        check(`${name}: a を動かしても位置は同じ`, await places(page), at)
      }
      check(`${name}: 誤り`, [await page.locator('aside li.item .error').count(), page.errors], [0, []])
      await page.context().close()
    }
  },
  async 点(browser) {
    const page = await open(browser)
    await mode(page, '2D')
    await type(page, 'z^2+1')
    await settle(page)
    await strip(page, 'ℂ')
    await settle(page)
    const at = await places(page)
    let [x, y] = await screen(page, 1, 2)
    await page.mouse.click(x, y)
    await valueReady(page)
    // (1 + 2i)² + 1 = −2 + 4i
    check('点を押すと値', await readout(page), 'z = 1+2i → f(z) = −2+4i')
    await page.mouse.move(x, y)
    await page.mouse.down()
    const [x2, y2] = await screen(page, 3, -1)
    await page.mouse.move((x + x2) / 2, (y + y2) / 2, { steps: 4 })
    await page.waitForTimeout(80)
    check('ドラッグの途中も位置は同じ', await places(page), at)
    await page.mouse.move(x2, y2, { steps: 4 })
    await page.mouse.up()
    await page.waitForTimeout(200)
    // (3 − i)² + 1 = 9 − 6i
    check('つかんで動かした', await readout(page), 'z = 3−i → f(z) = 9−6i')
    await shot(page, 'point-2d')
    await mode(page, '3D')
    check('3D でも同じ点', await readout(page), 'z = 3−i → f(z) = 9−6i')
    await shot(page, 'color-3d')
    ;[x, y] = await screen(page, -2, 2, 0)
    await page.mouse.click(x, y)
    await page.waitForTimeout(200)
    // (−2 + 2i)² + 1 = 1 − 8i
    check('3D の色の図を押す', await readout(page), 'z = −2+2i → f(z) = 1−8i')
    // 保存して開き直す
    await strip(page, '断面')
    await card(page, '虚軸')
    await settle(page, 1200)
    await page.reload()
    await page.waitForFunction(() => !!window.__viewer)
    await settle(page, 1800)
    check('開き直しても同じ見方と点', await page.evaluate(() => [...document.querySelectorAll('.complex-strip [aria-pressed=true], .complex-card [aria-pressed=true]')].map((b) => b.textContent)), ['ℂ', '断面', '虚軸'])
    await valueReady(page)
    check('開き直しても同じ値', await readout(page), 'z = −2+2i → f(z) = 1−8i')
    // 削除を戻す
    await page.evaluate(() => document.querySelector('aside li.item button[aria-label*="削除"], aside li.item button[title*="削除"]').click())
    await page.waitForTimeout(300)
    check('消した', await page.locator('.complex-strip').count(), 0)
    await page.evaluate(() => document.querySelector('.undo-delete').click())
    await settle(page)
    await valueReady(page)
    check('削除を戻しても同じ', [await readout(page), await page.locator('.complex-card').count()], ['z = −2+2i → f(z) = 1−8i', 1])
    await strip(page, 'ℂ')
    await settle(page)
    check('開き直した後でも元の読み方に戻る', await page.locator('.complex-card').count(), 0)
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 重なり(browser) {
    // 複素数のスライダー c の点（丸）と、押した点（ひし形）が重なったら、後から触った方
    const page = await open(browser)
    await mode(page, '2D')
    await type(page, 'c=1+i')
    await type(page, 'c')
    await type(page, 'z^2+c')
    await settle(page, 1500)
    const complex = await page.evaluate(() => [...document.querySelectorAll('aside li.item')].map((l) => l.textContent.replace(/\s+/g, ' ').slice(0, 200)))
    if (!(await page.locator('.complex-strip').count())) return check('帯が出る', complex, null)
    const n = (await page.locator('.complex-strip').count()) - 1
    await strip(page, 'ℂ', n)
    await settle(page)
    await page.waitForTimeout(1500)
    const move = async (from, to) => {
      const [a, b] = [await screen(page, ...from), await screen(page, ...to)]
      await page.mouse.move(...a)
      await page.mouse.down()
      await page.mouse.move(...b, { steps: 5 })
      await page.waitForTimeout(80)
      await page.mouse.up()
      await page.waitForTimeout(500)
    }
    const [x, y] = await screen(page, 2, 0)
    await page.mouse.click(x, y)
    await valueReady(page)
    await page.waitForTimeout(500)
    // 2² + (1 + i)
    check('スライダーを使う式の値', await readout(page, n), 'z = 2 → f(z) = 5+i')
    await move([2, 0], [1, 1])
    await move([1, 1], [3, 3])
    // (3 + 3i)² = 18i
    check('重なった所では、後から置いたひし形が動く', await readout(page, n), 'z = 3+3i → f(z) = 1+19i')
    await move([1, 1], [3, 3])
    await move([3, 3], [4, 0])
    check('c を後から重ねたら c が動く（点は残り、値だけ変わる）', await readout(page, n), 'z = 3+3i → f(z) = 4+18i')
    await shot(page, 'overlap')
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 小窓とc(browser) {
    const page = await open(browser)
    await mode(page, '2D')
    await type(page, 'c=1+i')
    await type(page, 'f\\left(z\\right)=z^2+c')
    await settle(page, 1500)
    await strip(page, 'ℂ')
    await settle(page)
    const marks = () => page.evaluate(() => [...document.querySelectorAll('.complex-marks text')].map((t) => t.textContent))
    check('c の点に名前が出る', await marks(), ['c'])
    // c を図の上でつかんで動かす
    const [a, b] = [await screen(page, 1, 1), await screen(page, -2, 3)]
    await page.mouse.move(...a)
    await page.mouse.down()
    await page.mouse.move(...b, { steps: 6 })
    await page.mouse.up()
    await settle(page)
    const c = () => page.evaluate(() => document.querySelector('aside li.item .param p.value').textContent.replace(/\s+/g, ''))
    check('c を図の上で動かす', await c(), 'c=−2+3i'.replace('−', (await c()).includes('-') ? '-' : '−'))
    await page.mouse.click(...(await screen(page, 1, 0)))
    await valueReady(page)
    // 1 + (−2 + 3i)
    check('動かした c での値', await readout(page), 'z = 1 → f(z) = −1+3i')
    check('大きさと偏角', (await marks()).some((t) => t === '|f| = 3.162, arg f = 0.602π'), true)
    // 高さの 3D の小窓: ドラッグで回っても、本体は 2D のまま・行は動かない
    await strip(page, '高さ')
    await settle(page)
    const at = await places(page)
    const look = () => page.evaluate(() => document.querySelector('.complex-card canvas').toDataURL().length)
    const box = await page.locator('.complex-card canvas').boundingBox()
    const first = await look()
    await page.mouse.move(box.x + 60, box.y + 80)
    await page.mouse.down()
    await page.mouse.move(box.x + 200, box.y + 110, { steps: 6 })
    await page.mouse.up()
    await page.waitForTimeout(200)
    const turned = await look()
    check('小窓がドラッグで回る', turned !== first, true)
    await page.evaluate(() => document.querySelector('.complex-card .play').click())
    await page.waitForTimeout(600)
    check('▶ で回る', (await look()) !== turned, true)
    await page.evaluate(() => document.querySelector('.complex-card .play').click())
    check('本体は 2D のまま', await page.evaluate(() => window.__viewer.flat), true)
    check('小窓を回しても行の位置は同じ', await places(page), at)
    await shot(page, 'surface')
    // 4 次元で回す: 札の図だけが変わり、行・本体・保存の形は壊れない
    await card(page, '4 次元')
    const flat0 = await look()
    const angle = (v) => page.evaluate((v) => { const r = document.querySelector('.complex-card input[aria-label="回す角度"]'); r.value = v; r.dispatchEvent(new Event('input', { bubbles: true })) }, v)
    await angle(90)
    await page.waitForTimeout(200)
    check('4 次元: 角度で図が変わる', (await look()) !== flat0, true)
    await page.locator('.complex-card select[aria-label="回す面"]').selectOption('both')
    check('4 次元: 面を替えると 0° から', await page.locator('.complex-card .value').first().textContent(), '0°')
    await page.evaluate(() => document.querySelector('.complex-card .play').click())
    await page.waitForTimeout(700)
    await page.evaluate(() => document.querySelector('.complex-card .play').click())
    check('4 次元: ▶ で角度が進む', parseInt(await page.locator('.complex-card .value').first().textContent()) > 5, true)
    check('4 次元: 行の位置は同じ', await places(page), at)
    await shot(page, 'four')
    await card(page, 'Re f')
    check('高さを選ぶと 4 次元の図をやめる', await page.locator('.complex-card select[aria-label="回す面"]').count(), 0)
    // c を円に沿って回す: 絶対値は同じ
    await page.evaluate(() => document.querySelector('aside li.item .param .play').click())
    await page.waitForTimeout(1200)
    await page.evaluate(() => document.querySelector('aside li.item .param .play').click())
    await settle(page)
    const moved = (await c()).replace(/−/g, '-').match(/c=(-?[\d.]+)([+-][\d.]+)i/).slice(1).map(Number)
    check('▶ で c が動き、絶対値は同じ', [Math.abs(moved[0] + 2) > 0.2, Math.abs(Math.hypot(...moved) - Math.hypot(2, 3)) < 0.15], [true, true])
    // 点を通る横線の断面と、像の範囲
    await strip(page, '断面')
    await card(page, '点の横線')
    await strip(page, '写像')
    await page.locator('.complex-card select').selectOption('8')
    await settle(page)
    check('像の範囲 ±8', await page.evaluate(() => [...document.querySelectorAll('.planes svg')][1].textContent.includes('8i')), true)
    check('小窓: console の誤り', page.errors, [])
    await page.context().close()
  },
  async 絵(browser) {
    for (const [name, latex] of [['inv', '\\frac{1}{z}'], ['sqrt', '\\sqrt{z}'], ['poly', 'f\\left(z\\right)=z^2-1']]) {
      const page = await open(browser)
      await mode(page, '2D')
      await type(page, latex)
      await settle(page)
      await strip(page, 'ℂ')
      await settle(page)
      const [x, y] = await screen(page, 2, 1)
      await page.mouse.click(x, y)
      await strip(page, '写像')
      await page.waitForTimeout(300)
      await shot(page, `${name}-map-grid`)
      await card(page, '円')
      await page.waitForTimeout(300)
      await shot(page, `${name}-map-circle`)
      const at = await places(page)
      await page.evaluate(() => document.querySelector('.complex-card .play').click())
      await page.waitForTimeout(700)
      check(`${name}: ▶ の間も位置は同じ`, await places(page), at)
      await page.evaluate(() => document.querySelector('.complex-card .play').click())
      await strip(page, '断面')
      await page.waitForTimeout(300)
      await shot(page, `${name}-section`)
      await card(page, '引いた線')
      await page.waitForTimeout(200)
      await shot(page, `${name}-section-free`)
      await strip(page, '高さ')
      await card(page, '全体を 3D に')
      await settle(page, 1200)
      await shot(page, `${name}-height`)
      const color = () =>
        page.evaluate(() => {
          const g = [...window.__viewer.plots.values()][0].geo.attributes
          const [p, c] = [g.position.array, g.complexValue.array]
          let best = 0
          for (let i = 0; i < p.length; i += 3) if (Math.hypot(p[i] - 2, p[i + 1] - 1) < Math.hypot(p[best] - 2, p[best + 1] - 1)) best = i
          return [c[best], c[best + 1], c[best + 2]]
        })
      const before = await color()
      await page.evaluate(() => document.querySelector('.complex-card input[type=checkbox]').click())
      await settle(page, 1500)
      // 圧縮しても、点 (2, 1) に一番近い頂点の色（偏角の向きと log₂|f|）は同じ
      check(`${name}: 圧縮しても色は同じ`, (await color()).every((v, k) => Math.abs(v - before[k]) < 0.15), true)
      await shot(page, `${name}-compress`)
      check(`${name}: console の誤り`, page.errors, [])
      await page.context().close()
    }
  },
  async 幅390(browser) {
    const page = await open(browser, true)
    await type(page, 'z\\in\\mathbb{C}')
    await type(page, '\\frac{1}{z^2+1}')
    await settle(page, 1500)
    await shot(page, 'm-hint')
    check('案内', await page.locator('.complex-strip .hint-text').textContent(), '← 複素平面で見る')
    await steady(page)
    const at = await places(page)
    await strip(page, 'ℂ')
    await settle(page)
    check('390: ℂ の前後の位置', await places(page), at)
    const sizes = await page.evaluate(() => [...document.querySelectorAll('.complex-strip button')].map((b) => { const r = b.getBoundingClientRect(); return [r.width >= 44, r.height >= 44, r.right <= 390] }))
    check('390: 指の幅 44 px・はみ出さない', sizes.every((s) => s.every(Boolean)) && sizes.length === 5, true)
    for (const [v, file] of [['写像', 'm-map'], ['断面', 'm-section'], ['高さ', 'm-height']]) {
      await strip(page, v)
      await settle(page)
      check(`390: ${v} の位置`, await places(page), at)
      const box = await page.evaluate(() => { const [c, v] = ['.complex-card', 'main.viewer'].map((s) => document.querySelector(s).getBoundingClientRect()); const bar = document.querySelector('button.mode-toggle').getBoundingClientRect(); return [c.left >= v.left, c.right <= v.right, c.top >= bar.bottom, c.bottom <= v.bottom] })
      check(`390: ${v} の札は図の中（上のボタンに重ならない）`, box, [true, true, true, true])
      await shot(page, file)
    }
    // 狭い画面は結果だけの小さな窓。幅は図の半分・面積は 4 分の 1 より小さい
    await strip(page, '写像')
    await settle(page)
    const small = await page.evaluate(() => { const [c, v] = ['.complex-card', 'main.viewer'].map((s) => document.querySelector(s).getBoundingClientRect()); return [c.width < v.width / 2, c.width * c.height < (v.width * v.height) / 4, [c.width, c.height, v.width, v.height].map(Math.round).join()] })
    check(`390: 小さな窓（${small[2]}）`, small.slice(0, 2), [true, true])
    check('390: 小さな窓は像の平面だけ', await page.locator('.planes svg').count(), 1)
    await page.evaluate(() => document.querySelector('.complex-card .size').click())
    check('390: ⤢ で全部の札', await page.locator('.planes svg').count(), 2)
    await page.evaluate(() => document.querySelectorAll('.keyboard-icon')[1].click())
    await settle(page)
    const planes = await page.evaluate(() => { const v = document.querySelector('main.viewer').getBoundingClientRect(); return { viewer: Math.round(v.height), planes: [...document.querySelectorAll('.planes svg')].map((s) => { const r = s.getBoundingClientRect(); return [Math.round(r.width), Math.round(r.height), r.top >= v.top] }) } })
    console.log('    ', JSON.stringify(planes))
    check('390: キーボードを開いても図は正方形のまま', planes.planes.every(([w, h, inside]) => w === h && w >= 80 && inside), true)
    await shot(page, 'm-keyboard')
    check('390: console の誤り', page.errors, [])
    await page.context().close()
  },
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  try {
    for (const [name, run] of Object.entries(cases)) if (name.includes(only)) {
      console.log(`# ${name}`)
      try {
        await run(browser)
      } catch (e) {
        failures.push(name)
        console.log(`NG  ${name}: ${e.message.split('\n')[0]}`)
      }
    }
  } finally {
    await browser.close()
  }
  console.log(failures.length ? `失敗 ${failures.length} 件` : '全部通った')
  process.exit(failures.length ? 1 : 0)
})()
