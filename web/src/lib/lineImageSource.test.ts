// @ts-ignore node の型を入れていない
import { existsSync, readFileSync } from 'node:fs'
// 定義域に線を描ける写像の行（lineImageSource.ts）: 行の読み方と、計算エンジンの値（手計算の像と比べる）
import { latexToText } from './latex.ts'
import { Tracer, type Point } from './lineImage.ts'
import { componentsOf, joinValues, lineMapOf, valueText, type LineMap } from './lineImageSource.ts'

const R = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

check('成分', [componentsOf('(a,f(b,c),d)'), componentsOf('((a,b))'), componentsOf('⟦x;y⟧'), componentsOf('(a)+(b)'), componentsOf('(a+b)'), componentsOf('⟦1,2;3,4⟧')], [['a', 'f(b,c)', 'd'], ['a', 'b'], ['x', 'y'], null, null, null])

const of = (l: string, named = '') => lineMapOf(l, (a) => named.includes(a))
/** [ℂ の写像か, 成分の数, 図の数] */
const shape = (l: string, named = '') => { const m = of(l, named); return m && [m.complex, m.outs, m.frames.length] }
// 同じ写像は、どの書き方でも同じ読み方
const C2 = [R`f\left(z\right)=\left(z^2,\frac{1}{z}\right)`, R`f\colon\mathbb C\to\mathbb C^2,\ f(z)=(z^2,\frac1z)`, R`f:\mathbb{C}\to\mathbb{C}^{2},\ z\mapsto(z^2,\frac{1}{z})`, R`z\mapsto\left(z^2,\frac1z\right)`, R`f(z)=\begin{pmatrix}z^2\\\frac1z\end{pmatrix}`]
for (const l of C2) check(l, shape(l), [true, 2, 2])
const R4 = [R`F(u,v)=(u,v,u^2-v^2,2uv)`, R`F:\mathbb R^2\to\mathbb R^4,\ (u,v)\mapsto(u,v,u^2-v^2,2uv)`, R`(u,v)\mapsto(u,v,u^2-v^2,2uv)`, R`F(u,v)=\begin{pmatrix}u\\v\\u^2-v^2\\2uv\end{pmatrix}`]
for (const l of R4) check(l, shape(l), [false, 4, 2])
check('ℂ → ℂ', [R`f(z)=z^2`, R`z^2+1`, R`z\mapsto z^2`, R`g:\mathbb C\to\mathbb C,\ g(z)=\bar z`, R`h(\zeta)=e^\zeta`].map((l) => shape(l)), Array(5).fill([true, 1, 1]))
check('奇数の成分', [shape(R`P(s,t)=(s,t,st)`), shape(R`F(x,y)=x(1,2,3)+y(0,1,0)`)], [[false, 3, 2], [false, 3, 2]])
check('ほかの行で決めた複素数の文字', [shape(R`f(s)=(s^2,s)`, 's'), shape(R`f(s)=(s^2,s)`)], [[true, 2, 2], null])
// 読まない行: 曲線・グラフ・等式・一部だけの定義域・書きかけ
for (const l of [R`f(x)=x^2`, R`\gamma(t)=(\cos t,\sin t)`, R`f(x,y)=x+y`, R`x^2+y^2=1`, R`F(x,y,z)=(x,y,z)`, R`f:\mathbb C\setminus\{0\}\to\mathbb C,\ z\mapsto\frac1z`, R`z=x^2`, '', R`f(z)=`, R`F(u,u)=(u,u)`]) check(`読まない: ${l}`, of(l), null)
check('題', [of(R`F(u,v)=(u,v,uv)`)!.frames.map((f) => f.title), of(C2[0])!.frames.map((f) => f.title), of(R`F_1(x,y)=(x,y)`)!.frames[0].up], [['(F₁, F₂)', '(F₁, F₃)'], ['f₁(z)', 'f₂(z)'], 'F₁ の成分 2'])
check('値の文', [
  valueText(of(C2[0])!, [1, 1], [0, 2, 0.5, -0.5]), valueText(of(C2[0])!, [0, 0], null), valueText(of(R`F(u,v)=(u,v,uv)`)!, [2, 3], [2, 3, 2, 6]),
], ['z = 1+i ↦ (2i, 0.5−0.5i)', 'z = 0 ↦ 値がありません', '(2, 3) ↦ (2, 3, 6)'])
check('1 つでも値が無ければ、無い', joinValues([[[1, 2], [3, 4]], [[5, 6], null]]), [[1, 2, 5, 6], null])

