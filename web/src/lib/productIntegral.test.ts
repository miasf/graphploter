// 積の積分 ∏_a^b (I + A(s) ds)・P exp ∫（文書 41 の CG6）の、計算エンジンの文への変換。実行: npm test
// 値・読みの確かめは core/tests/matrix_integral.rs。ここは LaTeX の書き方の揺れと、今までの読みが変わらないこと
import { latexToSetText, latexToText } from './latex.ts'
import { valueDefinitionNames } from './valueDefs.ts'

const raw = String.raw
let failures = 0
function check(latex: string, want: string) {
  for (const [name, convert] of [['保存した行', latexToText], ['新しい行', latexToSetText]] as const) {
    let got: string
    try {
      got = convert(latex).replace(/\s+/g, '')
    } catch (e) {
      got = `誤り: ${(e as Error).message}`
    }
    if (got !== want.replace(/\s+/g, '')) {
      failures++
      console.log(`NG  ${latex}（${name}）\n    ${got}\n  → ${want}`)
    }
  }
}

const unit = '(@prodint(s,0,1)(I+A(s){dstep}))'
// 範囲の書き方
check(raw`\prod_0^1\left(I+A\left(s\right)\,ds\right)`, unit)
check(raw`\prod_{0}^{1}(I+A(s)ds)`, unit)
check(raw`\prod^1_0\left(I+A\left(s\right)\,ds\right)`, unit)
check(raw`\prod_{s=0}^{1}\left(I+A\left(s\right)\,ds\right)`, unit)
check(raw`\prod_{s\in\left[0,1\right]}\left(I+A\left(s\right)\,ds\right)`, unit)
check(raw`\prod\limits_{0}^{1}\left(I+A\left(s\right)\,\mathrm{d}s\right)`, unit)
check(raw`\prod_{t}^{2\pi}\left[I+B\left(\tau\right)\,d\tau\right]`, '(@prodint(tau,t,2pi)(I+B(tau){dstep}))')
// 中身の書き方。順は変えない
check(raw`\prod_0^1\left(1+s\,ds\right)`, '(@prodint(s,0,1)(1+s{dstep}))')
check(raw`\prod_0^1\left(I+ds\,A\left(s\right)\right)`, '(@prodint(s,0,1)(I+{dstep}A(s)))')
check(raw`\prod_0^1e^{A\left(s\right)\,ds}`, '(@prodint(s,0,1)(exp(A(s){dstep})))')
check(raw`\prod_0^1\exp\left(A\left(s\right)\,ds\right)`, '(@prodint(s,0,1)(exp(A(s){dstep})))')
check(raw`\prod_0^1\left(I+A\left(s\right)\,ds\right)\begin{pmatrix}1\\0\end{pmatrix}`, `${unit}⟦1;0⟧`)
check(raw`\prod_0^1\left(I+\frac{d}{ds}B\left(s\right)\,ds\right)`, '(@prodint(s,0,1)(I+@diff(s)B(s){dstep}))')
check(raw`\det\prod_0^1\left(I+A\left(s\right)\,ds\right)`, `@det${unit}`)
// 順序のある指数関数
const exp = '(@pexp(s,0,1)(A(s)))'
check(raw`\operatorname{P}\exp\int_0^1A\left(s\right)\,ds`, exp)
check(raw`\mathcal{P}\exp\left(\int_0^1A\left(s\right)\,ds\right)`, exp)
check(raw`\mathcal T\exp\left\{\int_0^1A\left(s\right)\,ds\right\}`, exp)
check(raw`\mathrm{T}\,e^{\int_0^1A\left(s\right)\,ds}`, exp)
check(raw`\mathcal{T}\exp\left(-i\int_0^tH\left(s\right)\,ds\right)`, '(@pexp(s,0,t)(-i(H(s))))')
check(raw`\mathcal{P}\prod_0^1\left(I+A\left(s\right)\,ds\right)`, unit)
// 今までの読みは変わらない
check(raw`\prod_{n=1}^{4}\left(1+n\right)`, '@prod(n,1,4)(1+n)')
check(raw`\prod_{k=1}^{3}\left(1+k\,d\,s\right)`, '@prod(k,1,3)(1+kds)')
check(raw`\prod_{i=1}^{2}A_i`, '@prod(i,1,2)A_(i)')
check(raw`\exp\int_0^1s\,ds`, latexToText(raw`\exp\int_0^1s\,ds`))
check(raw`\int_0^1\left(s,s^2\right)\,ds`, '@int(s,0,1)((s,s^(2)))')
check(raw`A^{\mathrm{T}}\prod_0^1\left(I+A\left(s\right)\,ds\right)`, `A^(T)${unit}`)

// 隠した行 P = ∏…・m = ∫… も、値の定義と見分ける（計算しないので、計算エンジンの答えが無い）
const rows = [raw`A\left(s\right)=\begin{pmatrix}0&1\\s&0\end{pmatrix}`, raw`P=\prod_0^1\left(I+A\left(s\right)\,ds\right)`, raw`m=\int_0^1\left(s,s^2\right)\,ds`, raw`B=\int_0^1A\left(s\right)\,ds`, raw`c=\int_0^1s\,ds`, raw`k=\prod_0^1\left(1+s\,ds\right)`]
const names = valueDefinitionNames(rows.map((r) => latexToSetText(r)), ['A']).join(' ')
if (names !== ' P m B  ') {
  failures++
  console.log(`NG  隠した行の定義の名前: 「${names}」`)
}

if (failures > 0) {
  console.error(`${failures} 個の失敗`)
  process.exit(1)
}
console.log('productIntegral: OK')
