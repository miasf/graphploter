// 複素数の行の、枝を続けた値と逆像（src/lib/complexBranch.ts。文書 44 の CN7・CN8）を、手元の Chrome で実際に操作して確かめる。
//
//   node scripts/check-complex-branch.cjs [--base http://localhost:5191] [--shots 絵を置く所] [--only 名前の一部]
//
// 見ること: 点を円に沿って動かしたときの続けた値・主値・回数・枝。分岐点の上を通ったら止まる。▶・主値に戻す。大文字の Log。保存して開き直す・削除を戻す。
// 像の平面を押した逆像（3 点・3 重・無い・曲線・スライダー）。どれも、札と行の位置が動かない。幅 390。
// 場面は並べて流す（同時に 3 つ）ので、画面なしの Chrome を使う（窓を並べると、本物のカーソルの位置の動きが、台本のドラッグに混ざる）。開発サーバーは別に立てておく。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const only = opt('--only', '')
const failures = []

async function open(browser, mobile) {
  const page = await (await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true } : { viewport: { width: 1280, height: 820 } })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/')
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  const b = page.locator('button.mode-toggle').first()
  if ((await b.innerText()).trim() !== '2D') await b.click()
  await page.waitForTimeout(400)
  return page
}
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
const strip = (page, text) => page.evaluate((text) => [...document.querySelectorAll('.complex-strip:last-of-type button, .complex-strip button')].find((b) => b.textContent.trim() === text).click(), text)
const card = (page, text) => page.evaluate((text) => [...document.querySelectorAll('.complex-card button')].find((b) => b.textContent.trim() === text).click(), text)
const readout = (page) => page.evaluate(() => document.querySelector('.complex-strip .read').textContent)
const ready = (page) => page.waitForFunction(() => { const r = document.querySelector('.complex-strip .read').textContent; return r.includes('→') && !/…$/.test(r) }, null, { timeout: 30000 })
const lines = (page) => page.evaluate(() => [...document.querySelectorAll('.branch-card .line')].map((e) => e.textContent.trim()))
const pre = (page) => page.evaluate(() => { const c = document.querySelector('.preimage-card'); return c && [c.querySelector('.head').textContent, c.querySelector('.note').textContent, [...c.querySelectorAll('li')].map((l) => l.textContent)] })
/** 行・帯・下の札とその中のボタンの、画面の上の位置 */
const places = (page) =>
  page.evaluate(() => [...document.querySelectorAll('aside li.item, aside li.item math-field, .complex-strip button, .complex-card, .complex-card button, .complex-card svg.grab')].map((e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(Math.round) }))
const screen = (page, x, y) =>
  page.evaluate(([x, y]) => {
    const v = window.__viewer
    const p = v.toScreen(v.toWorld(v.controls.target.clone().set(x, y, 0)))
    const r = v.renderer.domElement.getBoundingClientRect()
    return [p.x + r.left, p.y + r.top]
  }, [x, y])
const press = async (page, x, y) => { await page.mouse.click(...(await screen(page, x, y))); await ready(page); await page.waitForTimeout(150) }
/** 今の点 from をつかんで、点の並びに沿って動かす（steps は 1 区間の中間の動き） */
async function drag(page, from, points, steps = 1) {
  await page.mouse.move(...(await screen(page, ...from)))
  await page.mouse.down()
  for (const p of points) await page.mouse.move(...(await screen(page, ...p)), { steps })
  await page.waitForTimeout(80)
  await page.mouse.up()
  await page.waitForTimeout(150)
}
const circle = (cx, cy, r, turns, n = 24) => Array.from({ length: Math.round(Math.abs(turns) * n) }, (_, k) => [cx + r * Math.cos((2 * Math.PI * Math.sign(turns) * (k + 1)) / n), cy + r * Math.sin((2 * Math.PI * Math.sign(turns) * (k + 1)) / n)])
/** 像の平面（右）の、枠の割合 (u, t)（−1〜1、上が正）の所を押す */
async function aim(page, u, t) {
  const b = await page.locator('.planes svg').last().boundingBox()
  await page.mouse.click(b.x + ((u + 1) / 2) * b.width, b.y + ((1 - t) / 2) * b.height)
  await page.waitForTimeout(250)
}
/** 文「… = a+bi」の数 */
const value = (text) => {
  const s = text.replace(/−/g, '-').replace(/（.*$/, '').split('= ').pop().trim()
  const m = /^(-?[\d.]+(?:e-?\d+)?(?!\d*i))?(?:([+-]?[\d.]*)i)?$/.exec(s)
  if (!m) return null
  const im = m[2] === undefined ? 0 : m[2] === '' || m[2] === '+' ? 1 : m[2] === '-' ? -1 : Number(m[2])
  return [Number(m[1] ?? 0), im]
}
const close = (a, b, tol = 0.03) => !!a && Math.hypot(a[0] - b[0], a[1] - b[1]) < tol

