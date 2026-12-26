// 括弧の無い関数の引数（#377）: 計算エンジンは、続けて書いた文字の積を引数にまとめる（core/tests/bare_arguments.rs）。
// 書き手が間隔 \, で分けた因子は、`*` で引数の外に出す
import { integralDisplay, latexToText } from './latex.ts'

const cases: [string, string][] = [
  // 続けて書いた積はそのまま渡す（まとめるのは計算エンジン）
  [String.raw`y=\cos bx`, 'y= cos bx'],
  [String.raw`y=\cos^2 bx`, 'y= cos ^(2)bx'],
  [String.raw`y=\sin 2\pi fx`, 'y= sin 2 pi fx'],
  [String.raw`y=\cos\omega t`, 'y= cos {omega} t'],
  [String.raw`\sin xy`, 'sin xy'],
  // 分数・根号・数で始まる引数にも、続けて書いた積を入れる
  [String.raw`\sin\frac12x`, 'sin (((1)/(2))x)'],
  [String.raw`\sin\frac{n\pi}{L}x`, 'sin (((n pi)/(L))x)'],
  [String.raw`\cos^2\frac{\pi}{2}xy+1`, 'cos ^(2)(((pi)/(2))xy)+1'],
  [String.raw`\cos\sqrt2t`, 'cos ( sqrt(2)t)'],
  [String.raw`\sin2(x+1)`, 'sin (2(x+1))'],
  [String.raw`\sin 2\pi\left(x-t\right)^2y`, 'sin (2 pi (x-t)^(2)y)'],
  [String.raw`\sin\frac12(x+1)\cos y`, 'sin (((1)/(2))(x+1)) cos y'],
  [String.raw`\sin\frac12f(x)`, 'sin (((1)/(2))f(x))'],
  // 続きが別の因子の形
  [String.raw`\sin x(1+y)`, 'sin x(1+y)'],
  [String.raw`\sin\frac{x}{2}(1+y)`, 'sin ((x)/(2))(1+y)'],
  [String.raw`\ln2(e-1)`, 'ln 2(e-1)'],
  [String.raw`\cos\frac{\pi}{3}(x,y)`, 'cos ((pi)/(3))(x,y)'],
  [String.raw`\sin\frac{x}{2}\cos y`, 'sin ((x)/(2)) cos y'],
  [String.raw`\sin\frac{\pi x}{2}dx`, 'sin ((pi x)/(2))dx'],
  [String.raw`\sin\frac{\pi}{3}\,x`, 'sin ((pi)/(3)) x'],
  [String.raw`\sin\left(\frac12\right)x`, 'sin (((1)/(2)))x'],
  [String.raw`\sin\left(2\right)\left(x+1\right)`, 'sin (2)(x+1)'],
  // 間隔で分けた文字は別の因子
  [String.raw`\sin x\,y`, 'sin x*y'],
  [String.raw`\ln x\,a`, 'ln x*a'],
  [String.raw`\cos\theta\,x`, 'cos theta *x'],
  [String.raw`\sin xy\,dx`, 'sin xy dx'],
  // 間隔で分けた座標は別の因子（極小曲面のサンプル (…, \cos a\,v+\sin a\,u)）
  [String.raw`\cos a\,v+\sin a\,u`, 'cos a*v+ sin a*u'],
  [String.raw`\sin b\ x`, 'sin b*x'],
  [String.raw`\sin^{2}a\,x`, 'sin ^(2)a*x'],
  [String.raw`\cos\omega_0\,t`, 'cos {omega}_0*t'],
  [String.raw`\sin a_{n}\quad\theta`, 'sin a_(n)* theta'],
  [String.raw`\sin^{-1}a\,x`, 'arcsin a*x'],
  [String.raw`\log_{2}b\,x`, '@logbase(2) b*x'],
  [String.raw`\operatorname{sinc}a\,x`, 'sinc a*x'],
  // 数・π だけの係数は、間隔があっても今までどおり引数の中
  [String.raw`\sin 2\,t`, 'sin 2 t'],
  [String.raw`\sin 2\pi\,x`, 'sin 2 pi x'],
  // 引数が終わった後・微分の d・関数の前の間隔は、そのまま
  [String.raw`\cos x\,e^{x}`, 'cos x e^(x)'],
  [String.raw`\sin a\,\cos b`, 'sin a cos b'],
  [String.raw`\sin a\,dx`, 'sin a dx'],
  [String.raw`\sin a+b\,x`, 'sin a+b x'],
  [String.raw`\sin\left(a\right)\,x`, 'sin (a) x'],
  [String.raw`a\,x`, 'a x'],
]

let failures = 0
for (const [latex, want] of cases) {
  const got = latexToText(latex)
  if (got !== want) {
    failures++
    console.log(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}
// 線積分の幕は x・y に曲線の成分を入れる。引数の途中で切れて \sin n\left(\cos u\right) = sin(n)·cos u にならない
const curtain = (body: string, want: string) => {
  const view = integralDisplay(String.raw`\int_{\{(\cos t,\sin t)\mid 0\le t\le1\}}${body}\,ds`, 1)
  const latex = view && 'latex' in view ? view.latex.replace(/\s+/g, '') : JSON.stringify(view)
  if (!latex.includes(want)) {
    failures++
    console.log(`NG  線積分 ${body}\n    結果: ${latex}\n    期待（含む）: ${want}`)
  }
}
curtain(String.raw`\sin nx`, String.raw`\left(\sin\left(n\left(\cosu\right)\right)\right)`)
curtain(String.raw`\sin 2x`, String.raw`\left(\sin\left(2\left(\cosu\right)\right)\right)`)
curtain(String.raw`\cos^2 \omega x`, String.raw`\left(\cos^2\left(\omega\left(\cosu\right)\right)\right)`)
curtain(String.raw`\sin xy`, String.raw`\left(\sin\left(\left(\cosu\right)\left(\sinu\right)\right)\right)`)
curtain(String.raw`\sin x\cos y`, String.raw`\left(\sin\left(\cosu\right)\cos\left(\sinu\right)\right)`)
if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`${cases.length} 個のテストに合格`)
