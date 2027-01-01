// 「元に戻す」「やり直す」（src/App.svelte・src/lib/history.ts）を、Chrome で実際に操作して確かめる。
//
//   node scripts/check-undo.cjs [--base http://localhost:5191] [--shots 絵を置く所] [--only 名前の一部,名前の一部] [--samples 題の一部,… | --every 個数ごと,何個目から]
//
// 1 つの操作ごとに、段が 1 つ増えること・戻すと、保存する状態（共有リンクと同じ中身）と行の答えと図の頂点が前と同じこと・
// やり直すと後と同じことを見る。段にならない操作（視点・画面の移動・札や設定を開く）も見る。
// 断面・回転・次元・切る向き・射影と断面の札、スライダー（つまみ・▶・範囲・刻み）、色・濃さ・行の消す・足す・並べ替え、サンプル、キー、幅 390。
// 開発サーバーは別に立てておく。画面の無い所では xvfb-run -a を前に付ける。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const only = opt('--only', '').split(',')
const failures = []
const check = (name, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    期待: ${JSON.stringify(want)}\n    結果: ${JSON.stringify(got)}`}`)
}

async function open(browser, mobile) {
  const page = await (await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true } : { viewport: { width: 1000, height: 760 } })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/', { timeout: 60000 })
  await ready(page)
  return page
}
async function ready(page) {
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
}
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside li.item math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(150)
  // 計算機が混んでいると、最初の答えは 1 秒より後に出る。スライダーの行（答えの文が無い）は、つまみが出るまで
  await page.waitForFunction((l) => {
    const li = [...document.querySelectorAll('aside li.item')].find((e) => e.querySelector('math-field')?.value === l)
    return !li || li.querySelector('.info, .error, .value, input[type=range]')
  }, latex, { timeout: 30000 }).catch(() => {})
}
/** 今の保存する状態・行の文・図の頂点。落ち着く（計算が終わって 0.6 秒変わらない）まで待つ */
async function look(page) {
  let last = ''
  for (let same = 0, k = 0; same < 3 && k < 100; k++) {
    const now = await page.evaluate(() => {
      window.dispatchEvent(new Event('pagehide'))
      const id = localStorage.getItem('graphploter:current')
      const raw = Object.entries(localStorage).find(([key, v]) => id && key.includes(id) && v.includes('"items"'))?.[1]
      const sort = (v) => (Array.isArray(v) ? v.map(sort) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).filter(([, x]) => x !== undefined).sort(([a], [b]) => (a < b ? -1 : 1)).map(([key, x]) => [key, sort(x)])) : v)
      const state = sort(JSON.parse(raw ?? 'null'))
      for (const it of state?.items ?? []) if (it.shadow) { delete it.shadow.open; if (!Object.keys(it.shadow).length) delete it.shadow }
      for (const f of state?.folders ?? []) delete f.collapsed
      const said = [...document.querySelectorAll('aside li.item')].map((li) => {
        const copy = li.cloneNode(true)
        copy.querySelectorAll('.kind-ghost, .ms').forEach((g) => g.remove())
        return [...copy.querySelectorAll('.info, .error, .value')].map((e) => e.textContent.replace(/\s+/g, ' ').replace(/[\d.]+ ms/, '').trim()).join(' | ')
      })
      const marks = [...window.__viewer.plots].map(([id, p]) => {
        // 自動の切り替えで GPU が描いている面は、メッシュを隠している
        if (window.__viewer.gpu3dShown(id)) return 'gpu'
        let [n, sum] = [0, 0]
        const seen = new Set()
        const visit = (o) => {
          if (!o || seen.has(o) || o.visible === false) return
          seen.add(o)
          const a = o.geometry?.attributes?.instanceStart ?? o.geometry?.attributes?.position
          if ((o.isMesh || o.isLine || o.isPoints) && a) {
            n += a.count
            for (let i = 0; i < a.array.length; i += 7) sum += Math.abs(a.array[i])
          }
          o.children?.forEach(visit)
        }
        for (const key of Object.keys(p)) if (p[key]?.isObject3D) visit(p[key])
        return `${n}:${sum.toPrecision(5)}`
      }).sort()
      return { state, said, marks, busy: document.querySelector('aside').innerText.includes('計算中') || window.__check?.idle?.() === false }
    })
    const text = JSON.stringify(now)
    same = !now.busy && text === last ? same + 1 : 0
    last = text
    await page.waitForTimeout(200)
  }
  return JSON.parse(last)
}
const steps = (page) => page.evaluate(() => {
  const n = (s) => Number(/残り (\d+) 段/.exec(document.querySelector(s)?.title ?? '')?.[1] ?? 0)
  return [n('.undo-delete'), n('.undo-redo')]
})
const said = (page) => page.evaluate(() => document.querySelector('.undo-note')?.textContent ?? '')
/** 違う所だけ */
const gap = (a, b, path = '') => {
  if (JSON.stringify(a) === JSON.stringify(b)) return []
  // 図の頂点の和は、軸の目盛りや破線の分だけ揺れる
  if (path.startsWith('/marks/') && a && b) {
    // メッシュと GPU のどちらで描くかは計算の時間で決まる。片方が GPU なら、もう片方に図があればよい
    if (a === 'gpu' || b === 'gpu') return [a, b].some((x) => x.startsWith('0:')) ? [`${path}: ${a} → ${b}`] : []
    const [[n, s], [m, t]] = [a, b].map((x) => x.split(':').map(Number))
    if (n === m && Math.abs(s - t) <= 5e-3 * Math.abs(s)) return []
  }
  if (a && b && typeof a === 'object' && typeof b === 'object') return [...new Set([...Object.keys(a), ...Object.keys(b)])].flatMap((k) => gap(a[k], b[k], `${path}/${k}`))
  return [`${path}: ${JSON.stringify(a)?.slice(0, 90)} → ${JSON.stringify(b)?.slice(0, 90)}`]
}
const blur = (page) => page.evaluate(() => document.activeElement?.blur())
const undo = async (page) => { await blur(page); await page.keyboard.press('Control+z'); await page.waitForTimeout(120) }
const redo = async (page) => { await blur(page); await page.keyboard.press('Control+Shift+z'); await page.waitForTimeout(120) }

