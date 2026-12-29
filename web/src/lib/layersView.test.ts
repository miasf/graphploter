// 値域を刻む和・層の積み重ね・収束の種類（文書 28 の RL7）の読みと、列の定義の行の名前・サンプルの決まり。実行: npm test -- layersView
// 値と絵の正しさは core/tests/view_layers.rs
import { latexToText } from './latex.ts'
import { viewDefinitionName } from './views/viewNames.ts'
import { SAMPLES } from './samples/views/measure.ts'

const raw = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// 1. LaTeX から計算エンジンの文へ（空白は除いて比べる）
for (const [latex, text] of [
  [raw`y=\mu\left(\left\{f>x\right\}\right)`, 'y=mu(⦃f>x⦄)'],
  [raw`y=\lambda\left(\left\{t\in\left[0,2\right]\mid f\left(t\right)>x\right\}\right)`, 'y={lambda}(⦃t∣(t∈[0,2])∧(f(t)>x)⦄)'],
  [raw`\int_0^{\infty}\mu\left(\left\{f>t\right\}\right)dt`, '@int(t,0,∞)(mu(⦃f>t⦄))'],
  [raw`\sum_{k=1}^{n}y_{k-1}\mu\left(f^{-1}\left(\left[y_{k-1},y_k\right)\right)\right)`, '@sum(k,1,n)y_(k-1)mu(f^(-1)([y_(k-1),y_(k))))'],
  [raw`f_n\to0\text{ a.e.},0\le x\le1`, '@tends((f_(n)),(0a.e.,0<=x<=1))'],
]) {
  check(latex, latexToText(latex).replace(/\s+/g, ''), text)
}

// 2. 番号の式で決めた関数の列は定義の行（ほかの行へ渡る）。特殊関数の名前の方程式・数列・ふつうの関数は、ここでは定義にしない
for (const [text, name] of [
  ['f_(n)(x)=x^(n)', 'f'],
  ['g_(n)(x)=n @indicator( @cases(1, 0<x<((1)/(n)); 0) )', 'g'],
  ['P_(n)(x)=0', null],
  ['P_(n)(x)=x^(n)', 'P'],
  ['T_(n)(x)=cos(n arccos(x))', 'T'],
  ['H_(n)(x)=ln(x)', null],
  ['a_(n)=((1)/(n))', null],
  ['f_(n)(x)', null],
] as const) {
  check(text, viewDefinitionName(text), name)
}

// 3. サンプル: スライダーの名前に座標・媒介変数の文字を使わない・⚙ の鍵は計算エンジンが読むものだけ
const KEYS = /^(?:graph|slicen?|slicenodes|bars|modes(?:eps|p)?|cut\.\d+\.m?\d+|paint|atoms|stages)$/
for (const s of Object.values(SAMPLES).flat()) {
  check(s.label, s.items.some((i) => /^[wxyztr]$/.test(i.param ?? '')), false)
  for (const i of s.items) check(`${s.label} ⚙`, Object.keys(i.options?.view ?? {}).filter((k) => !KEYS.test(k)), [])
}
check('刻む絵・収束の表のサンプル', ['slice', 'modes'].map((k) => Object.values(SAMPLES).flat().filter((s) => s.items.some((i) => i.options?.view?.[k] === true)).length), [2, 1])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('layersView.test.ts: ok')
