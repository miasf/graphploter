// 分数の形の微分の後ろに点を書いたとき（#389。前は f(3) を微分して 0 だった）と、ヤコビ行列の分数（文書 30 の DF14）の変換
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
check(R`\frac{df}{dx}\left(3\right)`, '@at(@diff(x) f(x),x,3)')
check(R`\frac{\mathrm{d}f}{\mathrm{d}t}(2)`, '@at(@diff(t) f(t),t,2)')
check(R`\frac{d^2f}{dx^2}\left(x+1\right)`, '@at(@diff(x,2) f(x),x,x+1)')
check(R`\frac{\partial g}{\partial u}\left(1,3\right)`, '@argat(@diff(u) g,1,3)')
check(R`\frac{\partial^2g}{\partial x\partial y}\left(5,1\right)`, '@argat(@diff(x) @diff(y) g,5,1)')
// 何番目の引数かは、計算エンジンが g の行の引数の名前で決める（分からなければ、黙って違う答えにせずに言う）
check(R`\frac{\partial u}{\partial t}\left(1,2\right)`, '@argat(@diff(t) u,1,2)')
// 点が無い・分子が座標の文字・分子に式が付いた形は今までどおり
check(R`\frac{df}{dx}`, '@diff(x) f')
check(R`\frac{dy}{dx}\left(x+1\right)`, '@diff(x) y (x+1)')
check(R`\frac{d}{dx}\left(x^2\right)`, '@diff(x) (x^(2))')
check(R`\frac{\partial\left(x,y\right)}{\partial\left(u,v\right)}`, '@det(@jacobianof((x,y),u,v))')
check(R`\frac{\partial F}{\partial\left(u,v\right)}`, '@jacobianof(F,u,v)')
// 階数が文字の微分（ロドリゲスの公式）。分子と分母の階数の字が違えば、ただの分数
check(R`\frac{d^n}{dx^n}\left(x^2-1\right)^n`, '@diff(x,n) (x^(2)-1)^(n)')
check(R`\frac{d^{n+1}f}{dx^{n+1}}`, '@diff(x,n+1) f')
check(R`\frac{\partial^{m+n}f}{\partial x^m\partial y^n}`, '@diff(x,m) @diff(y,n) f')
check(R`\frac{d^n}{dx^m}`, '((d^(n))/(dx^(m)))')
// 微分の後ろの角括弧は、微分する範囲（ガウス記号にすると、いつも 0）。ほかの所の [x+1] はガウス記号のまま
check(R`\frac{d}{dx}\left[x^4\right]`, '@diff(x) (x^(4))')
check(R`\frac{d^2}{dt^2}[t^3+t]=6t`, '@diff(t,2) (t^(3)+t) =6t')
check(R`\frac{d}{dt}\left[\frac{t}{t+1}\right]_{t=1}`, '@at(@diff(t) (((t)/(t+1))),t,1)')
check(R`2[x+1]`, '2 @gauss(x+1)')
// 演算子の累乗・\left の無い縦棒・並べた積分記号
check(R`\left(\frac{d}{dx}\right)^{n}f(x)`, '@diff(x,n) f(x)')
check(R`\left(\frac{\partial}{\partial t}\right)^2u`, '@diff(t,2) u')
check(R`1+f'(x)|_{x=2}=13`, "1+ @at(f'(x),x,2) =13")
check(R`\frac{d^2}{dx^2}f(x)\Big|_{x=2}`, '@at(@diff(x,2) f(x),x,2)')
check(R`\int\!\!\int_{[0,1]^2}xy\,dx\,dy`, /^@intset/)
// 括弧として使った角括弧と、ガウス記号
check(R`\int_0^1\left[x^2+1\right]dx`, '@int(x,0,1)((x^(2)+1))')
check(R`\int_0^2[x]dx`, '@int(x,0,2)( @gauss(x) )')
check(R`2\left[3+4\right]=14`, '2(3+4)=14')
check(R`\sum_{k=1}^3[k^2+1]`, '@sum(k,1,3) (k^(2)+1)')
check(R`\sum_{k=1}^3[\frac{k}{2}]`, '@sum(k,1,3) @gauss(((k)/(2)))')
check(R`L=\left[3+1\right]`, 'L=[3+1]')
if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('latexDerivativeAt.test.ts: ok')
