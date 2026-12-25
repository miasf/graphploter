// ベクトル解析の書き方（文書 36 の RG2）: LaTeX → 計算エンジンの文。計算は core/tests/vector_calculus.rs
import { viewDefinitionName } from './views/viewNames.ts'
import { inlineRegions, integralDisplay, integralKinds, integralTargets, latexToSetText, latexToText, setRegions } from './latex.ts'

const R = String.raw
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}
const plain = (s: string) => s.replace(/\s+/g, '')
const CIRCLE = 'x^(2)+y^(2)=1'
const BALL = 'x^(2)+y^(2)+z^(2)'

// 1. 積分の範囲に、等式・不等式をじかに
for (const [latex, want] of [
  [R`\oint_{x^2+y^2=1}-y\,dx+x\,dy`, `@intset((x,y),${CIRCLE};{vec},{d_r})((-y,x))`],
  [R`\oint_{x^2+y^2=1}x\,dy-y\,dx+1`, `@intset((x,y),${CIRCLE};{vec},{d_r})((-(y),x))+1`],
  [R`\oint_{x^2+y^2=1,z=x}y\,dx+x\,dz`, `@intset((x,y,z),${CIRCLE},z=x;{vec},{d_r})((y,0,x))`],
  [R`\oint_{x^2+y^2=1}x\,dy`, `@intset((x,y),${CIRCLE};{d_y})(x)`],
  [R`\int_{x^2+y^2=1}y\,ds`, `@intset((x,y),${CIRCLE};{d_s})(y)`],
  [R`\oint_{x^2+y^2=1}(-y,x)\cdot d\mathbf{r}`, `@intset((x,y),${CIRCLE};{vec},{d_r})((-y,x))`],
  [R`\iint_{x^2+y^2+z^2=1}z^2\,dS`, `@intset((x,y,z),${BALL}=1;{d_S})(z^(2))`],
  [R`\iint_{x^2+y^2=1,\ 0\le z\le2}1\,dS`, `@intset((x,y,z),${CIRCLE},0<=z<=2;{d_S})(1)`],
  [R`\iint_{x^2+y^2+z^2=1}(x,y,z)\cdot d\mathbf{S}`, `@intset((x,y,z),${BALL}=1;{vec},{d_S})((x,y,z))`],
  [R`\int_{y=x^2,\ 0\le x\le1}x\,ds`, '@intset((x,y),y=x^(2),0<=x<=1;{d_s})(x)'],
  // 不等式の範囲・|z| = 1・1 変数の範囲は、今までどおり
  [R`\iint_{x^2+y^2\le1}x^2\,dA`, '@intset((x,y),x^(2)+y^(2)<=1;{d_A})(x^(2))'],
  [R`\iiint_{x^2+y^2+z^2\le1}1\,dV`, `@intset((x,y,z),${BALL}<=1;{d_V})(1)`],
  [R`\oint_{\left|z\right|=1}\frac{1}{z}\,dz`, '@intset((z),abs(z)=1;{d_z})(((1)/(z)))'],
  // z でない文字の複素積分（文書 36 の RG9）。文字は計算エンジンがそろえる。ζ は w に（w があれば u）
  [R`\oint_{\left|w\right|=1}\frac{dw}{w}`, '@intset((w),abs(w)=1;{d_w})(((1)/(w)))'],
  [R`\oint_{\left|\zeta\right|=2}\frac{e^{\zeta}}{\zeta-1}d\zeta`, '@intset((w),abs(w)=2;{d_w})(((e^(w))/(w-1)))'],
  [R`\oint_{\left|\zeta-w\right|=1}\zeta\,d\zeta`, '@intset((u),abs(u-w)=1;{d_u})(u)'],
  [R`\int_{0\to1\to1+i}w\,dw`, '@intset([0,1,1+i];{d_w})(w)'],
  [R`\int_{0\le x\le1}x\,dx`, '@intset((x),0<=x<=1;{d_x})(x)'],
  [R`\iint_{0\le u\le1,0\le v\le u}uv\,du\,dv`, '@intset((u,v),0<=u<=1,0<=v<=u;{d_u},{d_v})(uv)'],
]) {
  check(latex, plain(latexToText(latex)), want)
  check(`${latex}（新しい行）`, plain(latexToSetText(latex)), want)
}
check('等式の範囲の図', inlineRegions(R`\oint_{x^2+y^2=1}y\,ds`).length, 1)
check('等式の範囲の分類', integralKinds(R`\oint_{x^2+y^2=1}y\,ds`).length, 1)