// ---- 計算エンジンの値 ----
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('lineImageSource: WASM が無いので、計算エンジンとのつなぎは飛ばした（npm run wasm -- --fast）')
else {
  const core = await import(new URL('../wasm-core/graph_core.js', import.meta.url).href)
  core.initSync({ module: readFileSync(wasm) })
  const ask = (m: LineMap, points: Point[], params: Record<string, number> = {}, defs = '') => joinValues(m.asks.map((source) => {
    core.definitions([defs, m.own, source].filter(Boolean).join('\n'))
    const answer = core.view_ask('imagepane', `points;${points.flat().join(',')}`, source, Object.keys(params).join(','), new Float64Array(Object.values(params).flatMap((v) => [v, 0])))
    const { ok } = JSON.parse(answer.head()) as { ok: (number[] | null)[] }
    answer.free()
    return ok
  }))
  const round = (v: readonly (readonly number[] | null)[]) => v.map((p) => p && p.map((x) => +x.toFixed(9) + 0))
  const values = (name: string, l: string, points: Point[], want: (number[] | null)[], params = {}, defs = '', named = '') => {
    try {
      check(name, round(ask(of(l, named)!, points, params, defs)), want)
    } catch (e) {
      check(`${name}: ${l}`, String(e), want)
    }
  }
  // (1 + i)² = 2i、1/(1 + i) = (1 − i)/2。0 では 1/z の値が無い
  for (const l of C2) values('ℂ → ℂ²', l, [[1, 1], [0, 0], [2, 0]], [[0, 2, 0.5, -0.5], null, [4, 0, 0.5, 0]])
  // (2, 3) → (2, 3, −5, 12)
  for (const l of R4) values('ℝ² → ℝ⁴', l, [[2, 3], [0, -1]], [[2, 3, -5, 12], [0, -1, -1, 0]])
  values('スライダー', R`f(z)=(az,z+a)`, [[1, 2]], [[3, 6, 4, 2]], { a: 3 })
  values('共役', R`f(\zeta)=(\bar\zeta,\zeta)`, [[1, 2]], [[1, -2, 1, 2]])
  values('実数だけの成分', R`f(z)=(1,|z|,\operatorname{Re}z)`, [[3, 4]], [[1, 0, 5, 0, 3, 0]])
  values('決めた文字', R`f(s)=(s^2,is)`, [[1, 1]], [[0, 2, -1, 1]], {}, '', 's')
  values('ほかの行の関数', R`f(z)=(g(z),g(g(z)))`, [[1, 0]], [[2, 0, 5, 0]], {}, 'g(z)=z^2+1')
  values('奇数の成分', R`P(s,t)=(s,t,st)`, [[2, 3]], [[2, 3, 2, 6]])
  values('組の和', R`F(x,y)=x(1,2,3)+y(0,1,0)`, [[2, 5]], [[2, 9, 2, 6]])
  values('1 つの式', R`z^2+1`, [[0, 1]], [[0, 0]])
  values('値の無い所', R`F(u,v)=(u,\sqrt{1-u^2-v^2})`, [[0, 0], [1, 1], [0.6, 0]], [[0, 1], null, [0.6, 0.8]])

  /** 線の像の、つながった所の数 */
  const parts = (l: string, p: number[], params = {}) => {
    const m = of(l)!
    const t = new Tracer()
    t.add(p)
    while (t.step((q) => ask(m, q, params)));
    return t.image(0).parts
  }
  check('0 を通る線: 1/z で分かれる', parts(C2[0], [-1, -0.5, 1, 0.5]).length, 2)
  // サンプルの線分: 1/z の実部の符号は、1 本の中で変わらない
  check('極の両側をつながない', parts(C2[0], [-1.5, -0.75, 1, 0.5]).map((l) => new Set(l.map((v) => Math.sign(v[2]))).size), [1, 1])
  check('0 を通らない線', parts(C2[0], [-1, 0.5, 1, 0.5]).length, 1)
  check('主値の log', [parts(R`f(z)=(z,\ln z)`, [-1, 0.5, -1, -0.4]).length, parts(R`f(z)=(z,\ln z)`, [1, 0.5, 1, -0.4]).length], [2, 1])
  check('√z の枝分かれの点', parts(R`f(z)=\sqrt z`, [-1, 0, 0.6, 0]).length, 1)
  check('スライダーで極が動く', [0, 0.5].map((a) => parts(R`f(z)=(z,\frac1{z-ai})`, [-1, 0, 0.9, 0], { a }).length), [2, 1])
  {
    const [line] = parts(R4[0], [0, 0, 1, 1])
    // (t, t) → (t, t, 0, 2t²)
    check('像の終わり', round([line[0], line.at(-1)!]), [[0, 0, 0, 0], [1, 1, 0, 2]])
    check('像の途中', line.every((v) => Math.abs(v[2]) < 1e-9 && Math.abs(v[3] - 2 * v[0] ** 2) < 1e-9), true)
  }
  console.log(`lineImageSource: 計算エンジンとのつなぎも確かめた（${latexToText('z')}）`)
}
if (failures) throw new Error(`${failures} 個が落ちた`)
console.log('lineImageSource: ok')
