// リーマン和（文書 28 の RL4）の画面側のテスト: 計算エンジンに届く文・本来の形の LaTeX が読み戻せること・積分の近似を 3 行にする・厳密値を残す行。
// 実行: npm test -- riemannView
import { latexToText, riemannDisplay } from './latex.ts'
import { SAMPLES } from './samples/views/riemann.ts'
import { keepsExact, sumRows } from './views/riemannRows.ts'
import { READY_FEATURES, VIEW_KEYS } from './views/viewNames.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const plain = (latex: string) => {
  try {
    return latexToText(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り ${(e as Error).message}`
  }
}

// 1. 計算エンジンが作る本来の形（core/tests/view_riemann.rs と同じ文）を、行として読み戻せる
const forms: [string, string][] = [
  [raw`R\left(f,\Delta,\zeta\right)`, 'R(f,{Delta},{zeta})'],
  [raw`\sum_{k=1}^{4}f\left(\zeta_{k}\right)\left(x_{k}-x_{k-1}\right)`, '@sum(k,1,4)f({zeta}_(k))(x_(k)-x_(k-1))'],
  [raw`\sum_{k=1}^{n}\left(\frac{k}{n}\right)^{2}\cdot \frac{1}{n}`, '@sum(k,1,n)(((k)/(n)))^(2)*((1)/(n))'],
  [raw`\sum_{k=1}^{4}\sup_{x\in\left[x_{k-1},x_{k}\right]}f\left(x\right)\cdot \left(x_{k}-x_{k-1}\right)`, '@sum(k,1,4)@max(x,x_(k-1),x_(k))f(x)*(x_(k)-x_(k-1))'],
  [raw`\zeta_k\in\left[x_{k-1},x_k\right]`, '{zeta}_(k)∈[x_(k-1),x_(k)]'],
]
for (const [latex, want] of forms) check(latex, plain(latex), want)

// 2. 「∫ 積分を描く」の近似を 3 行に
const rows = (latex: string, method: 'left' | 'mid' | 'right' | 'trap', n: number, taken: string[] = []) => {
  const v = riemannDisplay(latex, method, n)
  return v && !('error' in v) ? sumRows(v, method, taken) : null
}
check('右端の 3 行', rows(raw`\int_0^1x^2dx`, 'right', 4), [
  { latex: raw`\Delta=\operatorname{partition}\left(\left[0,1\right],4\right)` },
  { latex: raw`\zeta_k\in\left[x_{k-1},x_k\right]`, view: { pick: 'right' } },
  { latex: raw`R\left(x^2,\Delta,\zeta\right)` },
])
// 積分の変数が t なら、x の式に
check('変数 t', rows(raw`\int_{0}^{\pi}\sin t\,dt`, 'mid', 3)?.map((r) => plain(r.latex))[2], 'R(sinx,{Delta},{zeta})')
// もうある名前は避ける
check('名前', rows(raw`\int_0^1x^2dx`, 'left', 4, ['Delta', 'zeta'])?.map((r) => plain(r.latex)), ['{Delta}_1={partition}([0,1],4)', '{xi}_(k)∈[x_(k-1),x_(k)]', 'R(x^(2),{Delta}_1,{xi})'])
check('台形則は行にしない', rows(raw`\int_0^1x^2dx`, 'trap', 4), null)
check('向きが逆の積分', rows(raw`\int_1^0x^2dx`, 'left', 4), null)

// 3. 厳密値を今までどおり頼む行: ふつうの Σ だけ（分割・代表点の ⚙ は厳密値の Worker に届かない）
const over = { feature: 'riemann', over: true }
check('Σ f(k/n)/n', keepsExact(over, plain(raw`\frac1n\sum_{k=1}^{n}f\left(\frac kn\right)`)), true)
check('ζ を使う Σ', keepsExact(over, plain(raw`\sum_{k=1}^{n}f\left(\zeta_k\right)\Delta x_k`)), false)
check('R(f,Δ)', keepsExact(over, plain(raw`R\left(f,\Delta\right)`)), false)
check('上積分', keepsExact({ feature: 'darboux', over: true }, '@upint(x,0,1)(x)'), true)
check('∫_A f dμ', keepsExact({ feature: 'measure', over: true }, '@lebint([0,1];mu)(x)'), true)
check('測度の定義', keepsExact({ feature: 'measure', over: false }, 'mu=2{lambda}'), false)
check('ほかの機能', keepsExact({ feature: 'data', over: true }, 'x'), false)

// 4. キーとサンプル
check('キー', READY_FEATURES.includes('riemann') && VIEW_KEYS.some((k) => k.feature === 'riemann'), true)
const samples = Object.values(SAMPLES).flat()
check('サンプルの数', samples.length, 5)
for (const s of samples) {
  for (const i of s.items) {
    check(`${s.label}: ${i.latex}`, plain(i.latex).startsWith('誤り'), false)
    if (i.param) check(`${s.label}: スライダーの名前 ${i.param}`, /^[wxyztr]$/.test(i.param), false)
  }
}

if (failures > 0) throw new Error(`${failures} 個の食い違い`)
console.log('リーマン和の読みと行: 全部一致')