/** 操作 act が 1 段になり、戻す・やり直すをくり返しても同じ。note は戻したときの文（正規表現） */
async function one(page, name, act, note) {
  const before = await look(page)
  const [n] = await steps(page)
  await act()
  await page.waitForTimeout(450)
  const after = await look(page)
  check(`${name}: 1 段`, [(await steps(page))[0] - n, gap(before.state, after.state).length > 0], [1, true])
  await undo(page)
  const text = await said(page)
  check(`${name}: 「${text}」`, note.test(text), true)
  check(`${name}: 戻すと前と同じ`, gap(await look(page), before), [])
  await redo(page)
  check(`${name}: やり直すと後と同じ`, gap(await look(page), after), [])
  await undo(page)
  await redo(page)
  await undo(page)
  check(`${name}: くり返しても同じ`, [gap(await look(page), before), (await steps(page))[0] - n], [[], 0])
  await redo(page)
}
/** 操作 act は段にならない */
async function none(page, name, act) {
  await look(page)
  const n = await steps(page)
  await act()
  await page.waitForTimeout(900)
  check(`${name}: 段にならない`, await steps(page), n)
}
/** スライダーを、つまんで動かす（いくつもの値を通る） */
async function drag(page, selector, to) {
  const el = page.locator(selector).first()
  await el.scrollIntoViewIfNeeded()
  const b = await el.boundingBox()
  const x = (t) => b.x + 8 + (b.width - 16) * t
  const now = await el.evaluate((r) => (r.valueAsNumber - r.min) / (r.max - r.min))
  await page.mouse.move(x(now), b.y + b.height / 2)
  await page.mouse.down()
  for (let k = 1; k <= 6; k++) {
    await page.mouse.move(x(now + ((to - now) * k) / 6), b.y + b.height / 2)
    await page.waitForTimeout(90) // 途中で、まとめる時間（350 ms）より長く動かす
  }
  await page.mouse.up()
}
async function settings(page, cat) {
  if (!(await page.locator('.settings-toggle[aria-expanded="true"]').count())) await page.evaluate(() => [...document.querySelectorAll('.settings-toggle')].at(-1).click())
  await page.waitForTimeout(150)
  await page.evaluate(() => document.querySelector('button.back')?.click())
  await page.waitForTimeout(150)
  await page.evaluate((c) => [...document.querySelectorAll('button.cat')].find((b) => b.textContent.includes(c)).click(), cat)
  await page.waitForTimeout(200)
}
const click = (page, sel, text = '') => page.evaluate(([s, t]) => {
  const b = [...document.querySelectorAll(s)].find((x) => x.textContent.includes(t))
  if (!b) throw new Error(`押す所が無い: ${s} ${t}`)
  b.click()
}, [sel, text])
/** 文字がちょうど text のボタン（サンプルの題は除く） */
const exact = (page, text) => page.evaluate((t) => [...document.querySelectorAll('button:not(.chip)')].find((x) => x.textContent.trim() === t).click(), text)
const shot = async (page, name) => { if (shots) await page.screenshot({ path: `${shots}/${name}.png` }) }
async function done(page) {
  check('console の誤り', page.errors, [])
  await page.context().close()
}

