// 射影と断面を行き来する（src/lib/shadowWalk.ts・ShadowCard.svelte）を、手元の Chrome で実際に操作して確かめる。値は手計算と比べる。
//
//   node scripts/check-shadow-walk.cjs [--base http://localhost:5191] [--only 関係|広い|点|再生|つながり|斜め|連立|整数|範囲|保存|戻る|前の図|鍵盤|幅] [--shots 絵を置く所]
//
//   関係: = ≤ < の球の、中心・縁・外の上の値と、w = 1・w = 2 の断面を、札の字まで。式を何倍しても、近い 2 つの値も
//   広い: 影が全体に広がる式（w だけの式・外側・半分の空間）。図が無くても、押した所の答えは式から
//   点:   影の点 → 隠れた値の一覧 → 断面がその値へ動く。縁は 1 つ、外は 0 個、≤ は区間、< は端を含まない。断面の点 → 影の同じ点
//   再生: 形の変わる値で止まる。空の所も通る
//   つながり: つながり方が変わる式と、変わらない式
//   斜め: 斜めの向きと、5 次元（組の値へ動く）
//   連立: 不等式を連ねた行・等式 2 本の行。どの条件にも合う値だけを答え、合わせられない行では答えない
//   整数: 整数の条件の断面・影・点の上の値と、断面が表示範囲の外にあるとき、5 次元の小数の断面
//   範囲: 断面の値の範囲（スライダーの両端）を書き換える。範囲と行を急いで替えても、前の範囲・ほかの行の値が残らない。範囲にできない組・保存・式で書いた端
//   戻る: 選んだ点と「斜めに切る」の向きが、読み込み直し・行を消して戻すで戻る。前の版の保存データも開く
//   前の図: 新しい断面が届くまでの前の図に、その図の値を書く。位置は動かない
//   保存: 原点でない点を中心にした、順序の替えられない 2 つの回転。計算エンジンの断面と札の値が合い、読み込み直しても同じ。遅れて届いた古い断面を出さない
//   鍵盤: キーボードだけで同じ操作。動きを減らす設定なら直ちに
//   幅:   390 と 320。押しても再生しても位置が動かない
// 開発サーバーは別に立てておく。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const only = opt('--only', '')
const shots = opt('--shots', '')
const failures = []
const check = (name, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`}`)
}
async function open(browser, tex, { width = 1280, height = 900, touch = false, calm = false } = {}) {
  const page = await (await browser.newContext({ viewport: { width, height }, hasTouch: touch, isMobile: touch, reducedMotion: calm ? 'reduce' : 'no-preference' })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/', { timeout: 120000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, tex)
  const up = page.locator('aside button', { hasText: /次元を \d にする/ })
  await up.first().waitFor({ timeout: 30000 })
  await up.first().evaluate((b) => b.click())
  await page.waitForSelector('.shadow-open', { state: 'attached', timeout: 30000 })
  await page.waitForTimeout(1500)
  await page.evaluate(() => document.querySelector('.shadow-open').click())
  await page.waitForSelector('.shadow-card')
  if (touch) {
    await page.evaluate(() => [...document.querySelectorAll('button')].find((b) => /キーボードを(閉|隠)/.test((b.getAttribute('aria-label') || '') + (b.title || '')))?.click())
    await page.waitForTimeout(900)
    await page.evaluate(() => document.querySelector('.shadow-card .size').click())
  }
  await still(page)
  return page
}
/** 札の図と式の行の高さが 1.2 秒変わらなくなるまで待つ */
async function still(page) {
  for (let same = 0, last = '', k = 0; same < 3 && k < 80; k++) {
    const now = await page.evaluate(() => [...document.querySelectorAll('.shadow-card canvas')].map((c) => c.toDataURL().length + (c.getAttribute('aria-description') ?? '')).join() + document.querySelector('.shadow-card .over')?.innerText + [...document.querySelectorAll('aside li.item')].map((e) => e.offsetHeight).join())
    same = now === last && !now.includes('計算中') ? same + 1 : 0
    last = now
    await page.waitForTimeout(400)
  }
}
const text = (page, s) => page.evaluate((s) => (document.querySelector(s)?.innerText ?? '').replace(/\s+/g, ' ').trim(), s)
const over = (page) => text(page, '.shadow-card .over')
const buttons = (page) => page.evaluate(() => [...document.querySelectorAll('.shadow-card .over .value')].map((b) => b.innerText))
const cutTitle = (page) => page.evaluate(() => [...document.querySelectorAll('.shadow-card .title')][1].innerText)
const note = (page) => page.evaluate(() => document.querySelectorAll('.shadow-card canvas')[1].getAttribute('aria-description') ?? '')
const shadowText = (page) => page.evaluate(() => document.querySelectorAll('.shadow-card canvas')[0].getAttribute('aria-description') ?? '')
const cutValue = (page) => page.evaluate(() => Number(document.querySelector('.shadow-card input[aria-label="断面の値"]').value))
const press = (page, sel, k = 0) => page.evaluate(([s, k]) => document.querySelectorAll(s)[k].click(), [sel, k])
/** 図 k（0 影・1 断面）の、幅・高さの割合の所を押す */
async function hit(page, k, x, y) {
  const b = await page.locator('.shadow-card canvas').nth(k).boundingBox()
  await page.mouse.click(b.x + b.width * x, b.y + b.height * y)
  await page.waitForTimeout(400)
  await page.waitForFunction(() => !document.querySelector('.shadow-card .over').innerText.includes('計算中'), null, { timeout: 60000 })
}
const slide = async (page, v) => {
  await page.evaluate((v) => { const r = document.querySelector('.shadow-card input[aria-label="断面の値"]'); r.value = v; r.dispatchEvent(new Event('input', { bubbles: true })) }, String(v))
  await still(page)
}
/** 選んだ点の色の画素が、影・断面の図にあるか */
const marks = (page) => page.evaluate(() => [...document.querySelectorAll('.shadow-card canvas')].map((c) => { const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data; let n = 0; for (let i = 0; i < d.length; i += 4) if (d[i] === 194 && d[i + 1] === 24 && d[i + 2] === 107) n++; return n > 8 }))
const point = async (page) => { const m = /^\(([^)]*)\)/.exec(await over(page)); return m ? m[1].split(',').map((v) => Number(v.trim().replace('−', '-'))) : null }
const places = (page) => page.evaluate(() => [...document.querySelectorAll('.shadow-card, .shadow-card .bar, .shadow-card .coords, .shadow-card .over, .shadow-card canvas, .shadow-card .title, .shadow-card .bar > *, aside li.item, aside .shadow-open')].map((e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, e.matches('.shadow-open') ? 0 : r.width, r.height].map(Math.round).join() }))
const near = (a, b, eps = 0.004) => Math.abs(a - b) <= eps
/** 終わりまで再生し、値と文を記録する。止まっていた値（0.7 秒より長く同じ）も */
async function playAll(page, start = () => press(page, '.shadow-card .play')) {
  await page.evaluate(() => {
    window.__log = []
    const see = () => {
      const card = document.querySelector('.shadow-card')
      window.__log.push([performance.now(), Number(card.querySelector('input[aria-label="断面の値"]').value), card.querySelectorAll('canvas')[1].getAttribute('aria-description') ?? '', card.querySelector('.over').innerText.replace(/\s+/g, ' ').trim()])
      window.__see = requestAnimationFrame(see)
    }
    see()
  })
  await start()
  await page.waitForFunction(() => document.querySelector('.shadow-card .play').innerText.includes('❚'), null, { timeout: 5000 })
  await page.waitForFunction(() => document.querySelector('.shadow-card .play').innerText.includes('▶'), null, { timeout: 90000, polling: 100 })
  const log = await page.evaluate(() => { cancelAnimationFrame(window.__see); return window.__log })
  // 下の端へ戻って動き出してから
  const low = Math.min(...log.map((l) => l[1]))
  const moving = log.slice(log.findIndex((l) => l[1] === low))
  const held = []
  for (let i = 0, j = 0; i < moving.length; i = j) {
    for (j = i; j < moving.length && moving[j][1] === moving[i][1]; j++);
    if (j < moving.length && i > 0 && moving[j - 1][0] - moving[i][0] > 700) held.push({ v: moving[i][1], say: moving[j - 1][3], note: moving[j - 1][2] })
  }
  return { log: moving, held }
}

