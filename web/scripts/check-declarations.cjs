// 変数の属する所の宣言 (z,w)∈ℂ²（src/lib/declarations.ts・core/src/declare.rs）を、Chrome で実際に操作して確かめる。
//
//   node scripts/check-declarations.cjs [--base http://localhost:5191] [--shots 絵を置く所] [--only 名前の一部]
//
// 見ること: 宣言の行の説明、宣言の前後での図、消す・戻す・書き換える・開き直す、メモで分けたまとまり、
// 宣言に関わらない行の絵が変わらないこと、「次元を 4 にする」を押す前後の行の位置、幅 390。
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
const has = (name, text, ...words) => check(name, words.filter((w) => !String(text).includes(w)).map((w) => `「${text}」に「${w}」が無い`), [])
const hasNot = (name, text, ...words) => check(name, words.filter((w) => String(text).includes(w)).map((w) => `「${text}」に「${w}」がある`), [])

async function open(browser, mobile) {
  const page = await (await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 } : { viewport: { width: 1280, height: 820 }, deviceScaleFactor: 2 })).newPage()
  page.errors = []
  // 行の式。成分ごとの欄で書く組 (u,v,t,…) は、1 つの組に戻す
  await page.addInitScript(() => {
    window.rowLatex = (li) => {
      const parts = [...li.querySelectorAll('.components math-field')].map((f) => f.value)
      return parts.length > 1 ? `(${parts.join(',')})` : (li.querySelector('math-field')?.value ?? '')
    }
  })
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/')
  await ready(page)
  return page
}
async function ready(page) {
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
}
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(120)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加')).click())
  await page.waitForTimeout(120)
}
async function memo(page, text) {
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('メモ')).click())
  await page.waitForTimeout(150)
  await page.evaluate((t) => {
    const area = [...document.querySelectorAll('li.note-item textarea')].pop()
    area.value = t
    area.dispatchEvent(new Event('input', { bubbles: true }))
  }, text)
  await page.waitForTimeout(120)
  // メモの次の、空の式の欄
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加')).click())
  await page.waitForTimeout(120)
}
const clean = (page) => page.evaluate(() => [...document.querySelectorAll('aside li.item')].map((li) => {
  const copy = li.cloneNode(true)
  copy.querySelectorAll('.kind-ghost, .ms').forEach((g) => g.remove())
  return { latex: window.rowLatex(li), text: [...copy.querySelectorAll('.info, .error, .add-slider')].map((e) => e.textContent.replace(/\s+/g, ' ').trim()).join(' | ') }
}).filter((r) => r.latex !== ''))
/** 行の説明が 1.2 秒変わらなくなるまで待って、式 latex の行の説明 */
async function says(page, latex) {
  const flat = (s) => s.replace(/\\left|\\right|\s/g, '')
  let last = ''
  for (let same = 0, k = 0; same < 4 && k < 80; k++) {
    const rows = await clean(page)
    const now = JSON.stringify(rows)
    // 混んでいるときは、まだ何も書いていない行を、落ち着いたと見ない
    same = now === last && rows.find((r) => flat(r.latex) === flat(latex))?.text !== '' ? same + 1 : 0
    last = now
    await page.waitForTimeout(300)
  }
  return JSON.parse(last).find((r) => r.latex.replace(/\\left|\\right|\s/g, '') === latex.replace(/\\left|\\right|\s/g, ''))?.text ?? '（行が無い）'
}
/** 式 latex の行の図の頂点の指紋（数と、座標の和） */
const picture = (page, latex) =>
  page.evaluate((latex) => {
    const flat = (s) => s.replace(/\\left|\\right|\s/g, '')
    const li = [...document.querySelectorAll('aside li.item')].find((l) => flat(window.rowLatex(l)) === flat(latex))
    const p = window.__viewer.plots.get(Number(li?.dataset.itemId))
    let n = 0
    let sum = 0
    const seen = new Set()
    const visit = (o) => {
      if (!o || seen.has(o)) return
      seen.add(o)
      // 太い線は、点が instanceStart にある（position は線 1 本の雛形）
      const a = o.geometry?.attributes?.instanceStart ?? o.geometry?.attributes?.position
      if ((o.isMesh || o.isLine || o.isPoints) && a) {
        n += a.count
        for (let i = 0; i < a.array.length; i += 7) sum += Math.abs(a.array[i])
      }
      o.children?.forEach(visit)
    }
    if (p) for (const k of Object.keys(p)) if (p[k]?.isObject3D) visit(p[k])
    return [n, Math.round(sum)]
  }, latex)
