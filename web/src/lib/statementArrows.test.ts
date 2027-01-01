// 文と文をつなぐ矢印と、変数の後ろの空白（statementArrows.ts）。極限・写像・合同式の矢印は、そのまま
//
//   node --experimental-strip-types src/lib/statementArrows.test.ts

import { latexToSetText } from './latex.ts'
import { statementArrows } from './statementArrows.ts'

const R = String.raw
let failures = 0
function check(label: string, got: string, want: string): void {
  if (got === want) return
  failures++
  console.log(`NG  ${label}\n    結果: ${got}\n    期待: ${want}`)
}
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()

// 「ならば」・「同値」
for (const [latex, want] of [
  [R`\forall x\forall y\,(x<y\to\exists z\,x<z<y)`, '@forall(x) @forall(y) x<y⇒ @exists(z) x<z<y'],
  [R`x>2\to x>1`, 'x>2⇒x>1'],
  [R`x^2=1\leftrightarrow x=1\lor x=-1`, 'x^(2)=1⇔x=1∨x=-1'],
  [R`\forall yP(x,y)\to P(x,x)`, '@forall(y) P(x,y)⇒P(x,x)'],
  [R`\forall x(P(x)\to Q(x))\to(\forall xP(x)\to\forall xQ(x))`, '@forall(x) (P(x)⇒Q(x))⇒( @forall(x) P(x)⇒ @forall(x) Q(x))'],
  [R`\neg\forall xP(x)\equiv\exists x\neg P(x)`, '¬ @forall(x) P(x)⇔ @exists(x) ¬P(x)'],
  [R`x\in A\to x\in A\cup B`, 'x∈A⇒x∈A∪B'],
  [R`\exists zx<z<y`, '@exists(z) x<z<y'],
]) check(latex, flat(latexToSetText(latex)), want)

// 極限・写像・合同式・微分方程式の矢印は、そのまま
for (const latex of [
  R`a_n\to 0`, R`x_n\to a\Rightarrow f(x_n)\to f(a)`, R`\lim_{x\to0}f(x)=1`, R`f(x)\to1\ (x\to0)`, R`f:X\to Y`, R`F(x)\to F(a)`, R`a_n=\frac1n\to0`,
  R`a\equiv b\pmod n`, R`f(x)\equiv0`, R`x\to\infty`, R`f_n(x)\to f(x)`, R`\forall x\in\mathbb R,\ x^2\ge0`, R`\forall a,b>0`, R`\exists ab>0`,
]) check(latex, statementArrows(latex), latex)

if (failures > 0) throw new Error(`statementArrows: ${failures} 個失敗`)
console.log('statementArrows: すべて成功')