const parts = {
  関係: async (browser) => {
    // 影の円の半径は、図の幅の 1/3.24。縁の 1 画素ほど内側を押す
    const r = 0.99 / 3.24
    const sphere = 'x^2+y^2+z^2+w^2'
    const tail = async (p) => (await over(p)).replace(/^\([^)]*\) の上: /, '').replace(/ (?=（)/g, '')
    const point1 = ['1 点', '断面 w = 1 — 1 点 (0, 0, 0) だけ']
    for (const [tex, middle, rim, one] of [
      [`${sphere}=1`, 'w = −1 1（2 点）', 'w = 0（1 点・縁で重なる）', point1],
      [`${sphere}\\le1`, '−1 ≤ w ≤ 1（区間・端を含む）', 'w = 0（1 点・縁で重なる）', point1],
      [`${sphere}<1`, '−1 < w < 1（区間・端を含まない）', 'ここには重なっていない（空。縁は含まない）', ['この範囲では空', null]],
      // 右辺と左辺を入れ替えて、10⁶ 倍しても同じ
      [`1000000>1000000(${sphere})`, '−1 < w < 1（区間・端を含まない）', 'ここには重なっていない（空。縁は含まない）', ['この範囲では空', null]],
    ]) {
      const p = await open(browser, tex)
      const at = await places(p)
      await hit(p, 0, 0.5, 0.5)
      check(`${tex}: 中心の上`, await tail(p), middle)
      check(`${tex}: 今の断面 w = 0 の印`, await marks(p), [true, !tex.endsWith('=1')])
      await hit(p, 0, 0.5 + r * 0.8, 0.5 + r * 0.6)
      check(`${tex}: 縁の上`, await tail(p), rim)
      await slide(p, 1)
      check(`${tex}: w = 1 の断面`, [await note(p), one[1] && (await text(p, '.shadow-open'))], one)
      await slide(p, 2)
      check(`${tex}: w = 2 の断面`, await note(p), 'この範囲では空')
      check(`${tex}: 位置と誤り`, [await places(p), p.errors], [at, []])
      if (shots) await p.screenshot({ path: `${shots}/walk-op.png` })
      await p.context().close()
    }
    // 近い 2 つの値と、届かない小さな隙間
    for (const [tex, want] of [
      ['x^2+y^2+z^2+(w-0.02)(w-0.03)=0', 'w = 0.02 0.03（2 点）'],
      ['x^2+y^2+z^2+(w-0.02)(w-0.03)\\le0', '0.02 ≤ w ≤ 0.03（区間・端を含む）'],
    ]) {
      const p = await open(browser, tex)
      await hit(p, 0, 0.5, 0.5)
      check(tex, await over(p).then((t) => t.replace(/^\([^)]*\) の上: /, '').replace(/ (?=（)/g, '')), want)
      await p.context().close()
    }
  },
  広い: async (browser) => {
    const notes = (p) => p.evaluate(() => [...document.querySelectorAll('.shadow-card canvas')].map((c) => c.getAttribute('aria-description') ?? ''))
    const tail = async (p) => (await over(p)).replace(/^\([^)]*\) の上: /, '').replace(/ (?=[（、])/g, '')
    for (const [tex, blank, says, one, two] of [
      ['w^2<1', ['すべての点を含む', 'すべての点を含む'], '−1 < w < 1（区間・端を含まない）', 'この範囲では空', 'この範囲では空'],
      ['w^2\\le1', ['すべての点を含む', 'すべての点を含む'], '−1 ≤ w ≤ 1（区間・端を含む）', 'すべての点を含む', 'この範囲では空'],
      ['x^2+y^2+z^2+w^2\\ge1', ['すべての点を含む', ''], 'w ≤ −1、 1 ≤ w（2 つの区間・端を含む。−5 〜 5 で調べた）', 'すべての点を含む', 'すべての点を含む'],
    ]) {
      const p = await open(browser, tex)
      const at = await places(p)
      check(`${tex}: 図の無いわけ`, await notes(p), blank)
      await hit(p, 0, 0.5, 0.5)
      check(`${tex}: 真ん中の上`, await tail(p), says)
      if (one !== null) {
        await slide(p, 1)
        check(`${tex}: w = 1`, await note(p), one)
      }
      await slide(p, 2)
      check(`${tex}: w = 2`, await note(p), two)
      check(`${tex}: 位置と誤り`, [await places(p), p.errors], [at, []])
      await p.context().close()
    }
    // 条件を連ねた行は、影の図を作れない。分からないものを「重なっていない」と言わない（x = 0 の上には w = 0 がある）
    {
      const p = await open(browser, '\\lvert w\\rvert\\le2,\\ x=w^2')
      await hit(p, 0, 0.5, 0.5)
      const says = await over(p)
      check('影の図が無い行: 重ならないとは言わない', [says.includes('重なっていない'), says.length > 0, p.errors], [false, true, []])
      await p.context().close()
    }
    // x + w < 1 の影は x < 6。境目の内側の点の上は w < 1 − x
    const half = await open(browser, 'x+w<1')
    await hit(half, 0, 0.5, 0.5)
    const [x] = await point(half)
    const v = (await buttons(half)).map((t) => { const [a, b = 1] = t.replace('約 ', '').replace('−', '-').split('/').map(Number); return a / b })
    check('x + w < 1: 押した点の上は w < 1 − x', [x < 6, v.length === 1 && near(v[0], 1 - x), (await tail(half)).startsWith('w < ')], [true, true, true])
    await half.context().close()
    // w² = 1: 断面は、w = ±1 なら全部、ほかは空。4 次元の行を先に置く
    const eq = await open(browser, 'x+w=9')
    await eq.evaluate(() => { const f = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === ''); f.value = 'w^2=1'; f.dispatchEvent(new InputEvent('input', { bubbles: true })) })
    await eq.waitForFunction(() => document.querySelectorAll('.shadow-open').length === 2, null, { timeout: 30000 })
    await eq.evaluate(() => [...document.querySelectorAll('.shadow-open')][1].click())
    await still(eq)
    check('w² = 1: 開いたとき', await notes(eq), ['調べた点はすべて含む', 'この範囲では空'])
    await hit(eq, 0, 0.5, 0.5)
    check('w² = 1: 真ん中の上', await tail(eq), 'w = −1 1（2 点）')
    await press(eq, '.shadow-card .over .value', 1)
    await still(eq)
    check('w² = 1: w = 1 へ動かすと全部、印も断面に乗る', [await note(eq), await marks(eq)], ['すべての点を含む', [true, true]])
    check('w² = 1: 誤り', eq.errors, [])
    await eq.context().close()
  },
  点: async (browser) => {
    const page = await open(browser, 'x^2+y^2+z^2+w^2=1')
    const at = await places(page)
    await hit(page, 0, 0.5, 0.5)
    check('影の真ん中の上は w = ±1', [await over(page), await buttons(page)], ['(0, 0, 0) の上: w = −1 1 （2 点）', ['−1', '1']])
    check('押しても位置は同じ', await places(page), at)
    check('まだ断面 w = 0 の上に無いので、印は影だけ', await marks(page), [true, false])
    // 動いている途中の値
    await press(page, '.shadow-card .over .value', 1)
    const seen = []
    for (let k = 0; k < 14; k++) { seen.push(await cutValue(page)); await page.waitForTimeout(40) }
    await still(page)
    check('1 を押すと、なめらかに w = 1 へ', [seen.some((v) => v > 0.05 && v < 0.95), seen.every((v, k) => k === 0 || v >= seen[k - 1]), await cutValue(page), await cutTitle(page)], [true, true, 1, '断面: w = 1'])
    check('断面は 1 点で、印が同じ色で乗る', [await marks(page), await text(page, '.shadow-open'), await page.evaluate(() => document.querySelector('.shadow-card .value[aria-current="true"]')?.innerText)], [[true, true], '断面 w = 1 — 1 点 (0, 0, 0) だけ', '1'])
    check('動かしても位置は同じ', await places(page), at)
    if (shots) await page.screenshot({ path: `${shots}/walk-point.png` })
    // 縁と外。影の円の半径は、図の幅の 1/3.24
    const r = 1 / 3.24
    await hit(page, 0, 0.5 + 0.985 * r * 0.8, 0.5 + 0.985 * r * 0.6)
    const rim = await point(page)
    check('縁の上は 0 が 1 つ', [await buttons(page), near(Math.hypot(...rim), 1)], [['0'], true])
    await hit(page, 0, 0.5 + 0.8 * r * 0.8, 0.5 + 0.8 * r * 0.6)
    const inside = await point(page)
    const got = (await buttons(page)).map((v) => Number(v.replace('−', '-').replace('約 ', '')))
    check('縁の内側は 2 つで、±√(1 − |p|²)', [got.length, got.every((v, k) => near(v, (k === 0 ? -1 : 1) * Math.sqrt(1 - inside.reduce((s, c) => s + c * c, 0))))], [2, true])
    await hit(page, 0, 0.5 + 1.2 * r, 0.5)
    check('外は 0 個', [await over(page), await buttons(page), await marks(page)], ['ここには重なっていない', [], [false, false]])
    // 断面 → 影。w = 3/5 の断面は半径 4/5
    await slide(page, 0.6)
    await hit(page, 1, 0.45, 0.42)
    const back = await point(page)
    check('断面 w = 3/5 の点は、影の |p| = 4/5 の点。上には ±3/5', [near(Math.hypot(...back), 0.8), await buttons(page), await marks(page)], [true, ['−3/5', '3/5'], [true, true]])
    await press(page, '.shadow-card .over .value', 0)
    await still(page)
    check('反対の −3/5 でも、同じ点が断面に乗る', [await cutValue(page), await marks(page), await point(page)], [-0.6, [true, true], back])
    await slide(page, 0.3)
    check('ほかの値では、断面の印は消える', await marks(page), [true, false])
    await hit(page, 1, 0.03, 0.03)
    check('断面の外', await over(page), 'ここに断面は無い')
    check('点: 位置と誤り', [await places(page), page.errors], [at, []])
    await page.context().close()
  },
  再生: async (browser) => {
    const page = await open(browser, 'x^2+y^2+z^2+w^2=1')
    const at = await places(page)
    const { log, held } = await playAll(page)
    check('球: w = ±1 で短く止まり、1 点になると言う', held.map((h) => [h.v, h.note, h.say]), [-1, 1].map((v) => [v, 'ここで 1 点になる', '見つかった変わり目: −1 1 ここで 1 点になる']))
    const v = log.map((l) => l[1])
    check('球: −5 から 5 まで、戻らず・飛ばずに', [v[0], v[v.length - 1], v.every((x, k) => k === 0 || x >= v[k - 1]), v.every((x, k) => k === 0 || x - v[k - 1] < 1)], [-5, 5, true, true])
    const say = (f) => [...new Set(log.filter((l) => f(l[1])).map((l) => l[2]))]
    check('球: 空の所も通って「この範囲では空」', [say((x) => x > -4 && x < -1.5), say((x) => x > 2 && x < 4)], [['この範囲では空'], ['この範囲では空']])
    check('球: 図形のある所では言わない', say((x) => Math.abs(x) < 0.8), [''])
    check('球: 再生の後も位置は同じ', await places(page), at)
    check('球: 変わり目の印と、言い切らない文', [await page.locator('.shadow-card .tick').count(), await over(page)], [2, '見つかった変わり目: −1 1 ほかにもあるかもしれない'])
    // もう 1 度・途中で止める
    await press(page, '.shadow-card .play')
    await page.waitForTimeout(3500)
    await press(page, '.shadow-card .play')
    const stopped = await cutValue(page)
    await page.waitForTimeout(800)
    check('途中で止まる', [await cutValue(page), stopped > -5 && stopped < 5], [stopped, true])
    check('球: 誤り', page.errors, [])
    await page.context().close()
  },
  つながり: async (browser) => {
    // つながり方: x² + y² − z² − w² = −1 の断面は、|w| < 1 で 2 枚、|w| > 1 で 1 枚
    const join = await open(browser, 'x^2+y^2-z^2-w^2=-1')
    const j = await playAll(join)
    check('2 枚と 1 枚が w = ±1 で入れ替わる', j.held.map((h) => [h.v, h.note, h.say.replace(/^.*1 つ/, 'つ')]), [[-1, 'つながり方が変わる', 'つながり方が変わる（1 個 → 2 個）'], [1, 'つながり方が変わる', 'つながり方が変わる（2 個 → 1 個）']])
    if (shots) await join.screenshot({ path: `${shots}/walk-join.png` })
    check('2 枚と 1 枚: 誤り', join.errors, [])
    await join.context().close()
    // 偽の例: x² + y² + z² = 1 + w² の断面は、いつも球 1 つ（表示範囲で切れても、変わり目とは言わない）
    const none = await open(browser, 'x^2+y^2+z^2-w^2=1')
    const n = await playAll(none)
    check('いつも球の式では、止まらない', [n.held.length, await over(none), none.errors], [0, '形の変わる値は見つからなかった（無いとは限らない）', []])
    await none.context().close()
  },
  斜め: async (browser) => {
    const page = await open(browser, 'x^2+y^2+z^2+w^2=1')
    await page.evaluate(() => [...document.querySelectorAll('.shadow-card button')].find((b) => b.innerText === '斜めに切る').click())
    await still(page)
    await hit(page, 0, 0.5, 0.5)
    // (1, 1, 1, 1) の向きの長さは 2 なので、x + y + z + w = ±2 で触れる
    check('斜め: 真ん中の上は x + y + z + w = ±2', await over(page), '(0, 0, 0) の上: x + y + z + w = −2 2 （2 点）')
    const { held } = await playAll(page)
    check('斜め: ±2 で 1 点になる', held.map((h) => [h.v, h.note]), [[-2, 'ここで 1 点になる'], [2, 'ここで 1 点になる']])
    check('斜め: 誤り', page.errors, [])
    await page.context().close()
    const five = await open(browser, 'x^2+y^2+z^2+w^2+w_2^2=1')
    await hit(five, 0, 0.5, 0.5)
    const pair = (await buttons(five))[0].match(/[−\d.]+/g).map((v) => Number(v.replace('−', '-')))
    check('5 次元: 例の組は図形の上', near(Math.hypot(...pair), 1, 0.01), true)
    await press(five, '.shadow-card .over .value')
    await still(five)
    const now = (await text(five, '.shadow-open')).match(/= [−\d.]+/g).map((v) => Number(v.slice(2).replace('−', '-')))
    check('5 次元: 押すと 2 つの値が一緒に動き、印が断面に乗る', [now.length, now.every((v, k) => near(v, pair[k], 0.01)), await marks(five)], [2, true, [true, true]])
    // 組で決まる: w₂ = 3/5 なら w = ±4/5（w と w₂ の範囲を別々に掛け合わせない）
    await five.selectOption('.shadow-card select[aria-label="切る値の座標"]', { label: 'w₂' })
    await slide(five, 0.6)
    await five.selectOption('.shadow-card select[aria-label="切る値の座標"]', { label: 'w' })
    await still(five)
    check('5 次元: w₂ = 3/5 なら w は ±4/5', (await over(five)).includes('w₂ = 0.6 なら w = −4/5 4/5 （2 点）') || (await over(five)), true)
    check('5 次元: 誤り', five.errors, [])
    await five.context().close()
  },
  保存: async (browser) => {
    const page = await open(browser, '(x-1)^2+y^2+z^2+w^2=1')
    const saved = () => page.evaluate(() => { const g = JSON.parse(localStorage.getItem(`graphploter:graph:${localStorage.getItem('graphploter:current')}`)); return { items: g.items.filter((it) => it.latex), space: g.space } })
    const again = async () => {
      await page.reload()
      await page.waitForSelector('.shadow-open', { state: 'attached', timeout: 60000 })
      await page.waitForTimeout(2500)
      // 開いていた札は、読み込み直しても開く
      await page.waitForSelector('.shadow-card', { timeout: 30000 })
      await still(page)
    }
    // 中心 (2, 0, 0, 1/2) の回りに、xy・xw（角の番号 0・2）を 90° ずつ。球の中心 (1, 0, 0, 0) の行き先を手で計算する
    await page.waitForTimeout(1500)
    await page.addInitScript(() => {
      if (sessionStorage.getItem('turned')) return
      sessionStorage.setItem('turned', '1')
      const key = `graphploter:graph:${localStorage.getItem('graphploter:current')}`
      const g = JSON.parse(localStorage.getItem(key))
      Object.assign(g.items[0], { rotation: [90, 0, 90, 0, 0, 0, 0, 0, 0, 0], center: [2, 0, 0, 0.5, 0] })
      localStorage.setItem(key, JSON.stringify(g))
    })
    await again()
    await hit(page, 0, 0.5, 0.5)
    const [where, values] = [await point(page), (await buttons(page)).map((v) => { const [p, q = 1] = v.replace('−', '-').split('/').map(Number); return p / q })]
    const mid = (values[0] + values[1]) / 2
    // 中心からの差 (−1, 0, 0, −1/2) は長さを変えずに回る。xy が先なら (1/2, ∓1, 0, 0) か (∓1/2, ±1, 0, 0)、xw が先なら (0, ±1/2, 0, ±1)
    const d = [where[0] - 2, where[1], where[2], mid - 0.5]
    check('回した球の中心: 値の差は 2、回転の中心からの差は (1, 1/2) の並べ替え', [near(values[1] - values[0], 2, 1e-9), d.map(Math.abs).sort(), d.every((v) => [0, 0.5, 1].includes(Math.abs(v)))], [true, [0, 0, 0.5, 1], true])
    await press(page, '.shadow-card .over .value', 1)
    await still(page)
    // 回転の丸めで、行の文は「1 点 (…) だけ」か「とても小さい図形（(…) の近く）」になる。どちらも、押した点と同じ所
    const row = await text(page, 'aside li.item')
    check('その値の断面は、計算エンジンでも同じ点だけ', [/1 点 \(|とても小さい図形/.test(row), row.includes(`(${where.map((v) => String(v).replace('-', '−')).join(', ')})`), await marks(page)], [true, true, [true, true]])
    await page.waitForTimeout(1500)
    const before = await saved()
    const seen = [await over(page), await cutTitle(page)]
    await again()
    check('読み込み直しても、式・回転・中心・断面の値が同じ', await saved(), before)
    await hit(page, 0, 0.5, 0.5)
    check('読み込み直しても、同じ点に同じ値', [await over(page), await cutTitle(page)], seen)
    // 断面の値を続けて動かし、最後の値だけが残る
    await page.evaluate((c) => { const r = document.querySelector('.shadow-card input[aria-label="断面の値"]'); for (const v of [c, c + 0.3, c - 0.9, c + 0.5, c + 3]) { r.value = v; r.dispatchEvent(new Event('input', { bubbles: true })) } }, mid)
    await still(page)
    check('続けて動かした後は、最後の値の断面', [await cutValue(page), await note(page)], [mid + 3, 'この範囲では空'])
    check('保存: 誤り', page.errors, [])
    await page.context().close()
  },
  連立: async (browser) => {
    const sphere = 'x^2+y^2+z^2+w^2'
    const tail = async (p) => (await over(p)).replace(/^\([^)]*\) の上: /, '').replace(/ (?=（)/g, '')
    // 図の幅の 1/6.5 右は、影の球の中の x > 0 の側（箱の真ん中は x = 1/2 か 0）
    for (const [tex, want] of [
      [`${sphere}\\le1, w>0`, '0 < w ≤ 1（区間・含まない端もある）'],
      [`w\\ge\\frac{1}{2}, ${sphere}<1`, '1/2 ≤ w < 1（区間・含まない端もある）'],
      [`${sphere}\\le1, x\\le5`, '−1 ≤ w ≤ 1（区間・端を含む）'],
      // 球の外側と内側
      [`\\frac{1}{4}\\le ${sphere}\\le1`, '−1 ≤ w ≤ −1/2 、 1/2 ≤ w ≤ 1（2 つの区間・端を含む）'],
    ]) {
      const p = await open(browser, tex)
      const at = await places(p)
      await hit(p, 0, 0.5, 0.5)
      check(`${tex}: 原点の上`, [await point(p), await tail(p)], [[0, 0, 0], want])
      check(`${tex}: 位置と誤り`, [await places(p), p.errors], [at, []])
      if (shots) await p.screenshot({ path: `${shots}/walk-joined-${tex.length}.png` })
      await p.context().close()
    }
    // 見えている座標だけの条件: 半分の球の影。合わない側には何も無い
    const p = await open(browser, `${sphere}\\le1, x>0`)
    await hit(p, 0, 0.5, 0.5)
    const x = (await point(p))[0]
    const w = Math.sqrt(1 - x * x - (await point(p))[1] ** 2 - (await point(p))[2] ** 2)
    const ends = (await buttons(p)).map((v) => { const m = /^(約 )?(−?)([\d.]+)?(√(\d+))?(?:\/(\d+))?$/.exec(v); return m ? (m[2] ? -1 : 1) * Number(m[3] ?? 1) * Math.sqrt(Number(m[5] ?? 1)) / Number(m[6] ?? 1) : NaN })
    check('x > 0 の側の点: 端は ±√(1 − |p|²)', [x > 0, ends.length, near(ends[0], -w), near(ends[1], w)], [true, 2, true, true])
    await p.context().close()
    // 等式との連立: 影は無くても、断面の点から
    const q = await open(browser, `${sphere}=1, w<\\frac{1}{2}`)
    await hit(q, 1, 0.5, 0.5)
    check('等式と w < 1/2: 断面の点の上は、負の値だけでなく条件に合う値の全部', [/w = 0（/.test(await tail(q)) || !(await over(q)).includes('1/2'), q.errors], [true, []])
    await q.context().close()
    // 等式が 2 本
    const r = await open(browser, `${sphere}=1, x+w=\\frac{1}{2}`)
    await hit(r, 1, 0.5, 0.5)
    check('等式が 2 本: 断面の円の中には無い', [await note(r), await over(r)], ['', 'ここに断面は無い'])
    // 影の点の上: 等式の両方が成り立つ
    await hit(r, 0, 0.5, 0.5)
    const num = (v) => { const m = /^(?:約 )?(−?)([\d.]+)(?:\/(\d+))?$/.exec(v); return m ? (m[1] ? -1 : 1) * Number(m[2]) / Number(m[3] ?? 1) : NaN }
    const both = async (page) => { const [x, y, z] = await point(page); return { x, r: x * x + y * y + z * z, w: (await buttons(page)).map(num), sum: x + y + z } }

    const one = await both(r)
    check('等式が 2 本: 影の点の上', [one.w.length, near(one.w[0], 0.5 - one.x, 0.01), near(one.r + one.w[0] ** 2, 1, 0.02), r.errors], [1, true, true, []])
    await r.context().close()
    const s = await open(browser, 'x+y+z=w, x^2+y^2+z^2=1')
    const place = await places(s)
    await hit(s, 0, 0.5, 0.5)

    const top = await both(s)
    check('w が片方から決まる', [near(top.r, 1, 0.01), top.w.length, near(top.w[0], top.sum, 0.01)], [true, 1, true])
    if (shots) await s.screenshot({ path: `${shots}/walk-two-equations.png` })
    await press(s, '.shadow-card .over .value')
    await still(s)
    check('値を押すと、断面にも同じ点', [(await marks(s))[1], near(num((await cutTitle(s)).split('=')[1].trim()), top.w[0], 0.01), await places(s), s.errors], [true, true, place, []])
    // 影の外
    await hit(s, 0, 0.06, 0.94)
    check('影の外', await over(s), 'ここには重なっていない')
    await s.context().close()
    // 消せない連立: 影は断る。重なっていないとは言わない
    const t = await open(browser, 'x=\\sin w, y=\\cos(2w)')
    await hit(t, 0, 0.5, 0.5)
    check('消せない連立', [/重なっていない|空/.test(await over(t)), await shadowText(t)], [false, '射影を計算できません'])
    await t.context().close()
  },
  範囲: async (browser) => {
    const ends = '.shadow-card .ends'
    /** 端 k に書く（打ったときと同じ順の出来事）。done なら欄から出る */
    const setEnd = (page, k, v, { done = true, at = ends } = {}) => page.evaluate(([at, k, v, done]) => {
      const f = document.querySelectorAll(`${at} math-field`)[k]
      f.focus()
      f.value = v
      f.dispatchEvent(new InputEvent('input', { bubbles: true }))
      if (done) f.blur()
    }, [at, k, v, done])
    const both = async (page, v) => { await setEnd(page, 0, `-${v}`); await setEnd(page, 1, v) }
    const read = (page, at = ends) => page.evaluate((at) => [...document.querySelectorAll(`${at} math-field`)].map((f) => f.value), at)
    const say = (page) => text(page, `${ends} .say`)
    const tail = async (p) => (await over(p)).replace(/^\([^)]*\) の上: /, '').replace(/ (?=（)/g, '')
    // もう開いている行を押すと閉じるので、そのときは押さない
    const pickRow = (page, k) => page.evaluate((k) => { if (document.querySelector('.shadow-card .which')?.innerText !== `式 ${k + 1}`) document.querySelectorAll('.shadow-open')[k].click() }, k)
    const waves = (r) => `w = −2 −7/4 … 7/4 2（17 点。−${r} 〜 ${r} で調べた）`
    const band = '−1/2 ≤ w ≤ 1/2（区間・端を含む）'
    const p = await open(browser, '\\sin(4\\pi w)=0')
    await p.evaluate(() => {
      const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
      mf.value = '\\max(0,|w|-0.5)=0'
      mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
    })
    await p.waitForFunction(() => document.querySelectorAll('.shadow-open').length === 2, null, { timeout: 30000 })
    await still(p)
    const at = await places(p)
    await both(p, '2')
    await still(p)
    check('範囲 ±2: スライダーの両端', [await read(p), await p.evaluate(() => { const r = document.querySelector('.shadow-card input[aria-label="断面の値"]'); return [r.min, r.max] })], [['-2', '2'], ['-2', '2']])
    await hit(p, 0, 0.5, 0.5)
    check('行 1（±2）', await tail(p), waves('2'))
    // 選んだまま範囲を変えると、調べ直す
    await both(p, '2.000001')
    await still(p)
    check('行 1（±2.000001）', await tail(p), waves('2.000001'))
    await both(p, '0.6')
    await still(p)
    check('行 1（±0.6）', await tail(p), 'w = −1/2 −1/4 0 1/4 1/2（5 点。−0.6 〜 0.6 で調べた）')
    await both(p, '2')
    await pickRow(p, 1)
    await still(p)
    await hit(p, 0, 0.5, 0.5)
    check('行 2（±2）', await tail(p), band)
    check('位置は動かない', await places(p), at)
    // 急いで替える: 範囲 ±2 → ±2.000001 → ±2 と、行 a → b → a を、待たずに
    for (const [a, b, want] of [[0, 1, waves('2')], [1, 0, band]]) {
      for (const pause of [0, 30, 150]) {
        await pickRow(p, a)
        await both(p, '2.000001')
        await p.waitForTimeout(pause)
        await pickRow(p, b)
        await p.waitForTimeout(pause)
        await both(p, '2')
        await pickRow(p, a)
        const seen = []
        for (let k = 0; k < 12; k++) { seen.push(await tail(p)); await p.waitForTimeout(100) }
        await still(p)
        check(`急いで替える ${a + 1} → ${b + 1} → ${a + 1}（間 ${pause} ms）`, [await tail(p), await read(p), await text(p, '.shadow-card .which'), seen.some((s) => s.includes('2.000001') || s === (a === 0 ? band : waves('2')))], [want, ['-2', '2'], `式 ${a + 1}`, false])
      }
    }
    check('誤りの無いこと', p.errors, [])
    // 範囲にできない組: 前の範囲のまま、その場で言う
    await pickRow(p, 0)
    await still(p)
    for (const [v, why] of [['-3', '左右が逆です'], ['-2', '同じ値です'], ['+', '数値として読めません']]) {
      await setEnd(p, 1, v, { done: false })
      await p.waitForTimeout(150)
      check(`右の端に ${v}`, [await say(p), await tail(p), await places(p)], [why, waves('2'), at])
      if (shots) await p.locator('.shadow-card').screenshot({ path: `${shots}/walk-range-${v}.png` })
      await p.evaluate(() => document.activeElement.blur())
      await p.waitForTimeout(150)
      check(`右の端に ${v} と書いて出る`, [await say(p), await read(p)], ['', ['-2', '2']])
    }
    // 欄から出ないまま今の値へ打ち直すと、前の数のわけは残らない
    for (const [bad, why] of [['-3', '左右が逆です'], ['-2', '同じ値です']]) {
      const seen = []
      // MathLive の focus の知らせは少し遅れて来る。人の打鍵と同じく、来てから書く
      await p.evaluate((at) => document.querySelectorAll(`${at} math-field`)[1].focus(), ends)
      await p.waitForTimeout(400)
      for (const v of [bad, '2', bad]) {
        await setEnd(p, 1, v, { done: false })
        await p.waitForTimeout(150)
        seen.push(await say(p))
      }
      check(`右の端に ${bad} → 2 → ${bad}`, seen, [why, '', why])
      await p.evaluate(() => document.activeElement.blur())
      await p.waitForTimeout(150)
    }
    // スライダー a の式で書く。a が負になれば、前の範囲のまま
    await p.evaluate(() => {
      const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
      mf.value = 'a=1'
      mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
    })
    await still(p)
    await both(p, 'a')
    await still(p)
    check('端を a で書く', [await read(p), await tail(p)], [['-a', 'a'], 'w = −1 −3/4 … 3/4 1（9 点。−1 〜 1 で調べた）'])
    const setA = (v) => p.evaluate((v) => { const f = [...document.querySelectorAll('aside math-field')].find((f) => /^a=/.test(f.value)); f.value = `a=${v}`; f.dispatchEvent(new InputEvent('input', { bubbles: true })) }, v)
    await setA('-1')
    await still(p)
    check('a が負', [await say(p), await tail(p)], ['左右が逆です', 'w = −1 −3/4 … 3/4 1（9 点。−1 〜 1 で調べた）'])
    await setA('1.5')
    await still(p)
    check('a = 1.5', [await say(p), await tail(p)], ['', 'w = −3/2 −5/4 … 5/4 3/2（13 点。−1.5 〜 1.5 で調べた）'])
    // 読み込み直しても同じ
    await p.waitForTimeout(1500)
    await p.reload()
    await p.waitForSelector('.shadow-card', { timeout: 60000 })
    await still(p)
    check('読み込み直す', [await read(p), await tail(p)], [['-a', 'a'], 'w = −3/2 −5/4 … 5/4 3/2（13 点。−1.5 〜 1.5 で調べた）'])
    await p.context().close()
    // 次元の設定の欄: 打っても・わけが出ても、上の行の位置は動かない
    const q = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    q.errors = []
    q.on('pageerror', (e) => q.errors.push(e.message))
    await q.goto(base)
    await q.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
    await q.waitForTimeout(800)
    await q.getByRole('button', { name: '設定' }).first().click()
    await q.locator('button.cat', { hasText: '次元' }).first().click()
    await q.locator('[aria-label="次元を増やす"]').click()
    await q.waitForTimeout(500)
    const panel = '.space .ends'
    const rows = () => q.evaluate(() => [...document.querySelectorAll('.space > *:not(.field-line):not(.hint), .space .coord > *')].map((e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(Math.round).join() }))
    const state = () => q.evaluate(() => [document.querySelector('.space .say').innerText, ...['min', 'max'].map((k) => document.querySelector('.space input[type=range]')[k])])
    const type = async (k, s) => {
      await q.locator(`${panel} math-field`).nth(k).click()
      await q.waitForTimeout(700)
      await q.keyboard.press('Control+A')
      await q.keyboard.type(s, { delay: 60 })
      await q.waitForTimeout(1200)
    }
    const fixed = await rows()
    for (const [k, s, want] of [[0, '9', ['左右が逆です', '-5', '5']], [1, 'b', ['b が未定義です', '-5', '5']], [1, '3', ['', '-5', '3']], [0, '-2', ['', '-2', '3']]]) {
      await type(k, s)
      // 初めの 1 回は、画面のスレッドの計算エンジンの準備を待つ
      for (let n = 0; n < 20 && JSON.stringify(await state()) !== JSON.stringify(want); n++) await q.waitForTimeout(250)
      check(`次元の設定: 端 ${k + 1} に ${s}`, [await state(), await rows()], [want, fixed])
    }
    if (shots) await q.screenshot({ path: `${shots}/walk-range-panel.png` })
    await q.locator('.space .ends-row .mini').click()
    await q.waitForTimeout(300)
    check('次元の設定: 既定に戻す', [await state(), await read(q, panel)], [['', '-5', '5'], ['-5', '5']])
    // サンプルを開くと、例の範囲か既定に（書いた式も外れる）
    await type(1, '7+1')
    check('式で書いた端', await state(), ['', '-5', '8'])
    await type(1, '3')
    for (const [name, want] of [['3次元球面 S³ の断面', ['', '-1.2', '1.2']], ['正八胞体の断面（45° 回転した立方体を w で切る）', null]]) {
      await q.locator('input[placeholder*="検索"]').fill(name)
      await q.waitForTimeout(900)
      await q.evaluate((name) => [...document.querySelectorAll('aside button')].find((b) => b.innerText.trim().startsWith(name))?.click(), name)
      await q.waitForTimeout(2500)
      check(`サンプル ${name}`, await state(), want ?? ['', '-5', '5'])
    }
    check('次元の設定: 誤りの無いこと', q.errors, [])
    await q.context().close()
  },
  整数: async (browser) => {
    const tail = async (p) => (await over(p)).replace(/^\([^)]*\) の上: /, '').replace(/ (?=（)/g, '')
    const list = 'w = −5 −4 … 4 5（11 点。−5 〜 5 で調べた）'
    const p = await open(browser, 'x^2+y^2+z^2\\le1, w\\in\\mathbb{Z}')
    const at = await places(p)
    await hit(p, 0, 0.5, 0.5)
    check('球と整数: 中心の上', [await tail(p), await note(p)], [list, ''])
    for (const [w, want] of [[0.5, 'この範囲では空'], [2, ''], [2.25, 'この範囲では空'], [-5, '']]) {
      await slide(p, w)
      check(`球と整数: w = ${w}`, await note(p), want)
    }
    check('球と整数: 位置と誤り', [await places(p), p.errors], [at, []])
    if (shots) await p.screenshot({ path: `${shots}/walk-integers.png` })
    await p.context().close()
    // 断面が表示範囲（x は −10 〜 10）の外にあるとき
    const q = await open(browser, '\\max(|x-3w|,|y|,|z|)\\le1')
    await slide(q, 4)
    check('表示範囲の外', [await note(q), /断面 w = 4 — 表示範囲の外 図は表示範囲の外の \(12, 0, 0\) の近く/.test(await text(q, 'aside'))], ['表示範囲の外', true])
    if (shots) await q.screenshot({ path: `${shots}/walk-outside.png` })
    await slide(q, 3)
    check('表示範囲の中', await note(q), '')
    await q.context().close()
  },
  戻る: async (browser) => {
    const reload = async (page) => {
      await page.waitForTimeout(1500)
      await page.reload()
      await page.waitForSelector('.shadow-card', { timeout: 60000 })
      await page.waitForFunction(() => /の上|\) は/.test(document.querySelector('.shadow-card .over')?.innerText ?? ''), null, { timeout: 60000 }).catch(() => {})
      await still(page)
    }
    const state = async (page) => ({ over: await over(page), title: await cutTitle(page), marks: await marks(page), normal: await page.evaluate(() => [...document.querySelectorAll('.shadow-card .numbers *')].map((e) => e.value ?? '').filter(Boolean)) })
    for (const [name, tex, prepare] of [
      ['今の向き', 'x^2+y^2+z^2+w^2\\le1', async () => {}],
      ['斜め', 'x^2+y^2+z^2+2w^2=1', async (p) => { await press(p, '.shadow-card .normal .wide'); await still(p) }],
      ['媒介変数の斜め', '(\\cos u,\\sin u,\\cos v,\\sin v)', async (p) => { await press(p, '.shadow-card .normal .wide'); await still(p); await slide(p, 0.5) }],
    ]) {
      const page = await open(browser, tex)
      await prepare(page)
      await hit(page, 0, 0.56, 0.46)
      const before = await state(page)
      check(`${name}: 選べている`, [/の上/.test(before.over), before.marks[0]], [true, true])
      await reload(page)
      check(`${name}: 読み込み直しても同じ点・向き・値`, await state(page), before)
      // 行を消して戻す
      await page.evaluate(() => [...document.querySelectorAll('aside li.item button')].find((b) => /削除|消す/.test((b.getAttribute('aria-label') ?? '') + b.title))?.click())
      await page.waitForSelector('.shadow-card', { state: 'detached', timeout: 10000 })
      await page.locator('.undo-delete').first().evaluate((b) => b.click())
      await page.waitForSelector('.shadow-card', { timeout: 30000 })
      await page.waitForTimeout(1500)
      await still(page)
      check(`${name}: 行を消して戻しても同じ`, await state(page), before)
      // 点を選び直せる・閉じれば、読み込み直しても閉じたまま
      await hit(page, 0, 0.44, 0.54)
      check(`${name}: 戻した後も選び直せる`, [(await over(page)) !== before.over, /の上/.test(await over(page))], [true, true])
      await press(page, '.shadow-card .close')
      await page.waitForTimeout(1500)
      await page.reload()
      await page.waitForSelector('.shadow-open', { state: 'attached', timeout: 60000 })
      await page.waitForTimeout(2500)
      check(`${name}: 閉じた札は開かない`, await page.evaluate(() => !!document.querySelector('.shadow-card')), false)
      check(`${name}: 誤り`, page.errors, [])
      await page.context().close()
    }
    // 前の版の保存データ（この状態が無い）と、壊れたもの
    for (const bad of [undefined, { open: true, normal: ['a'], pick: 3 }]) {
      const page = await open(browser, 'x^2+y^2+z^2+w^2=1')
      await page.waitForTimeout(1500)
      await page.addInitScript((bad) => {
        const key = `graphploter:graph:${localStorage.getItem('graphploter:current')}`
        const g = JSON.parse(localStorage.getItem(key))
        g.items[0].shadow = bad
        localStorage.setItem(key, JSON.stringify(g))
      }, bad)
      await page.reload()
      await page.waitForSelector('.shadow-open', { state: 'attached', timeout: 60000 })
      await page.waitForTimeout(2500)
      check(`${bad ? '壊れた' : '前の版の'}保存データも開く`, [await page.evaluate(() => !!document.querySelector('.shadow-card')), page.errors], [!!bad, []])
      await page.context().close()
    }
  },
  前の図: async (browser) => {
    // 断面の小さな図の依頼（番号の下 7 桁が 2）だけを、2.5 秒遅らせる
    const context = browser.newContext.bind(browser)
    browser.newContext = async (o) => {
      const c = await context(o)
      await c.addInitScript(() => {
        const post = Worker.prototype.postMessage
        Worker.prototype.postMessage = function (m, ...rest) {
          const id = m?.itemId ?? m?.request?.itemId ?? m?.req?.itemId
          if (window.__slow && id >= 2 ** 30 + 2 ** 29 && id % 128 === 2) return void setTimeout(() => post.call(this, m, ...rest), 2500)
          return post.call(this, m, ...rest)
        }
      })
      return c
    }
    const page = await open(browser, 'x^2+y^2+z^2+w^2=1')
    browser.newContext = context
    const was = () => page.evaluate(() => document.querySelectorAll('.shadow-card canvas')[1].getAttribute('data-was') ?? '')
    const at = await places(page)
    check('届いた図には書かない', await was(), '')
    await page.evaluate(() => { window.__slow = true; const r = document.querySelector('.shadow-card input[aria-label="断面の値"]'); r.value = 0.6; r.dispatchEvent(new Event('input', { bubbles: true })) })
    await page.waitForTimeout(900)
    check('前の図には、その図の値', [await cutTitle(page), await was(), await places(page)], ['断面: w = 0.6', '計算中。図は w = 0', at])
    if (shots) await page.screenshot({ path: `${shots}/walk-stale.png` })
    await page.waitForFunction(() => !document.querySelectorAll('.shadow-card canvas')[1].getAttribute('data-was'), null, { timeout: 20000 })
    check('届いたら消える', [await cutTitle(page), await was(), await places(page), page.errors], ['断面: w = 0.6', '', at, []])
    await page.context().close()
  },
  鍵盤: async (browser) => {
    const page = await open(browser, 'x^2+y^2+z^2+w^2=1', { calm: true })
    await page.locator('.shadow-card canvas').first().focus()
    await page.keyboard.press('Enter')
    await page.waitForTimeout(400)
    await page.waitForFunction(() => !document.querySelector('.shadow-card .over').innerText.includes('計算中'), null, { timeout: 60000 })
    check('影の図で Enter: 真ん中の点', await over(page), '(0, 0, 0) の上: w = −1 1 （2 点）')
    await page.keyboard.press('Shift+ArrowRight')
    await page.waitForTimeout(400)
    const moved = await point(page)
    check('Shift ＋ 矢印で点が動く', [Math.hypot(...moved) > 0.05 && Math.hypot(...moved) < 0.3, (await buttons(page)).length], [true, 2])
    await page.keyboard.press('Enter')
    await page.waitForTimeout(400)
    for (let k = 0; k < 20 && !(await page.evaluate(() => document.activeElement?.matches('.shadow-card .over .value'))); k++) await page.keyboard.press('Tab')
    await page.keyboard.press('Tab')
    await page.evaluate(() => { window.__seen = []; const r = document.querySelector('.shadow-card input[aria-label="断面の値"]'); const see = () => { window.__seen.push(Number(r.value)); requestAnimationFrame(see) }; see() })
    await page.keyboard.press('Enter')
    await still(page)
    check('Tab で値を選んで Enter。動きを減らす設定なら、途中を通らず直ちに', [await cutValue(page), await page.evaluate(() => [...new Set(window.__seen)])], [1, [0, 1]])
    check('印が断面に乗る', await marks(page), [true, true])
    await page.locator('.shadow-card canvas').nth(1).focus()
    await page.keyboard.press('Enter')
    await page.waitForTimeout(400)
    check('断面の図で Enter', await over(page), '(0, 0, 0) の上: w = −1 1 （2 点）')
    await page.locator('.shadow-card .play').focus()
    const { log } = await playAll(page, () => page.keyboard.press('Space'))
    const v = [...new Set(log.map((l) => l[1]))]
    check('Space で再生。動きを減らす設定なら、決まった値を順に出し、変わり目も通る', [v.length < 16, v.includes(-1) && v.includes(1), v[v.length - 1]], [true, true, 5])
    check('鍵盤: 誤り', page.errors, [])
    await page.context().close()
  },
  幅: async (browser) => {
    for (const [width, height] of [[390, 844], [320, 640]]) {
      const page = await open(browser, 'x^2+y^2+z^2+w^2=1', { width, height, touch: true })
      const at = await places(page)
      const fits = () => page.evaluate(() => {
        const c = document.querySelector('.shadow-card').getBoundingClientRect()
        const covered = [...document.querySelectorAll('button')].filter((b) => !b.closest('.shadow-card, aside') && b.offsetParent).filter((b) => { const r = b.getBoundingClientRect(); return r.width > 0 && r.left < c.right && r.right > c.left && r.top < c.bottom && r.bottom > c.top }).map((b) => b.innerText || b.ariaLabel)
        const track = document.querySelector('.shadow-card .track').getBoundingClientRect().width
        return [covered, c.left >= 0 && c.right <= innerWidth && c.top >= 0, [...document.querySelectorAll('.shadow-card .bar')].every((b) => b.scrollWidth <= b.clientWidth), track > 80]
      })
      check(`${width}: 重ならず、行からはみ出さない`, await fits(), [[], true, true, true])
      await hit(page, 0, 0.5, 0.5)
      check(`${width}: 影の点`, [await over(page), await places(page)], ['(0, 0, 0) の上: w = −1 1 （2 点）', at])
      check(`${width}: 値の行と ▶ は、札の中を送らなくても見える`, await page.evaluate(() => { const b = document.querySelector('.shadow-card .body').getBoundingClientRect(); return ['.over', '.play'].map((s) => { const r = document.querySelector('.shadow-card ' + s).getBoundingClientRect(); return r.top >= b.top && r.bottom <= b.bottom }) }), [true, true])
      await press(page, '.shadow-card .over .value', 1)
      await still(page)
      check(`${width}: 値を押す`, [await cutValue(page), await marks(page), await places(page)], [1, [true, true], at])
      if (shots) await page.screenshot({ path: `${shots}/walk-${width}.png` })
      await press(page, '.shadow-card .play')
      await page.waitForFunction(() => document.querySelector('.shadow-card .over').innerText.includes('見つかった'), null, { timeout: 60000 })
      check(`${width}: 再生の間`, [await places(page), await fits()], [at, [[], true, true, true]])
      await page.waitForFunction(() => document.querySelector('.shadow-card .over').innerText.includes('1 点になる'), null, { timeout: 30000 })
      if (shots) await page.screenshot({ path: `${shots}/walk-${width}-play.png` })
      await press(page, '.shadow-card .play')
      check(`${width}: 止めた後`, [await places(page), page.errors], [at, []])
      await page.context().close()
    }
  },
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=40,40'] })
  try {
    const names = only ? only.split('|') : Object.keys(parts)
    for (const name of names) {
      if (!parts[name]) throw new Error(`「${name}」という組は無い: ${Object.keys(parts).join('・')}`)
      await parts[name](browser)
    }
  } finally {
    await browser.close()
  }
  console.log(failures.length ? `失敗 ${failures.length} 件` : '全部通った')
  process.exit(failures.length ? 1 : 0)
})()