/** 式 latex の行の図の、計算の座標での箱 [x の端, y の端, z の端]（0.01 で丸める） */
const extent = (page, latex) =>
  page.evaluate((latex) => {
    const flat = (s) => s.replace(/\\left|\\right|\s/g, '')
    const li = [...document.querySelectorAll('aside li.item')].find((l) => flat(window.rowLatex(l)) === flat(latex))
    const p = window.__viewer.plots.get(Number(li?.dataset.itemId))
    const box = [0, 1, 2].map(() => [Infinity, -Infinity])
    const seen = new Set()
    const visit = (o) => {
      if (!o || seen.has(o)) return
      seen.add(o)
      const g = o.geometry?.attributes
      const list = g?.instanceStart ? [g.instanceStart, g.instanceEnd] : [g?.position]
      if (o.isMesh || o.isLine || o.isPoints)
        for (const a of list) for (let i = 0; a && i < a.count; i++) {
          const v = [a.getX(i), a.getY(i), a.getZ(i)]
          if (v.every(Number.isFinite)) v.forEach((c, k) => { box[k][0] = Math.min(box[k][0], c); box[k][1] = Math.max(box[k][1], c) })
        }
      o.children?.forEach(visit)
    }
    if (p) for (const k of Object.keys(p)) if (p[k]?.isObject3D) visit(p[k])
    return box.map((b) => b.map((v) => Math.round(v * 100) / 100))
  }, latex)
const tops = (page) => page.evaluate(() => [...document.querySelectorAll('aside li.item math-field')].map((e) => Math.round(e.getBoundingClientRect().top)))
/** 1 行目からの位置（一覧の終わりでは、文が短くなると一覧ごと下がるので） */
const fromFirst = (t) => t.slice(0, 2).map((v) => v - t[0])
const press = async (page, text) => {
  await page.waitForFunction((t) => [...document.querySelectorAll('aside li.item button')].some((b) => b.textContent.includes(t)), text, { timeout: 30000 })
  await page.evaluate((t) => [...document.querySelectorAll('aside li.item button')].find((b) => b.textContent.includes(t)).click(), text)
}
const remove = (page, latex) =>
  page.evaluate((latex) => {
    const flat = (s) => s.replace(/\\left|\\right|\s/g, '')
    ;[...document.querySelectorAll('aside li.item')].find((l) => flat(window.rowLatex(l)) === flat(latex)).querySelector('button[aria-label="削除"]').click()
  }, latex)