const BALL = 'x^2+y^2+z^2+w^2=4'
const TESTS = {
  async 断面(browser) {
    const page = await open(browser)
    await type(page, BALL)
    await settings(page, '次元')
    await one(page, '次元 4', () => click(page, 'button[aria-label="次元を増やす"]'), /3 次元に戻しました/)
    await one(page, '断面 w', () => drag(page, 'input[aria-label="w の値"]', 0.62), /断面 w = 0 に戻しました/)
    await one(page, '見せる座標', () => page.locator('select[aria-label="w の表示"]').selectOption({ index: 0 }), /見せる座標を x, y, z に戻しました/)
    await settings(page, '回転')
    await one(page, '回転 xw', () => drag(page, 'input[aria-label="xw 平面の回転角"]', 0.7), /回転 xw = 0° に戻しました/)
    await none(page, '視点を回す', async () => {
      await page.mouse.move(600, 600); await page.mouse.down(); await page.mouse.move(700, 640, { steps: 4 }); await page.mouse.up()
    })
    await shot(page, 'undo-slice')
    await done(page)
  },
  async 範囲(browser) {
    const page = await open(browser)
    await type(page, 'x^2+y^2+z^2=4')
    await settings(page, '表示範囲')
    await one(page, '範囲の欄', async () => {
      const f = page.locator('[aria-label="x の最大値"]:visible').first()
      await f.click(); await page.keyboard.press('Control+a'); await page.waitForTimeout(300); await page.keyboard.press('End'); await page.keyboard.press('Backspace'); await page.waitForTimeout(1500); await blur(page)
    }, /表示範囲 x を −10 〜 10 に戻しました/)
    await one(page, '2D', () => page.locator('button.mode-toggle').click(), /3D 表示に戻しました/)
    await one(page, '切り口', () => exact(page, '切り口'), /2D 表示を投影に戻しました/)
    await one(page, '切る向き', () => exact(page, 'yz'), /切る向きを xy 平面に戻しました/)
    await click(page, 'button[aria-label="設定を閉じる"]')
    await one(page, '切る位置', () => drag(page, 'input[type=range][aria-label^="断面の位置"]', 0.6), /断面 x = 0 に戻しました/)
    await none(page, '2D の画面をずらす', async () => {
      await page.mouse.move(600, 400); await page.mouse.wheel(0, -300); await page.waitForTimeout(400)
    })
    await shot(page, 'undo-flat')
    await done(page)
  },
  async 積分の範囲(browser) {
    const page = await open(browser)
    await type(page, String.raw`\iint_{D}x^2dxdy`)
    await look(page)
    const field = () => page.locator('aside li.item .region math-field').first()
    const write = (v) => async () => {
      await field().evaluate((f, v) => { f.value = v; f.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true })) }, v)
      await page.waitForTimeout(400)
      await blur(page)
    }
    // 空の欄（保存する状態には残らない）から書いて戻すと、また空
    await write('')()
    await one(page, '範囲の式', write('x^2+y^2<1'), /積分の範囲を戻しました/)
    await undo(page)
    check('範囲の欄は空', await field().evaluate((f) => f.value), '')
    await done(page)
  },
  async 札(browser) {
    const page = await open(browser)
    await type(page, BALL)
    await page.locator('aside button', { hasText: '次元を 4 にする' }).first().evaluate((b) => b.click())
    await page.waitForSelector('.shadow-open', { state: 'attached', timeout: 20000 })
    const titles = () => page.evaluate(() => [...document.querySelectorAll('.shadow-card .title')].map((e) => e.innerText))
    await none(page, '札を開く', () => click(page, '.shadow-open'))
    await look(page)
    const first = await titles()
    await one(page, '札のスライダー', () => drag(page, '.shadow-card input[type=range]', 0.7), /断面 w = 0 に戻しました/)
    await undo(page)
    await page.waitForTimeout(1200)
    check('戻すと、札の題も前と同じ', await titles(), first)
    await one(page, '斜めに切る', () => click(page, '.shadow-card button', '斜めに切る'), /射影と断面の札を戻しました/)
    const leaning = await titles()
    await undo(page)
    await page.waitForTimeout(1200)
    check('斜めを戻すと、札の題も前と同じ', [await titles(), leaning.join() !== first.join()], [first, true])
    await one(page, '札の ▶', async () => {
      await click(page, '.shadow-card button.play'); await page.waitForTimeout(2500); await click(page, '.shadow-card button.play')
    }, /断面 w = 0 に戻しました/)
    await shot(page, 'undo-card')
    await done(page)
  },
  async スライダー(browser) {
    const page = await open(browser)
    for (const l of ['a=3', 'y=ax']) await type(page, l)
    await look(page)
    const a = 'aside input[aria-label="a の値"]'
    await one(page, 'つまみ', () => drag(page, a, 0.3), /a = 3 に戻しました/)
    await undo(page)
    await one(page, '▶', async () => {
      await click(page, 'aside button[aria-label="a を自動で動かす"]'); await page.waitForTimeout(1300); await click(page, 'aside button[aria-label="a を止める"]')
    }, /a = 3 に戻しました/)
    await undo(page)
    // 動いている間に押す: 止めて、▶ の前へ
    const still = await look(page)
    const [n] = await steps(page)
    await click(page, 'aside button[aria-label="a を自動で動かす"]')
    await page.waitForTimeout(1100)
    check('再生中は数えない', (await steps(page))[0], n)
    await undo(page)
    check('再生中に戻す: 止まって、始める前', [gap(await look(page), still), (await steps(page))[0]], [[], n])
    const bound = async (label, v) => {
      await page.locator(`aside [aria-label="${label}"]`).first().click()
      await page.keyboard.press('Control+a')
      await page.keyboard.type(v, { delay: 450 }) // 間をあけて打っても 1 段
      await blur(page)
    }
    await one(page, '範囲', () => bound('a の最大値', '20'), /a の範囲を −10 〜 10 に戻しました/)
    await one(page, 'キー', async () => {
      await page.locator(a).focus(); for (let k = 0; k < 4; k++) await page.keyboard.press('ArrowRight')
    }, /a = 3 に戻しました/)
    await shot(page, 'undo-slider')
    await done(page)
  },
  async 行(browser) {
    const page = await open(browser)
    for (const l of ['z=x^2-y^2', 'y=x']) await type(page, l)
    await look(page)
    await none(page, '⚙ を開く', () => click(page, 'aside li.item button[aria-label*="設定"]'))
    await one(page, '濃さ', () => drag(page, 'input[aria-label="面の濃さ"]', 0.4), /行 1 の濃さを 100% に戻しました/)
    await none(page, '色の表を開く', () => click(page, '.row-settings .swatch.current'))
    await one(page, '色', () => page.locator('.row-settings button[aria-label^="#"]').nth(4).evaluate((b) => b.click()), /行 1 の色を戻しました/)
    await click(page, 'button', '式一覧')
    await one(page, '非表示', () => page.locator('aside li.item .swatch').first().evaluate((b) => b.click()), /行 1 を表示に戻しました/)
    await undo(page)
    await one(page, '消す', () => click(page, 'aside li.item button[aria-label*="削除"]'), /消した行を戻しました/)
    await undo(page)
    await one(page, '並べ替え', async () => {
      await page.locator('aside li.item [aria-label*="を動かす"]').first().focus(); await page.keyboard.press('Alt+ArrowDown')
    }, /並びを戻しました/)
    await undo(page)
    await one(page, '打ち直す', async () => {
      await page.locator('aside li.item math-field').nth(1).click(); await page.keyboard.press('End'); await page.keyboard.type('+1', { delay: 250 }); await blur(page)
    }, /行 2 の式を戻しました/)
    // 全部戻す・全部やり直す
    const end = await look(page)
    const [n] = await steps(page)
    for (let k = 0; k < n; k++) await undo(page)
    check('全部戻すと、ボタンは押せない', [await steps(page), await page.locator('.undo-delete').isDisabled()], [[0, n], true])
    for (let k = 0; k < n; k++) await redo(page)
    check('全部やり直すと同じ', gap(await look(page), end), [])
    await done(page)
  },
  async 見せ方(browser) {
    const page = await open(browser)
    for (const l of [String.raw`(\cos t,\sin t,\frac{t}{5})`, String.raw`\int_0^2x^2dx`]) await type(page, l)
    await look(page)
    await one(page, '媒介変数の範囲', async () => {
      await page.locator('aside [aria-label="t の最大値"]').first().click(); await page.waitForTimeout(200)
      await page.keyboard.press('End'); await page.keyboard.type('+1', { delay: 60 }); await page.waitForTimeout(200); await blur(page)
    }, /行 1 の範囲を戻しました/)
    // 積分だけの行は、図を出して始まる
    const bar = 'aside input[aria-label^="積分の図の進み具合"]'
    await page.waitForSelector(bar, { state: 'attached', timeout: 20000 })
    await one(page, '積分の進み具合', () => drag(page, bar, 0.4), /積分の図を戻しました/)
    await one(page, '積分の図を消す', () => click(page, 'aside li.item button', '積分を描く'), /積分の図を戻しました/)
    await done(page)
  },
  async キー(browser) {
    const page = await open(browser)
    await type(page, 'a=3')
    await look(page)
    await drag(page, 'aside input[aria-label="a の値"]', 0.3)
    await page.waitForTimeout(500)
    const field = page.locator('aside li.item math-field').first()
    const value = () => field.evaluate((f) => f.value)
    const slid = await value()
    await field.click()
    await page.keyboard.press('End')
    await page.keyboard.type('5')
    const typed = await value()
    const [n] = await steps(page)
    await page.keyboard.press('Control+z')
    check('欄に打った字は、欄が先', [typed !== slid, await value(), (await steps(page))[0]], [true, slid, n])
    await page.keyboard.press('Control+z')
    await page.waitForTimeout(300)
    check('欄に戻す物が無ければ、アプリの段', [await value(), await said(page)], ['a=3', 'a = 3 に戻しました'])
    await page.keyboard.press('Control+z')
    await page.waitForTimeout(100)
    check('打つ前の空の欄へは、行を足した段', (await steps(page))[0], 0)
    await redo(page)
    await blur(page)
    await page.keyboard.press('Meta+Shift+z')
    await page.waitForTimeout(300)
    check('⌘⇧Z', await value(), slid)
    await page.keyboard.press('Meta+z')
    await page.waitForTimeout(300)
    check('⌘Z', await value(), 'a=3')
    await done(page)
  },
  async サンプル(browser) {
    const page = await open(browser)
    for (const l of ['q=2', 'z=qxy']) await type(page, l)
    await look(page)
    await page.evaluate(() => document.querySelectorAll('aside details').forEach((d) => (d.open = true)))
    await page.waitForTimeout(300)
    const names = await page.evaluate(() => [...document.querySelectorAll('aside button.chip')].map((b) => b.textContent.trim()))
    console.log('    サンプル:', names.length)
    // --samples 題の一部,… か、--every 40,3（40 個ごとに、3 個目から）
    const [every, from] = opt('--every', '0,0').split(',').map(Number)
    const wanted = every ? names.filter((_, k) => k % every === from) : opt('--samples', '4次元,座標面,回転').split(',')
    for (const w of wanted) {
      const label = names.find((s) => s.includes(w))
      if (!label) { check(`サンプル ${w} がある`, false, true); continue }
      const before = await look(page)
      const [n] = await steps(page)
      await page.evaluate((l) => [...document.querySelectorAll('aside button.chip')].find((b) => b.textContent.trim() === l).click(), label)
      await page.waitForTimeout(2500)
      // 名前がぶつかると新しいグラフで開く（前のグラフの、前の段は残らない）
      const fresh = await page.evaluate(() => !!document.querySelector('.sample-notice') || !document.querySelector('.undo-delete'))
      if (fresh) await page.waitForSelector('.undo-delete', { timeout: 20000 })
      check(`${label.slice(0, 30)}: 1 段`, (await steps(page))[0], fresh ? 1 : n + 1)
      await undo(page)
      await ready(page)
      if (fresh) await page.waitForTimeout(1500)
      const got = await look(page)
      check(`${label.slice(0, 30)}: 1 回で前に戻る`, [(await steps(page))[0], gap(got, before)], [fresh ? 0 : n, []])
    }
    await done(page)
  },
  async 別のグラフ(browser) {
    const page = await open(browser)
    await type(page, 'q=2')
    await look(page)
    // 名前がぶつかるサンプルは、新しいグラフで開く
    await page.evaluate(() => document.querySelectorAll('aside details').forEach((d) => (d.open = true)))
    for (const l of ['f(x)=7x', 'g(x)=5x', 'A=9', 'a=77']) { await click(page, 'button.add', '式を追加'); await type(page, l) }
    const before = await look(page)
    const id = await page.evaluate(() => localStorage.getItem('graphploter:current'))
    const n = await page.locator('aside button.chip').count()
    let moved = false
    for (let k = 0; k < n && k < 40 && !moved; k++) {
      await page.locator('aside button.chip').nth(k).evaluate((b) => b.click())
      await page.waitForTimeout(700)
      moved = (await page.evaluate(() => localStorage.getItem('graphploter:current'))) !== id
      if (!moved) { await undo(page); await page.waitForTimeout(200) }
    }
    check('新しいグラフで開いた', moved, true)
    await ready(page)
    await page.waitForTimeout(1500)
    check('段は 1 つ', await steps(page), [1, 0])
    await undo(page)
    await page.waitForTimeout(1500)
    await ready(page)
    const back = await look(page)
    check('1 回で前のグラフへ', [await page.evaluate(() => localStorage.getItem('graphploter:current')) === id, gap(back.state, before.state), /開く前に戻しました/.test(await said(page))], [true, [], true])
    check('やり直せる', await steps(page), [0, 1])
    await done(page)
  },
  async 幅390(browser) {
    const page = await open(browser, true)
    const head = () => page.evaluate(() => ['aside header', 'aside .list'].map((s) => { const r = document.querySelector(s).getBoundingClientRect(); return [r.top, r.height && s.endsWith('header') ? r.height : 0] }))
    const still = await head()
    for (const l of ['a=3', 'y=ax']) await type(page, l)
    await look(page)
    const at = () => page.evaluate(() => [...document.querySelectorAll('aside header button')].map((b) => { const r = b.getBoundingClientRect(); return [Math.round(r.left), Math.round(r.right), Math.round(r.top)] }))
    await page.waitForSelector('aside input[aria-label="a の値"]', { state: 'attached', timeout: 30000 })
    const slide = (v) => page.evaluate((v) => { const r = document.querySelector('aside input[aria-label="a の値"]'); r.value = v; r.dispatchEvent(new Event('input', { bubbles: true })) }, v)
    for (const v of [4, 5, 6]) { await slide(v); await page.waitForTimeout(600) }
    const first = await at()
    await page.locator('.undo-delete').tap()
    await page.waitForTimeout(400)
    const second = await at()
    check('↶ の位置は同じ', second[0], first[0])
    check('右端のボタンの位置は同じ', second.at(-1), first.at(-1))
    check('題がボタンに替わっても、見出しと一覧の位置は同じ', await head(), still)
    await shot(page, 'undo-390')
    await page.locator('.undo-redo').tap()
    await page.waitForTimeout(300)
    check('↷', await said(page), 'a = 6 にやり直しました')
    check('はみ出さない', await page.evaluate(() => [...document.querySelectorAll('aside header *, .undo-note')].filter((e) => { const r = e.getBoundingClientRect(); return r.right > innerWidth + 0.5 || r.left < -0.5 }).map((e) => e.className)), [])
    await done(page)
  },
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false })
  try {
    for (const [name, f] of Object.entries(TESTS)) {
      if (!only.some((o) => name.includes(o))) continue
      console.log(`-- ${name}`)
      await f(browser)
    }
  } finally {
    await browser.close()
  }
  console.log(failures.length === 0 ? '全部 OK' : `${failures.length} 件失敗: ${failures.join('、')}`)
  process.exitCode = failures.length === 0 ? 0 : 1
})()