const start = async (browser, latex, view) => {
  const page = await open(browser)
  for (const l of Array.isArray(latex) ? latex : [latex]) await type(page, l)
  await page.waitForTimeout(900)
  await strip(page, 'ℂ')
  if (view) await strip(page, view)
  await page.waitForTimeout(700)
  return page
}

const cases = {
  async 一周(browser, check, shot) {
    const page = await start(browser, '\\sqrt{z}')
    check('点を置く前は、札が無い', await page.locator('.branch-card').count(), 0)
    await press(page, 2, 0)
    let l = await lines(page)
    check('置いた所は主値', [l[0], l[1]], ['続けた値: f(z) = 1.414', '主値: f(z) = 1.414（続けた値と同じ）'])
    check('続けた値が同じ間は、行の文は今までどおり', await readout(page), 'z = 2 → f(z) = 1.414')
    await drag(page, [2, 0], circle(0, 0, 2, 1))
    l = await lines(page)
    check('1 周で符号が変わる', [close(value(l[0]), [-1.414, 0]), close(value(l[1]), [1.414, 0]), l[2], l[3]], [true, true, '0 のまわりを左回りに 1 周', '√: 2 枚のうち 2 枚目'])
    check('行の文も、どちらの値かを書く', /（主値。続けた値は −1\.4/.test(await readout(page)), true)
    check('道が図に残る', await page.locator('.complex-marks path[stroke="#7b2cbf"]').count(), 1)
    await shot(page, 'sqrt-1turn')
    await drag(page, [2, 0], circle(0, 0, 2, 1))
    l = await lines(page)
    check('2 周で戻る', [close(value(l[0]), [1.414, 0]), l[2]], [true, '0 のまわりを左回りに 2 周'])
    await drag(page, [2, 0], circle(0, 0, 2, -1, 4))
    check('4 回しか動かない速い操作でも、1 周は 1 周', close(value((await lines(page))[0]), [-1.414, 0]), true)
    // 1 コマの間に円を 1 周（ブラウザがまとめて渡しても、近道にならない）
    await page.evaluate((pts) => {
      const el = window.__viewer.renderer.domElement
      const ev = (type, [x, y]) => new PointerEvent(type, { clientX: x, clientY: y, pointerId: 1, button: type === 'pointermove' ? -1 : 0, buttons: type === 'pointerup' ? 0 : 1, pointerType: 'mouse', bubbles: true, cancelable: true })
      const capture = el.setPointerCapture
      el.setPointerCapture = () => {}
      el.dispatchEvent(ev('pointerdown', pts[0]))
      for (const p of pts.slice(1)) el.dispatchEvent(ev('pointermove', p))
      el.dispatchEvent(ev('pointerup', pts[pts.length - 1]))
      el.setPointerCapture = capture
    }, await Promise.all([[2, 0], ...circle(0, 0, 2, 1, 12)].map((p) => screen(page, ...p))))
    await page.waitForTimeout(300)
    check('1 コマの間に 1 周しても、近道にならない', close(value((await lines(page))[0]), [1.414, 0]), true)
    await page.locator('.branch-card .reset').click()
    l = await lines(page)
    check('枝を主値に戻す', [close(value(l[0]), [1.414, 0]), await page.locator('.complex-marks path[stroke="#7b2cbf"]').count(), await page.locator('.branch-card .reset').isDisabled()], [true, 0, true])
    // 囲まずに戻る
    await drag(page, [2, 0], circle(3, 0, 1, 1).map(([x, y]) => [6 - x, y]))
    l = await lines(page)
    check('囲まなければ同じ', [close(value(l[0]), [1.414, 0]), l[2]], [true, 'まだ 1 周していません'])
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 分岐点(browser, check, shot) {
    const page = await start(browser, '\\sqrt{z^2-1}')
    await press(page, 0, 0)
    await drag(page, [0, 0], [[2, 0]], 6)
    let l = await lines(page)
    check('分岐点の上を通ったら止まる', [l[0], l[2]], ['続けた値: ありません', '√ の中が 0 になる点 1 の上か、すぐ近くを通ったので、続けられません'])
    check('主値は出す', close(value(l[1]), [1.732, 0]), true)
    check('▶ は押せない・戻すは押せる', [await page.locator('.branch-card .play').isDisabled(), await page.locator('.branch-card .reset').isDisabled()], [true, false])
    await shot(page, 'stopped')
    await drag(page, [2, 0], [[2, 1], [3, 1]], 4)
    check('その後に動かしても、値を出さない', (await lines(page))[0], '続けた値: ありません')
    await page.locator('.branch-card .reset').click()
    check('戻すと、また続ける', /続けた値と同じ/.test((await lines(page))[1]), true)
    await press(page, 2, 0)
    await drag(page, [2, 0], circle(0, 0, 2, 1))
    l = await lines(page)
    check('±1 の両方を囲むと戻る', [close(value(l[0]), [1.732, 0]), l[2].split('、').sort()], [true, ['1 のまわりを左回りに 1 周', '−1 のまわりを左回りに 1 周']])
    await press(page, 3, 0)
    await press(page, 2, 0)
    await drag(page, [2, 0], circle(1, 0, 1, 1))
    l = await lines(page)
    check('片方だけなら符号が変わる', [close(value(l[0]), [-1.732, 0]), l[2]], [true, '1 のまわりを左回りに 1 周'])
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 再生と保存(browser, check, shot) {
    const page = await start(browser, 'f\\left(z\\right)=\\ln\\left(z\\right)')
    await press(page, 1, 0)
    const at = await places(page)
    const turn = async () => {
      await page.locator('.branch-card .play').click()
      await page.waitForFunction(() => document.querySelector('.branch-card .play').textContent === '▶', null, { timeout: 60000 })
      await page.waitForTimeout(100)
    }
    await turn()
    let l = await lines(page)
    check('▶ 1 周で 2πi', [l[0], l[2], l[3]], ['続けた値: f(z) = 6.283i', '0 のまわりを左回りに 1 周', 'ln: 主値 + 2πi の枝'])
    await turn()
    l = await lines(page)
    check('▶ 2 周で 4πi', [l[0], l[1]], ['続けた値: f(z) = 12.57i', '主値: f(z) = 0（続けた値と違います）'])
    check('▶ の前後で行の位置は同じ', await places(page), at)
    // 見方を替えても続いている
    await strip(page, '写像')
    await page.waitForTimeout(500)
    check('写像でも同じ値', (await lines(page))[0], '続けた値: f(z) = 12.57i')
    await shot(page, 'ln-map')
    await strip(page, '色')
    await page.waitForTimeout(700)
    await page.reload()
    await page.waitForFunction(() => !!window.__viewer)
    await ready(page)
    await page.waitForTimeout(700)
    check('開き直しても同じ', (await lines(page)).slice(0, 3), [l[0], l[1], '0 のまわりを左回りに 2 周'])
    await page.evaluate(() => document.querySelector('aside li.item button[aria-label*="削除"], aside li.item button[title*="削除"]').click())
    await page.waitForTimeout(300)
    check('消したら札も消える', await page.locator('.branch-card').count(), 0)
    await page.evaluate(() => document.querySelector('.undo-delete').click())
    await page.waitForTimeout(900)
    check('削除を戻しても同じ', (await lines(page))[0], l[0])
    // 3D でも道と値が残る
    await page.locator('button.mode-toggle').first().click()
    await page.waitForTimeout(900)
    check('3D でも同じ', [(await lines(page))[0], await page.locator('.complex-marks path[stroke="#7b2cbf"]').count()], [l[0], 1])
    await shot(page, 'ln-3d')
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 主値と一価(browser, check) {
    for (const [latex, want] of [['z^2+1', 'z = 2 → f(z) = 5'], ['\\operatorname{Log}z', 'z = 2 → f(z) = 0.6931'], ['\\overline{z}', 'z = 2 → f(z) = 2']]) {
      const page = await start(browser, latex)
      await press(page, 2, 0)
      await drag(page, [2, 0], circle(0, 0, 2, 1, 12))
      check(`${latex}: 札も道も出ない・値は今までどおり`, [await readout(page), await page.locator('.branch-card').count(), await page.locator('.complex-marks path[stroke="#7b2cbf"]').count()], [want, 0, 0])
      check(`${latex}: console の誤り`, page.errors, [])
      await page.context().close()
    }
  },
  async 逆像(browser, check, shot) {
    const page = await start(browser, 'z^3', '写像')
    await page.locator('.complex-card select').selectOption('2')
    await page.waitForTimeout(300)
    const at = await places(page)
    // 枠 ±2 の (1, 0)。軸の近くなので実軸の上に合う
    await aim(page, 0.5, 0.01)
    await page.waitForSelector('.preimage-card', { timeout: 30000 })
    let p = await pre(page)
    check('3 点', [/= (1|0\.99\d*|1\.0\d*) となる z: 3 点$/.test(p[0]), p[1], p[2].length], [true, '見えている範囲の全部（個数は確かめ済み）', 3])
    check('図の赤い点', [await page.locator('.complex-marks circle[fill="#d81b3c"]').count(), await page.locator('.planes circle.root').count()], [3, 3])
    check('札が出ても、下の札と行の位置は同じ', await places(page), at)
    await shot(page, 'cube-1')
    await aim(page, 0.01, -0.01)
    check('0 は 3 重', [(await pre(page))[0], (await pre(page))[2]], ['f(z) = 0 となる z: 1 点（重複度込みで 3）', ['0（3 重）']])
    await page.locator('.planes svg').last().focus()
    await page.keyboard.press('ArrowRight')
    await page.waitForTimeout(200)
    check('矢印キーで動く', (await pre(page))[0], 'f(z) = 0.1 となる z: 3 点')
    await page.reload()
    await page.waitForFunction(() => !!window.__viewer)
    await page.waitForSelector('.preimage-card', { timeout: 30000 })
    check('開き直しても同じ', (await pre(page))[0], 'f(z) = 0.1 となる z: 3 点')
    // 札が動いてから 0.35 秒までのクリックは、誤タップの守り（lib/tapGuard.ts）が捨てる
    await page.waitForTimeout(600)
    await page.locator('.preimage-card button').click()
    await page.waitForTimeout(200)
    check('× で消える・位置は同じ', [await page.locator('.preimage-card').count(), await page.locator('.complex-marks circle[fill="#d81b3c"]').count(), JSON.stringify(await places(page)) === JSON.stringify(at)], [0, 0, true])
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 逆像いろいろ(browser, check, shot) {
    for (const [latex, head, list] of [
      ['z^2+1', 'f(z) = 0 となる z: 2 点', ['i', '−i']],
      ['e^z', 'f(z) = 0 となる z: 無い', []],
      ['\\left|z\\right|^2-1', 'f(z) = 0 となる z: 点の一覧にできません', []],
      ['f\\left(z\\right)=\\sqrt{z}-1', 'f(z) = 0 となる z: 1 点', ['1']],
    ]) {
      const page = await start(browser, latex, '写像')
      await page.locator('.complex-card select').selectOption('2')
      await page.waitForTimeout(300)
      await aim(page, 0, 0)
      await page.waitForSelector('.preimage-card', { timeout: 30000 })
      const p = await pre(page)
      check(`${latex}: w = 0`, [p[0], p[2].sort()], [head, [...list].sort()])
      await shot(page, `pre-${latex.replace(/\W/g, '')}`)
      check(`${latex}: console の誤り`, page.errors, [])
      await page.context().close()
    }
    // スライダー a を動かすと、解も動く
    const page = await start(browser, ['a=1', 'z^2-a'], '写像')
    await page.locator('.complex-card select').selectOption('2')
    await page.waitForTimeout(300)
    await aim(page, 0, 0)
    check('a = 1', (await pre(page))[2].sort(), ['1', '−1'])
    await page.evaluate(() => { const r = document.querySelector('aside li.item input[type=range]'); r.value = '4'; r.dispatchEvent(new Event('input', { bubbles: true })) })
    await page.waitForTimeout(600)
    check('a = 4', (await pre(page))[2].sort(), ['2', '−2'])
    await page.context().close()
  },
  async 幅390(browser, check, shot) {
    const page = await open(browser, true)
    await type(page, '\\sqrt{z}')
    await page.waitForTimeout(1200)
    await strip(page, 'ℂ')
    await strip(page, '写像')
    await page.waitForTimeout(900)
    const at = await places(page)
    await press(page, 2, 2)
    check('390: 点を置いた前後で位置は同じ', await places(page), at)
    const inside = () => page.evaluate(() => { const v = document.querySelector('main.viewer').getBoundingClientRect(); const bar = document.querySelector('button.mode-toggle').getBoundingClientRect(); return [...document.querySelectorAll('.complex-dock > *')].map((e) => { const r = e.getBoundingClientRect(); return [r.left >= v.left, r.width < v.width / 2 + 1, r.top >= bar.bottom, r.bottom <= v.bottom] }).flat().every(Boolean) })
    check('390: 小さな窓は図の中・幅は半分まで', await inside(), true)
    const small = await page.evaluate(() => [...document.querySelectorAll('.branch-card button')].map((b) => { const r = b.getBoundingClientRect(); return r.width >= 44 && r.height >= 44 }))
    check('390: 指の幅', small, [true, true])
    await shot(page, 'm-branch')
    await aim(page, 0.5, 0.01)
    const p = await pre(page)
    check('390: 逆像', [/1 点$/.test(p[0]), p[2].length, await inside()], [true, 1, true])
    check('390: 逆像の前後で位置は同じ', await places(page), at)
    await shot(page, 'm-preimage')
    check('390: console の誤り', page.errors, [])
    await page.context().close()
  },
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true, args: ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  const todo = Object.entries(cases).filter(([name]) => name.includes(only))
  const work = async () => {
    for (let next = todo.shift(); next; next = todo.shift()) {
      const [name, run] = next
      const out = [`# ${name}`]
      const check = (what, got, want) => {
        const ok = JSON.stringify(got) === JSON.stringify(want)
        if (!ok) failures.push(`${name}: ${what}`)
        out.push(`${ok ? 'ok' : 'NG'}  ${what}${ok ? '' : `\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`}`)
      }
      const shot = async (page, file) => shots && (await page.screenshot({ path: `${shots}/${file}.png` }))
      try {
        await run(browser, check, shot)
      } catch (e) {
        failures.push(name)
        out.push(`NG  ${name}: ${e.message.split('\n').slice(0, 3).join(' ')}`)
      }
      console.log(out.join('\n'))
    }
  }
  try {
    await Promise.all([work(), work(), work()])
  } finally {
    await browser.close()
  }
  console.log(failures.length ? `失敗 ${failures.length} 件: ${failures.join(' / ')}` : 'すべて成功')
  process.exit(failures.length ? 1 : 0)
})()
