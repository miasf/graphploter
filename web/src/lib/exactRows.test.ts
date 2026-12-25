// 右下に正確な値を出す定義の行の見分け（exactRows.ts）と、その高さの覚え。実行: npm test
import { computedDefinition } from './exactRows.ts'
import { nextValueReserve } from './exactReserve.ts'
import { latexToText } from './latex.ts'

let failures = 0
const raw = String.raw
function check(latex: string, want: boolean) {
  const text = latexToText(latex)
  if (computedDefinition(text) !== want) {
    failures++
    console.log(`NG  ${latex}（${text}）: ${!want}（正しくは ${want}）`)
  }
}

for (const latex of [
  raw`H=\operatorname{orthocenter}(P,Q,R)`,
  raw`G=\frac{P+Q+R}3`,
  raw`M_1=\operatorname{mid}(A,B)`,
  raw`B=A^{-1}`,
  raw`B=(A^{\mathsf T}A)^{-1}A^{\mathsf T}`,
  raw`B=\operatorname{pinv}(A)`,
  raw`S=\iint_D1\,dA`,
  raw`n=\frac{v}{\lvert v\rvert}`,
  raw`P=\operatorname{meet}(x^2+y^2=4,y=x)`,
  raw`Q=\operatorname{meet}\left(\left(x-1\right)^2+y^2=4,x+2y=1\right)`,
])
  check(latex, true)
for (const latex of [
  raw`P=(0,0)`,
  raw`P=(a,1)`,
  raw`P=(1,f(1))`,
  raw`A=\begin{pmatrix}1&2\\3&4\end{pmatrix}`,
  raw`Q=P`,
  raw`f(x)=x^2`,
  raw`A=\{1,2,3\}`,
  raw`C=A\cup B`,
  raw`y=x^2+1<3`,
  raw`P=[(0,0),(1,2)]`,
])
  check(latex, false)

// 点をつかんで動かす間に厳密値が消えても、行の高さを覚えている
const exact = { kind: 'found', latex: raw`\left(1,1\right)` } as never
const row = { latex: 'H=…', usedParams: [], value: null }
const seen = nextValueReserve(null, { ...row, exact, follows: true })
if (seen?.exact !== exact || nextValueReserve(seen, { ...row, exact: undefined, follows: true })?.exact !== exact) {
  failures++
  console.log('NG  つかんで動かす間の高さ')
}
if (nextValueReserve(null, { ...row, exact }) !== null) {
  failures++
  console.log('NG  動かない行には写しを置かない')
}

if (failures > 0) {
  throw new Error(`exactRows: ${failures} 個の失敗`)
}
console.log('exactRows: 全部通過')
