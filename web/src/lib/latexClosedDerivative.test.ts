// 関数の名前まで書いた微分の後ろの積（検算 q12。前は \frac{df}{dx}g(x) の g まで微分した）・引き戻しの点・端の点で書いた線積分の変換
import { latexToText } from './latex.ts'

let failures = 0
const check = (latex: string, want: string | RegExp) => {
  let got: string
  try {
    got = latexToText(latex).replace(/\s+/g, ' ').trim()
  } catch (e) {
    got = `誤り: ${(e as Error).message}`
  }
  if (typeof want === 'string' ? got === want : want.test(got)) return
  failures++
  console.log(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
}
const R = String.raw
check(R`\frac{df}{dx}g(x)`, '(@diff(x) f) g(x)')
check(R`\frac{df}{dx}\cdot2`, '(@diff(x) f) *2')
check(R`\frac{\partial r}{\partial u}\times\frac{\partial r}{\partial v}`, '(@diff(u) r) × @diff(v) r')
check(R`\partial_ur\times\partial_vr`, '(@diff(u) r) × @diff(v) r')
check(R`\partial_xf\,\partial_yg`, '(@diff(x) f) @diff(y) g')
check(R`\partial_xfg`, '@diff(x) fg')
check(R`\frac{df}{dx}`, '@diff(x) f')
check(R`\frac{d}{dx}f(x)g(x)`, '@diff(x) f(x)g(x)')
check(R`\frac{\partial f}{\partial x}\,dx`, '@diff(x) f dx')
check(R`(F^*\omega)_{(1,2)}((1,0),(0,1))`, '(F^(∗) {omega})_((1,2))((1,0),(0,1))')
check(R`(F^{*}\omega)_{(1,2)}((1,0),(0,1))`, '(F^(∗) {omega})_((1,2))((1,0),(0,1))')
check(R`(n)_{3}`, '@falling(n,3)')
check(R`\int_{(0,1)\to(2,5)}\omega`, '@intset(((0)+t*((2)-(0)),(1)+t*((5)-(1))),0<=t<=1; {form})({omega})')
check(R`\int_{(0,0)\to(1,0)\to(1,1)}\omega`, '( @intset(((0)+t*((1)-(0)),(0)+t*((0)-(0))),0<=t<=1; {form})({omega}) + @intset(((1)+t*((1)-(1)),(0)+t*((1)-(0))),0<=t<=1; {form})({omega}) )')
check(R`\int_{(0,1)\to(2,5)}2x\,dx+dy`, '(@intset(((0)+t*((2)-(0)),(1)+t*((5)-(1))),0<=t<=1; {d_x})(2x) + (@intset(((0)+t*((2)-(0)),(1)+t*((5)-(1))),0<=t<=1; {d_y})(1)))')
check(R`\oint_{x^2+y^2=4}-y\,dx+dy`, '@intset((x,y),x^(2)+y^(2)=4; {vec},{d_r})((-y,1))')
check(R`\int_\gamma\omega`, '@intset((x,y),(x,y)∈ {gamma}; {form})({omega})')
if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('latexClosedDerivative.test.ts: ok')
