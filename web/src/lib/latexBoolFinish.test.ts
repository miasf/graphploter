// ブール代数の仕上げ（文書 32 の BA12）で足した読み: 番号つきの文字・4 つ以上の成分・1 文字の写像、⊞・⊠。
// 計算エンジンの側は core/tests/bool_finish.rs。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'
import { viewDefinitionName } from './views/viewNames.ts'

let failures = 0
const clean = (f: (s: string) => string, latex: string) => {
  try {
    return f(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}
function check(latex: string, want: string, name: string | null = null) {
  for (const [what, got, right] of [
    ['保存した行', clean(latexToText, latex), want],
    ['新しい行', clean(latexToSetText, latex), want],
    ['行の名前', want.startsWith('誤り') ? null : viewDefinitionName(latexToText(latex)), name],
  ]) {
    if (got === right) continue
    failures++
    console.log(`NG  ${latex}（${what}）\n    結果: ${got}\n    期待: ${right}`)
  }
}
const raw = String.raw

// 写像: 番号つきの文字・4 つ以上の成分・1 文字（論理の記号があるときだけ、0・1 の状態の動き）
check(raw`\left(x_1,x_2\right)\mapsto\left(x_1\oplus x_2,x_1\right)`, '{mapping}((x_1,x_2),(x_1⊕x_2,x_1))')
check(raw`(x_{1},x_{2},x_{3})\mapsto(x_{2},x_{3},x_{1})`, '{mapping}((x_1,x_2,x_3),(x_2,x_3,x_1))')
check(raw`(a,b,c,d)\mapsto(b,c,d,a\oplus b)`, '{transitions}((a,b,c,d)↦(b,c,d,a⊕b))')
check(raw`\left(p,q,r,s,t\right)\mapsto\left(q,r,s,t,\lnot p\right)`, '{transitions}((p,q,r,s,t)↦(q,r,s,t,¬p))')
check(raw`x\mapsto\lnot x`, '{transitions}(x↦¬x)')
check(raw`p\mapsto p\lor1`, '{transitions}(p↦p∨1)')
// 今までの写像の行は、そのまま
check(raw`(x,y)\mapsto(x^2-y^2,2xy)`, '{mapping}((x,y),(x^(2)-y^(2),2xy))')
check(raw`z\mapsto z^2`, '@conformal(z^(2))')
check(raw`(x,y)\mapsto\begin{pmatrix}1&2\\3&4\end{pmatrix}(x,y)`, '@linear(⟦1,2;3,4⟧)')
check(raw`x\mapsto x^2`, '誤り: 名前の無い関数 x ↦ … は、ほかの定義の引数に書いてください（例: T(x ↦ x², 3)）。行にするなら z ↦ f(z) の形です')
check(raw`(a,b,c,d)\mapsto(b,c,d,a)`, '誤り: 4 つ以上の成分の写像は、G(a, b, c, d) = (…) のように名前を付けた行にしてください（0・1 の動きの図は transitions(G)）')
// 自分で決める記号
check(raw`x\boxplus y=\min(1,x+y)`, 'x⊞y=min(1,x+y)', '⊞')
check(raw`x\boxtimes y=\max(0,x+y-1)`, 'x⊠y=max(0,x+y-1)', '⊠')
check(raw`0.6\boxplus0.7`, '0.6⊞0.7')
check(raw`L=([0,1],\boxtimes,\boxplus,x\mapsto1-x,0,1)`, 'L=([0,1],⊠,⊞,x↦1-x,0,1)', 'L')
check(raw`W=(\{0,1,2\},v)`, 'W=(⦃0,1,2⦄,v)', 'W')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexBoolFinish.test.ts: ok')