// 2. 分数・係数・括弧でまとめた線積分
const over = (c: string) => `((${c})/(x^(2)+y^(2)))`
setRegions({ C: R`\left\{\left(x,y\right)\mid x^2+y^2=1\right\}` })
const on = (d: string, body: string) => `@intset((x,y),${CIRCLE};{d_${d}})(${body})`
for (const [latex, want] of [
  [R`\oint_C\frac{-y\,dx+x\,dy}{x^2+y^2}`, `(${on('x', `-${over('y')}`)}+${on('y', over('x'))})`],
  [R`\oint_C\frac{x\,dy-y\,dx}{x^2+y^2}`, `(${on('y', over('x'))}-${on('x', over('y'))})`],
  [R`\oint_C\left(-y\,dx+x\,dy\right)`, `(${on('x', '-y')}+${on('y', 'x')})`],
  [R`\oint_C2\left(x\,dy-y\,dx\right)`, `(${on('y', '(2)(x)')}-${on('x', '(2)(y)')})`],
  [R`\frac{1}{2}\oint_C(x\,dy-y\,dx)`, `((1)/(2))(${on('y', 'x')}-${on('x', 'y')})`],
  [R`\oint_C(x+1)\,dy`, on('y', '(x+1)')],
]) check(latex, plain(latexToText(latex)), want)
check('後ろに続く数', plain(latexToText(R`\oint_C\frac{-y\,dx+x\,dy}{x^2+y^2}+1`)).endsWith(')+1'), true)
check('複素積分', plain(latexToText(R`\oint_{\left|z\right|=1}\frac{dz}{z}`)), '@intset((z),abs(z)=1;{d_z})(((1)/(z)))')
check('ふつうの分数の微分は変えない', plain(latexToText(R`\int_{0}^{1}\frac{dy}{dx}\,dx`)).includes('@diff(x)'), true)
check('対象の積分は 1 つ', integralTargets(R`\oint_C\frac{-y\,dx+x\,dy}{x^2+y^2}+1`).length, 1)
setRegions({})

// 3. 微分形式の積分: 中身の全部を渡す
const IN = (p: string, s: string, body: string) => `@intset((${p}),(${p})∈${s};{form})(${body})`
for (const [latex, want] of [
  [R`\oint_{\partial D}\omega`, IN('x,y', '∂(D)', '{omega}')],
  [R`\int_Dd\omega`, IN('x,y', 'D', 'd{omega}')],
  [R`\int_C2\omega+1`, `${IN('x,y', 'C', '2{omega}')}+1`],
  [R`\iint_Sx\,dy\wedge dz+y\,dz\wedge dx+1`, `${IN('x,y', 'S', 'xdy∧dz+ydz∧dx')}+1`],
  [R`\int_Dd\left(x\,dy\right)`, IN('x,y', 'D', 'd(xdy)')],
]) check(latex, plain(latexToText(latex)), want)
// 今までの読み
check('dσ は面積', plain(latexToText(R`\iint_Dx\,d\sigma`)).includes('{d_sigma}'), true)
check('α x dx', plain(latexToText(R`\int_{0}^{1}\alpha x\,dx`)), '@int(x,0,1)({alpha}x)')
// 形式の定義の行は、隠していても定義と分かる（計算エンジンの名前と同じ）
for (const [latex, name] of [
  [R`\omega=x\,dy-y\,dx`, 'omega'],
  [R`\sigma=x\,dy\wedge dz`, 'sigma'],
  [R`\eta=\frac{x\,dy-y\,dx}{x^2+y^2}`, 'eta'],
  [R`\alpha_1=2\,dx`, 'alpha1'],
  [R`F=d\omega`, 'F'],
  [R`d\omega=0`, null],
  [R`y=\sin x`, null],
  [R`a=2b`, null],
]) check(`${latex} の名前`, viewDefinitionName(latexToText(latex as string)), name)
// d の無い積分は、形式の名前かどうかを計算エンジンが決める（文書 39。形式でなければ「積分の変数を dx のように…」）
check('d の無い積分', plain(latexToText(R`\int_Cf`)), IN('x,y', 'C', 'f'))
const shown = integralDisplay(R`\oint_{\partial D}\omega`, 1)
check('形式の図の案内', shown !== null && 'error' in shown && shown.error.includes('P dx + Q dy'), true)
console.log('ok latexVectorCalculus')
