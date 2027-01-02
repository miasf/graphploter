// pathRange.ts のテスト（経路を決める行の書き方）。実行: npm test
import { pathRange } from './pathRange.ts'
import { latexToSetText } from './latex.ts'

const R = String.raw
let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (got === want) return
  failures++
  console.log(`NG  ${name}\n    結果: ${got}\n    期待: ${want}`)
}
for (const [from, to] of [
  [R`C:\vec r(t)=(t,t^2)\ (0\leqq t\leqq1)`, R`C(t)=(t,t^2),\ 0\leqq t\leqq1`],
  [R`C:\vec r(t)=(t,t^2),\ 0\le t\le1`, R`C(t)=(t,t^2),\ 0\le t\le1`],
  [R`C\colon\mathbf{r}(s)=(\cos s,\sin s,s)\quad(0\le s\le2\pi)`, R`C(s)=(\cos s,\sin s,s),\ 0\le s\le2\pi`],
  [R`\gamma:\ (x,y)=(t,t^2)\ (0\le t\le1)`, R`\gamma(t)=(t,t^2),\ 0\le t\le1`],
  [R`C_1:x=2t,\ y=t^2\ (-1\le t\le1)`, R`C_1(t)=(2t,t^2),\ -1\le t\le1`],
  // ほかの行は、そのまま
  [R`C:x^2+y^2=1`, R`C:x^2+y^2=1`],
  [R`C:|z|=2`, R`C:|z|=2`],
  [R`C:x=\cos t,\ y=\sin t,\ 0\le t\le\pi`, R`C:x=\cos t,\ y=\sin t,\ 0\le t\le\pi`],
  [R`f:\mathbb R\to\mathbb R`, R`f:\mathbb R\to\mathbb R`],
  [R`D:0\le x\le1,\ 0\le y\le x`, R`D:0\le x\le1,\ 0\le y\le x`],
  [R`C:y=x^2\ (0\le x\le1)`, R`C:y=x^2\ (0\le x\le1)`],
  [R`\vec r(t)=(t,t^2)\ (0\le t\le1)`, R`\vec r(t)=(t,t^2)\ (0\le t\le1)`],
]) check(from, pathRange(from), to)
check('変換', latexToSetText(R`C:\vec r(t)=(t,t^2)\ (0\leqq t\leqq1)`), latexToSetText(R`C(t)=(t,t^2),\ 0\leqq t\leqq1`))

if (failures > 0) throw new Error(`pathRange: ${failures} 個の失敗`)
console.log('pathRange: ok')