const rewrite = (page, from, to) =>
  page.evaluate(([from, to]) => {
    const flat = (s) => s.replace(/\\left|\\right|\s/g, '')
    const mf = [...document.querySelectorAll('aside li.item math-field')].find((f) => flat(f.value) === flat(from))
    mf.value = to
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, [from, to])
const undo = (page) => page.evaluate(() => document.querySelector('.undo-delete').click())
const shot = async (page, name) => shots && (await page.screenshot({ path: `${shots}/${name}.png` }))

/** 式 latex の行（li）を探して f に渡す */
const inRow = (page, latex, f) =>
  page.evaluate(([latex, f]) => {
    const flat = (s) => s.replace(/\\left|\\right|\s/g, '')
    const li = [...document.querySelectorAll('aside li.item')].find((l) => flat(window.rowLatex(l)) === flat(latex))
    return new Function('li', `return (${f})(li)`)(li)
  }, [latex, String(f)])
/** 行の説明の欄の全部の文（誤り・案内・ボタンも） */
async function rowText(page, latex) {
  await says(page, latex)
  return inRow(page, latex, (li) => {
    const copy = li.querySelector('.status').cloneNode(true)
    copy.querySelectorAll('.kind-ghost, .ms').forEach((g) => g.remove())
    return copy.textContent.replace(/\s+/g, ' ').trim()
  })
}
const eye = (page, latex) => inRow(page, latex, (li) => li.querySelector('button[aria-label="非表示にする"], button[aria-label="表示する"]').click())
const shown = (page, latex) => inRow(page, latex, (li) => {
  const p = window.__viewer.plots.get(Number(li.dataset.itemId))
  // 線が、親まで全部見えているか
  const seen = (o) => !o || (o.visible && seen(o.parent))
  let lines = 0
  const visit = (o) => {
    if (o.geometry?.attributes?.instanceStart && seen(o)) lines++
    o.children?.forEach(visit)
  }
  for (const o of Object.values(p ?? {})) if (o?.isObject3D) visit(o)
  return lines > 0
})
/** x = 0 をまたぐ線の数 */
const crossing = (page, latex) => inRow(page, latex, (li) => {
  const p = window.__viewer.plots.get(Number(li.dataset.itemId))
  let n = 0
  const visit = (o) => {
    const g = o.geometry?.attributes
    if (g?.instanceStart) for (let i = 0; i < g.instanceStart.count; i++) n += g.instanceStart.getX(i) * g.instanceEnd.getX(i) < 0 ? 1 : 0
    o.children?.forEach(visit)
  }
  for (const o of Object.values(p)) if (o?.isObject3D) visit(o)
  return n
})
/** 式 latex の行の、線だけの箱（印の点の雛形を数えない） */
const lineBox = (page, latex) => inRow(page, latex, (li) => {
  const p = window.__viewer.plots.get(Number(li.dataset.itemId))
  const box = [0, 1, 2].map(() => [Infinity, -Infinity])
  const visit = (o) => {
    const g = o.geometry?.attributes
    for (const a of g?.instanceStart ? [g.instanceStart, g.instanceEnd] : []) for (let i = 0; i < a.count; i++) {
      const v = [a.getX(i), a.getY(i), a.getZ(i)]
      if (v.every(Number.isFinite)) v.forEach((c, k) => { box[k] = [Math.min(box[k][0], c), Math.max(box[k][1], c)] })
    }
    o.children?.forEach(visit)
  }
  for (const o of Object.values(p)) if (o?.isObject3D) visit(o)
  return box.map((b) => b.map((v) => Math.round(v * 100) / 100))
})
/** 文字 text のボタンの、1 行目の式の欄からの高さ */
const buttonTop = (page, text) => page.evaluate((t) => {
  const b = [...document.querySelectorAll('aside li.item button')].find((e) => e.textContent.includes(t))
  return b ? Math.round(b.getBoundingClientRect().top - document.querySelector('aside li.item math-field').getBoundingClientRect().top) : null
}, text)
const noTime = (s) => s.replace(/[\d.]+ ms/g, '')

const C2 = String.raw`(z,w)\in\mathbb{C}^2`
const R4 = String.raw`(x,y,z,w)\in\mathbb{R}^4`
const CURVE = 'w^2=z^3-z'
const OTHER = 'x^2+y^2=4'

const TESTS = {
  async 消す・戻す・開き直す(browser) {
    const page = await open(browser)
    for (const l of [OTHER, CURVE]) await type(page, l)
    // 3 次元の表示では、今までの読み（z・w の文）。宣言すると、図のための次元を求める
    has('宣言の前', await says(page, CURVE), '（偽）')
    await type(page, C2)
    has('宣言の後', await says(page, CURVE), '宣言 (z, w) ∈ ℂ² の図は、4 つの実の座標')
    await press(page, '次元を 4 にする')
    await remove(page, C2)
    const plain = await says(page, CURVE)
    has('元の読み', plain, '陰関数')
    hasNot('元の読み', plain, '宣言')
    const [before, other] = [await picture(page, CURVE), await picture(page, OTHER)]
    await type(page, C2)
    has('宣言の行', await says(page, C2), 'z, w は複素数。この一覧の行で使います')
    const said = await says(page, CURVE)
    has('使う行', said, '連立方程式の曲線', '宣言 (z, w) ∈ ℂ²', 'x = Re z', '断面 w = 0')
    const drawn = await picture(page, CURVE)
    check('図が変わる', JSON.stringify(drawn) !== JSON.stringify(before), true)
    check('ほかの行の絵は同じ', await picture(page, OTHER), other)
    await shot(page, 'decl-curve')
    await remove(page, C2)
    check('消すと元の読み', await says(page, CURVE), plain)
    check('消すと元の図', await picture(page, CURVE), before)
    await undo(page)
    check('削除を戻す', await says(page, CURVE), said)
    check('削除を戻した図', await picture(page, CURVE), drawn)
    await rewrite(page, C2, R4)
    check('ℝ⁴ に書き換えると、元の図', [await says(page, CURVE), await picture(page, CURVE)], [plain, before])
    await rewrite(page, R4, C2)
    check('ℂ² に戻す', await says(page, CURVE), said)
    await page.waitForTimeout(800)
    await page.reload()
    await ready(page)
    check('開き直しても同じ', [await says(page, CURVE), await picture(page, CURVE)], [said, drawn])
    check('ほかの行の絵は、終わりまで同じ', await picture(page, OTHER), other)
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async まとまり(browser) {
    const page = await open(browser)
    await memo(page, '楕円曲線')
    await type(page, C2)
    await type(page, 'zw=1')
    await press(page, '次元を 4 にする')
    const alone = await says(page, 'zw=1')
    has('1 つなら名前は無い', alone, '宣言 (z, w) ∈ ℂ²: ')
    await memo(page, '実数の座標')
    await type(page, R4)
    await type(page, 'zw=x')
    has('自分のまとまりの宣言', await says(page, 'zw=1'), '「楕円曲線」のまとまり', '連立方程式の曲線')
    const real = await says(page, 'zw=x')
    has('実数のまとまり', real, '「実数の座標」のまとまり', '断面 w = 0')
    hasNot('実数のまとまり', real, '連立', 'Re z')
    has('宣言の行', await says(page, C2), 'このまとまりの行で使います')
    await shot(page, 'decl-groups')
    await remove(page, C2)
    const lost = await says(page, 'zw=1')
    has('消しても、ほかのまとまりへ黙って移らない', lost, '元の読みに戻しました', '「実数の座標」')
    await page.waitForTimeout(800)
    await page.reload()
    await ready(page)
    check('開き直しても同じ', await says(page, 'zw=1'), lost)
    await rewrite(page, 'zw=1', 'zw=2')
    // 同じまとまりで、違う台に宣言し直す: 上の行は前の宣言、下の行は新しい宣言
    await type(page, C2)
    await type(page, 'zw=3')
    has('宣言し直した下の行', await says(page, 'zw=3'), '「実数の座標、2 つ目の宣言から下」のまとまり', '連立方程式の曲線')
    check('上の行は前のまま', await says(page, 'zw=x'), real)
    hasNot('食い違いと言わない', await says(page, R4), '食い違って')
    await shot(page, 'decl-again')
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  // 実 4 軸・複素 2 変数・複素数と実数の 3 組を、メモの行なしで 1 枚に置く。1 組を変えても、ほかの 2 組は変わらない
  async 同居(browser) {
    const page = await open(browser)
    const [SPHERE, GRAPH, HELIX, SPAN] = ['x^2+y^2+z^2+w^2=4', 'w=z^3', 'z=e^{2it}', String.raw`0\le t\le2\pi`]
    const CR = String.raw`(z,t)\in\mathbb{C}\times\mathbb{R}`
    await type(page, R4)
    await type(page, SPHERE)
    await press(page, '次元を 4 にする')
    for (const l of [C2, GRAPH, CR, HELIX, SPAN]) await type(page, l)
    const all = async () => {
      await says(page, HELIX)
      const out = {}
      for (const l of [SPHERE, GRAPH, HELIX]) out[l] = [await says(page, l), await picture(page, l)]
      return out
    }
    const first = await all()
    for (const l of [SPHERE, GRAPH, HELIX]) console.log(`    ${l} → ${JSON.stringify(first[l])}`)
    has('球面', first[SPHERE][0], '断面 w = 0')
    hasNot('球面', first[SPHERE][0], '食い違', 'Re z')
    has('複素のグラフ', first[GRAPH][0], '宣言 (z, w) ∈ ℂ²', 'x = Re z')
    has('らせん', first[HELIX][0], '宣言 (z, t) ∈ ℂ × ℝ', '範囲の行 0 ≤ t ≤ 2')
    has('範囲の行', await says(page, SPAN), 't の範囲', '宣言した座標')
    check('どれも図がある', [SPHERE, GRAPH, HELIX].map((l) => first[l][1][0] > 0), [true, true, true])
    await shot(page, 'decl-three')
    const SMALL = 'x^2+y^2+z^2+w^2=1'
    await rewrite(page, SPHERE, SMALL)
    await says(page, SMALL)
    check('グラフは同じ', [await says(page, GRAPH), await picture(page, GRAPH)], first[GRAPH])
    check('らせんは同じ', [await says(page, HELIX), await picture(page, HELIX)], first[HELIX])
    await rewrite(page, SMALL, SPHERE)
    await remove(page, C2)
    await says(page, GRAPH)
    await undo(page)
    check('宣言を消して戻すと同じ', await all(), first)
    await page.waitForTimeout(800)
    await page.reload()
    await ready(page)
    check('開き直しても同じ', await all(), first)
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  // 別の行に書いた媒介変数の範囲（src/lib/spanRows.ts）
  async 範囲の行(browser) {
    const page = await open(browser)
    const [P, U, V] = ['P(u,v)=(u,v,uv)', String.raw`0\le u\le2`, String.raw`-1\le v\le1`]
    await type(page, OTHER)
    await type(page, P)
    const plain = [await says(page, P), await extent(page, P)]
    const other = await picture(page, OTHER)
    hasNot('範囲の行の前', plain[0], '範囲の行')
    for (const l of [U, V]) await type(page, l)
    has('面の説明', await says(page, P), '範囲の行 0 ≤ u ≤ 2、−1 ≤ v ≤ 1 の中だけ')
    const box = await extent(page, P)
    check('u ∈ [0,2]、v ∈ [−1,1]', box, [[0, 2], [-1, 1], [-2, 2]])
    has('範囲の行の説明', await says(page, U), 'u の範囲（P(u, v) に掛けています）')
    await shot(page, 'span-surface')
    await rewrite(page, U, String.raw`0\le u\le1`)
    await says(page, P)
    check('書き換える', await extent(page, P), [[0, 1], [-1, 1], [-1, 1]])
    await rewrite(page, String.raw`0\le u\le1`, U)
    await says(page, P)
    check('戻す', await extent(page, P), box)
    await remove(page, U)
    has('u の範囲だけ消す', await says(page, P), '範囲の行 −1 ≤ v ≤ 1 の中だけ')
    await undo(page)
    await says(page, P)
    check('削除を戻す', await extent(page, P), box)
    await page.waitForTimeout(800)
    await page.reload()
    await ready(page)
    await says(page, P)
    check('開き直す', await extent(page, P), box)
    await remove(page, P)
    has('P を消すと、今までの条件の行', await says(page, U), 'u のスライダーがまだありません')
    await undo(page)
    has('P を戻す', await says(page, U), 'u の範囲（P(u, v) に掛けています）')
    await says(page, P)
    check('P を戻した図', await extent(page, P), box)
    const R = 'R(u,v)=(u,v,3)'
    await type(page, R)
    has('両方', await says(page, U), 'P(u, v) と R(u, v) の両方に掛けています')
    check('R の図', await extent(page, R), [[0, 2], [-1, 1], [3, 3]])
    await remove(page, R)
    for (const l of [U, V]) await remove(page, l)
    check('範囲の行を消すと、元の図', [(await says(page, P)).replace(/[\d.]+ ms/, ''), await extent(page, P)], [plain[0].replace(/[\d.]+ ms/, ''), plain[1]])
    check('ほかの行の絵は同じ', await picture(page, OTHER), other)
    // スライダーの u があれば、条件の行
    await type(page, 'u=1')
    await type(page, U)
    hasNot('スライダーの条件', await says(page, U), '掛けています', 'スライダーがまだ')
    await says(page, P)
    check('P は既定の範囲', await extent(page, P), plain[1])
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 範囲の書き方(browser) {
    const page = await open(browser)
    const [Q, BOX] = [String.raw`Q(s,\theta)=(s\cos\theta,s\sin\theta)`, String.raw`(s,\theta)\in[0,2]\times[0,\pi]`]
    await type(page, BOX)
    await type(page, Q)
    has('直積', await says(page, BOX), 's, θ の範囲（Q(s, θ) に掛けています）')
    has('半円板の説明', await says(page, Q), '範囲の行 0 ≤ s ≤ 2、0 ≤ θ ≤ π の中だけ')
    check('半円板', (await extent(page, Q)).slice(0, 2), [[-2, 2], [0, 2]])
    await shot(page, 'span-half-disc')
    for (const l of [BOX, Q]) await remove(page, l)
    const [P, SQUARE] = ['P(u,v)=(u,v,u+v)', String.raw`(u,v)\in[0,1]^2`]
    for (const l of [P, SQUARE]) await type(page, l)
    await says(page, P)
    check('[0,1]²', await extent(page, P), [[0, 1], [0, 1], [0, 2]])
    await remove(page, SQUARE)
    // 三角形
    const [U, V] = [String.raw`u\in[0,2]`, String.raw`0\le v\le u`]
    for (const l of [U, V]) await type(page, l)
    has('三角形の説明', await says(page, P), '0 ≤ u ≤ 2、0 ≤ v ≤ u の中だけ')
    check('三角形', await extent(page, P), [[0, 2], [0, 2], [0, 4]])
    await shot(page, 'span-triangle')
    for (const l of [P, U, V]) await remove(page, l)
    const [F, T] = ['(u,v,t,u-v+t)', String.raw`0\le u,v,t\le1`]
    for (const l of [F, T]) await type(page, l)
    has('4 成分', await says(page, T), 'u, v, t の範囲')
    const said = await says(page, F)
    console.log(`    ${F} → ${said}`)
    const four = '次元を 4 にする'
    if (await page.evaluate((t) => [...document.querySelectorAll('aside li.item button')].some((b) => b.textContent.includes(t)), four)) await press(page, four)
    has('4 成分の説明', await says(page, F), '範囲の行 0 ≤ u ≤ 1、0 ≤ v ≤ 1、0 ≤ t ≤ 1 の中だけ')
    // 同じ行の後ろに範囲を書いたときと同じ図（4 次元の遠近があるので、座標の箱そのものは比べない）
    const INLINE = String.raw`(u,v,t,u-v+t)\ (0\le u,v,t\le1)`
    await type(page, INLINE)
    await says(page, INLINE)
    check('4 成分の図', [(await picture(page, F))[0] > 0, await picture(page, F)], [true, await picture(page, INLINE)])
    // 範囲の行でないもの
    const [D, C] = [String.raw`0\le x\le1`, String.raw`0\le k\le1`]
    for (const l of [D, C]) await type(page, l)
    hasNot('x の範囲は領域', await says(page, D), '掛けています', 'スライダー')
    has('使わない名前は、今までの案内', await says(page, C), 'k のスライダーがまだありません')
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 範囲のまとまり(browser) {
    const page = await open(browser)
    const [P, R, U, U2] = ['P(u,v)=(u,v,1)', 'R(u,v)=(u,v,2)', String.raw`0\le u\le1`, String.raw`2\le u\le3`]
    await memo(page, '一枚目')
    for (const l of [P, U]) await type(page, l)
    await memo(page, '二枚目')
    await type(page, R)
    has('上のまとまりの範囲', await says(page, R), '「一枚目」のまとまり')
    await type(page, U2)
    await says(page, R)
    check('自分のまとまりの範囲', [(await extent(page, P))[0], (await extent(page, R))[0]], [[0, 1], [2, 3]])
    await remove(page, U)
    const lost = await says(page, P)
    has('消しても、ほかのまとまりへ移らない', lost, '元の範囲に戻しました')
    await page.waitForTimeout(800)
    await page.reload()
    await ready(page)
    check('開き直しても同じ', (await says(page, P)).replace(/[\d.]+ ms/, ''), lost.replace(/[\d.]+ ms/, ''))
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  // 行に分けて書いた媒介変数の曲線・曲面（src/lib/jointRows.ts）
  async 分けた曲線(browser) {
    const page = await open(browser)
    const [Z, W, ONE] = ['z=2e^{it}', 'w=z^2', String.raw`(2\cos t,2\sin t,4\cos2t,4\sin2t)`]
    await type(page, OTHER)
    await type(page, Z)
    const alone = [await says(page, Z), await extent(page, Z)]
    await type(page, W)
    const said = await says(page, W)
    has('宣言なしの説明', said, 'z（式 ', 'と合わせた 1 本の曲線', 'x = Re z, y = Im z, z = Re w, w = Im w', '次元を 4 にしてください')
    has('合わせられた行', await says(page, Z), 'w（式 ', 'と合わせて 1 本の曲線', '図は 式 ')
    check('自分では描かない', (await picture(page, Z))[0], 0)
    // 3 次元の表示では、前の 3 つの座標: |z| = 2、Re w は −4 〜 4
    check('3 次元の影', await extent(page, W), [[-2, 2], [-2, 2], [-4, 4]])
    const other = await picture(page, OTHER)
    await shot(page, 'joint-3d')
    await press(page, '次元を 4 にする')
    const four = await says(page, W)
    hasNot('4 次元の説明', four, '次元を 4 にしてください')
    await type(page, ONE)
    await says(page, ONE)
    check('1 行の組と同じ図', [(await picture(page, W))[0] > 0, await picture(page, W)], [true, await picture(page, ONE)])
    const drawn = await picture(page, W)
    await type(page, C2)
    has('宣言を足す', await says(page, C2), 'z, w は複素数')
    check('宣言を足しても同じ図', [await says(page, W), await picture(page, W)], [four, drawn])
    check('ほかの行の絵は同じ', (await picture(page, OTHER))[0] > 0 && other[0] > 0, true)
    await shot(page, 'joint-4d')
    // 範囲の行
    const T = String.raw`0\le t\le\pi`
    await type(page, T)
    has('範囲の行の説明', await says(page, T), 't の範囲', '(z, w) の曲線')
    has('曲線の説明', await says(page, W), '範囲の行 0 ≤ t ≤ π の中だけ')
    check('上の半円だけ（y ≥ 0）', (await lineBox(page, W))[1][0], 0)
    await remove(page, T)
    check('範囲の行を消す', [await says(page, W), await picture(page, W)], [four, drawn])
    // 書き換える・消す・戻す・非表示・開き直す
    await rewrite(page, Z, 'z=3e^{it}')
    await says(page, W)
    check('z を書き換える', (await picture(page, W))[1] !== drawn[1], true)
    await rewrite(page, 'z=3e^{it}', 'z=x+iy')
    hasNot('媒介変数でなくなる', await says(page, W), '合わせた')
    await rewrite(page, 'z=x+iy', Z)
    check('z を戻す', [await says(page, W), await picture(page, W)], [four, drawn])
    await remove(page, W)
    has('w を消すと、足りないものを言う', await rowText(page, Z), 'w が決まっていない', 'w = … の行を足して')
    await undo(page)
    check('w を戻す', [await says(page, W), await picture(page, W)], [four, drawn])
    await remove(page, Z)
    hasNot('z を消すと、z の式の行', await says(page, W), '合わせた')
    await undo(page)
    check('z を戻す（消した後）', [await says(page, W), await picture(page, W)], [four, drawn])
    for (const l of [Z, W]) {
      await eye(page, l)
      await page.waitForTimeout(500)
      check(`${l} を非表示`, await shown(page, W), l === Z)
      await eye(page, l)
      check(`${l} を表示`, [await says(page, W), await picture(page, W), await shown(page, W)], [four, drawn, true])
    }
    await page.waitForTimeout(800)
    await page.reload()
    await ready(page)
    check('開き直す', [await says(page, W), await picture(page, W)], [four, drawn])
    // スライダー t があれば、今までどおり t の値での図
    await type(page, 't=1')
    hasNot('スライダーの t', await says(page, W), '合わせた')
    hasNot('スライダーの t（z の行）', await rowText(page, Z), '合わせ')
    await remove(page, 't=1')
    check('t を消すと曲線', [await says(page, W), await picture(page, W)], [four, drawn])
    console.log(`    単独の z: ${JSON.stringify(alone)}`)
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 分けた曲線の形(browser) {
    const page = await open(browser)
    const clear = async (...rows) => { for (const l of rows) await remove(page, l) }
    // z = t + i/3、w = 1/z
    const [A, B, T] = [String.raw`z=t+\frac{i}{3}`, String.raw`w=\frac{1}{z}`, String.raw`-2\le t\le2`]
    for (const l of [A, B, T]) await type(page, l)
    has('説明', await says(page, B), 'z（式 1）と合わせた 1 本の曲線', '範囲の行 −2 ≤ t ≤ 2 の中だけ')
    check('x は t、y は 1/3', (await lineBox(page, B)).slice(0, 2), [[-2, 2], [0.33, 0.33]])
    // Re w = t/(t² + 1/9) の端は ±3/2（t = ±1/3）
    check('Re w', (await extent(page, B))[2], [-1.5, 1.5])
    await shot(page, 'joint-inverse')
    // z = t なら t = 0 で切れる
    await rewrite(page, A, 'z=t')
    has('極のある曲線', await says(page, B), '1 本の曲線')
    check('x = 0 をまたぐ線は無い', await crossing(page, B), 0)
    await shot(page, 'joint-pole')
    await clear('z=t', B, T)
    // 曲面
    const [P, Q, R, S] = [String.raw`z=re^{i\theta}`, 'w=z^3', String.raw`0\le r\le1`, String.raw`0\le\theta\le2\pi`]
    for (const l of [P, Q]) await type(page, l)
    has('範囲が足りない', await rowText(page, Q), 'r, θ の範囲の行')
    for (const l of [R, S]) await type(page, l)
    has('曲面の説明', await says(page, Q), 'と合わせた 1 枚の曲面（r, θ を動かす）', '0 ≤ r ≤ 1、0 ≤ θ ≤ 2 π の中だけ')
    check('円板の上', await extent(page, Q), [[-1, 1], [-1, 1], [-1, 1]])
    has('r の範囲の行', await says(page, R), 'r の範囲', '(z, w) の曲面')
    await shot(page, 'joint-surface')
    await clear(P, Q, R, S)
    // 合わせられない
    await type(page, C2)
    for (const l of ['z=e^{it}', 'w=e^{is}']) await type(page, l)
    has('名前が違う', await rowText(page, 'w=e^{is}'), '媒介変数の名前が違う', 'z は t', 'w は s')
    await rewrite(page, 'w=e^{is}', 'z=e^{2it}')
    has('z が 2 回', await rowText(page, 'z=e^{it}'), 'z を 2 つの行（式 ', 'が決めている')
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 実数の座標(browser) {
    const page = await open(browser)
    const [X, Y, Z] = [String.raw`x=\cos t`, String.raw`y=\sin t`, String.raw`z=\frac{t}{4}`]
    for (const l of [X, Y]) await type(page, l)
    await page.waitForFunction(() => document.querySelector('aside').textContent.includes('の 1 本の曲線として描く'))
    const before = [await rowText(page, X), await rowText(page, Y)]
    check('案内', (await buttonTop(page, '(x, y) の 1 本の曲線として描く')) !== null, true)
    hasNot('押すまで合わせない', before.join(' '), '合わせた')
    const spot = await buttonTop(page, '1 本の曲線として描く')
    await press(page, '1 本の曲線として描く')
    has('押した後', await says(page, Y), 'x（式 1）と合わせた 1 本の曲線')
    check('円', (await extent(page, Y)).slice(0, 2), [[-1, 1], [-1, 1]])
    check('ボタンは動かない', await buttonTop(page, '別々の式に戻す'), spot)
    await shot(page, 'joint-real')
    await type(page, Z)
    await press(page, '(x, y, z) の 1 本の曲線として描く')
    has('らせん', await says(page, Z), 'x（式 1）、y（式 ', 'と合わせた 1 本の曲線')
    check('らせんの高さ', (await lineBox(page, Z))[2], [0, 1.57])
    await page.waitForTimeout(800)
    await page.reload()
    await ready(page)
    has('開き直す', await says(page, Z), '1 本の曲線')
    await remove(page, Z)
    has('z を消すと円', await says(page, Y), 'x（式 1）と合わせた 1 本の曲線')
    await press(page, '別々の式に戻す')
    await page.waitForTimeout(1500)
    check('元の読み', [await rowText(page, X), await rowText(page, Y)].map(noTime), before.map(noTime))
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 分けた曲線390(browser) {
    const page = await open(browser, true)
    const rows = [String.raw`x=\cos t`, String.raw`y=\sin t`, 'z=2e^{is}', 'w=z^2', String.raw`0\le s\le\pi`]
    for (const l of rows) await type(page, l)
    has('曲線', await says(page, 'w=z^2'), '合わせた 1 本の曲線')
    const wide = () => page.evaluate(() => [...document.querySelectorAll('aside .status *')].filter((e) => e.getBoundingClientRect().right > innerWidth + 0.5).map((e) => e.textContent.slice(0, 40)))
    check('はみ出さない', await wide(), [])
    const at = fromFirst(await tops(page))
    const spot = await buttonTop(page, '1 本の曲線として描く')
    await press(page, '1 本の曲線として描く')
    await says(page, rows[1])
    check('押しても、行とボタンの位置は同じ', [fromFirst(await tops(page)), await buttonTop(page, '別々の式に戻す')], [at, spot])
    check('はみ出さない（押した後）', await wide(), [])
    await shot(page, 'joint-390')
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 整数の宣言(browser) {
    const page = await open(browser)
    await page.evaluate(() => [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === '2D')?.click())
    const [D, ROW, SET] = [String.raw`(n,x)\in\mathbb{Z}\times\mathbb{R}`, String.raw`x^2+n^2\le5`, String.raw`\{(x,n)\in\mathbb{R}\times\mathbb{Z}\mid x^2+n^2\le5\}`]
    for (const l of [D, ROW, SET]) await type(page, l)
    has('宣言の行', await says(page, D), 'n は整数、x は実数')
    has('使う行', await says(page, ROW), '宣言 (n, x) ∈ ℤ × ℝ')
    check('集合と同じ図', await extent(page, ROW), await extent(page, SET))
    check('高さは −2 〜 2', (await extent(page, ROW))[1], [-2, 2])
    await shot(page, 'decl-whole')
    const Q = String.raw`(n,x)\in\mathbb{Q}\times\mathbb{R}`
    await rewrite(page, D, Q)
    has('有理数は理由', await says(page, ROW), 'n は有理数', '描いていません')
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 偏角(browser) {
    const page = await open(browser)
    const say = async (l) => [await says(page, l), await page.evaluate((l) => {
      const flat = (s) => s.replace(/\\left|\\right|\s/g, '')
      return [...document.querySelectorAll('aside li.item')].find((r) => flat(window.rowLatex(r)) === flat(l))?.textContent.replace(/\s+/g, ' ') ?? ''
    }, l)].join(' ')
    const zero = [String.raw`\arg0`, String.raw`\operatorname{Arg}0`, String.raw`\operatorname{atan2}(0,0)`]
    const fine = [String.raw`\arg(-1)`, String.raw`\arg(1+i)`, String.raw`\operatorname{atan2}(0,-1)`, String.raw`\operatorname{arctan2}(1,1)`]
    for (const l of [...zero, ...fine]) await type(page, l)
    for (const l of zero) has(l, await say(l), '0 の偏角は決まりません')
    for (const l of fine) hasNot(l, await say(l), '決まりません', '使えません', '定義されません')
    has('引数の順', await say(fine[2]), '引数は y, x の順')
    await shot(page, 'zero-angle')
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 範囲390(browser) {
    const page = await open(browser, true)
    const rows = ['P(u,v)=(u,v,uv)', 'R(u,v)=(u,v,3)', String.raw`(u,v)\in[0,1]\times[0,\frac{\pi}{2}]`, String.raw`\operatorname{atan2}(0,-1)`]
    for (const l of rows) await type(page, l)
    has('範囲の行', await says(page, rows[2]), 'P(u, v) と R(u, v) の両方に掛けています')
    check('はみ出さない', await page.evaluate(() => [...document.querySelectorAll('aside .info, aside .error, aside .add-slider')].filter((e) => e.getBoundingClientRect().right > innerWidth + 0.5).map((e) => e.textContent.slice(0, 40))), [])
    await shot(page, 'span-390')
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
  async 幅390(browser) {
    const page = await open(browser, true)
    for (const l of [C2, String.raw`\left|z\right|^2+\left|w\right|^2=1`, OTHER]) await type(page, l)
    has('足りない次元', await says(page, String.raw`|z|^2+|w|^2=1`.replace(/\|(.)\|/g, String.raw`\left|$1\right|`)), '次元を 4 以上にしてください')
    const over = await page.evaluate(() => [...document.querySelectorAll('aside .info, aside .error, aside .add-slider')].filter((e) => e.getBoundingClientRect().right > innerWidth + 0.5).map((e) => e.textContent.slice(0, 40)))
    check('はみ出さない', over, [])
    const other = await picture(page, OTHER)
    const at = fromFirst(await tops(page))
    await press(page, '次元を 4 にする')
    const s = await says(page, String.raw`\left|z\right|^2+\left|w\right|^2=1`)
    has('球面の断面', s, '陰関数', '宣言 (z, w) ∈ ℂ²', '断面 w = 0')
    check('押しても、その行までの位置は同じ', fromFirst(await tops(page)), at)
    check('ほかの行の絵は同じ', await picture(page, OTHER), other)
    check('はみ出さない（図の後）', await page.evaluate(() => [...document.querySelectorAll('aside .info')].filter((e) => e.getBoundingClientRect().right > innerWidth + 0.5).length), 0)
    await shot(page, 'decl-390')
    check('console の誤り', page.errors, [])
    await page.context().close()
  },
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false })
  try {
    for (const [name, f] of Object.entries(TESTS)) {
      if (!name.includes(only)) continue
      console.log(`-- ${name}`)
      await f(browser)
    }
  } finally {
    await browser.close()
  }
  console.log(failures.length === 0 ? '全部 OK' : `${failures.length} 件失敗: ${failures.join('、')}`)
  process.exitCode = failures.length === 0 ? 0 : 1
})()
