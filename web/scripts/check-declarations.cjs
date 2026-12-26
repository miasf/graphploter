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
  return { latex: li.querySelector('math-field')?.value ?? '', text: [...copy.querySelectorAll('.info, .error, .add-slider')].map((e) => e.textContent.replace(/\s+/g, ' ').trim()).join(' | ') }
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
    const li = [...document.querySelectorAll('aside li.item')].find((l) => flat(l.querySelector('math-field')?.value ?? '') === flat(latex))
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
    ;[...document.querySelectorAll('aside li.item')].find((l) => flat(l.querySelector('math-field')?.value ?? '') === flat(latex)).querySelector('button[aria-label="削除"]').click()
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
