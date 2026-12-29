// 独立な乱数の書き方（drawNotation.ts）と、次元が文字の箱の上の積分（latex.ts の letterBox）
import { integralDisplay, integralKinds, latexToSetText, latexToText } from './latex.ts'

const R = String.raw
function same(name: string, actual: string, expected: string) {
  if (actual !== expected) throw new Error(`${name}: ${actual} → expected ${expected}`)
}
const text = (latex: string) => {
  try {
    return latexToText(latex)
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
const tight = (s: string) => s.replace(/\s+/g, '')

// 印は、書いても書かなくても同じ文になる（保存した行も、新しく打った行も）
const plain: [string, string][] = [
  [R`X,Z\overset{\mathrm{iid}}{\sim}U(0,1)`, R`X,Z\sim U(0,1)`],
  [R`X,Z\overset{iid}{\sim}U(0,1)`, R`X,Z\sim U(0,1)`],
  [R`X,Z\overset{\text{i.i.d.}}{\sim}U(0,1)`, R`X,Z\sim U(0,1)`],
  [R`X,Z\overset{\text{i.\,i.\,d.}}{\sim}N(0,4)`, R`X,Z\sim N(0,4)`],
  [R`X,Z\stackrel{iid}{\sim}U(0,1)`, R`X,Z\sim U(0,1)`],
  [R`X,Z\stackrel{\mathrm{i.i.d.}}\sim\operatorname{Exp}(2)`, R`X,Z\sim\operatorname{Exp}(2)`],
  [R`X\underset{\text{独立}}{\sim}U(0,1)`, R`X\sim U(0,1)`],
  [R`X_k\sim^{\mathrm{iid}}N(0,1)`, R`X_k\sim N(0,1)`],
  [R`X_k\sim_{\text{ind.}}N(k,1)`, R`X_k\sim N(k,1)`],
  [R`X_k\sim U(0,1)\ \text{i.i.d.}`, R`X_k\sim U(0,1)`],
  [R`X_1,\ldots,X_n\overset{\mathrm{iid}}{\sim}U(0,1)`, R`X_1,\ldots,X_n\sim U(0,1)`],
  [R`X\perp\!\!\!\perp Y`, R`X\perp Y`],
  [R`X\mathrel{\perp\mkern-10mu\perp}(Y,Z)`, R`X\perp(Y,Z)`],
  [R`X⫫Y`, R`X\perp Y`],
]
for (const [marked, bare] of plain) {
  same(marked, tight(text(marked)), tight(text(bare)))
  same(`${marked}（打った行）`, tight(latexToSetText(marked)), tight(latexToSetText(bare)))
}
same('並び', text(R`X_1,\ldots,X_n\overset{iid}{\sim}U(0,1)`), 'X_1,…,X_(n)∼U(0,1)')

// 並びの最大・最小は、番号の範囲で書いたものと同じ
for (const [run, ranged] of [
  [R`\max(X_1,\ldots,X_n)`, R`\max_{1\le i\le n}X_i`],
  [R`\min\left(T_1,T_2,\dots,T_m\right)`, R`\min_{1\le i\le m}T_i`],
  [R`P(\max\{X_1,\ldots,X_n\}\le a)`, R`P(\max_{1\le i\le n}X_i\le a)`],
]) same(run, tight(text(run)), tight(text(ranged)))
for (const other of [R`\max(X_1,X_2)`, R`\max(X_1,\ldots,Y_n)`, R`\max(X_1,X_3,\ldots,X_n)`]) {
  if (text(other).includes('ℤ')) throw new Error(`${other}: ${text(other)}`)
}

// ほかの字の載った記号は、今までどおり
for (const other of [R`X\overset{?}{\sim}U(0,1)`, R`a\overset{\mathrm{iid}}{=}b`, R`X\overset{\mathrm{id}}{\sim}Y`]) {
  if (!text(other).startsWith('誤り')) throw new Error(`${other}: ${text(other)}`)
}
same('収束', text(R`L_n\overset{\mathrm{a.s.}}{\longrightarrow}1`), '@converges(as,(L_(n)),(1))')
same('定義', text(R`f(x)\overset{\mathrm{def}}{=}x^2`), text(R`f(x)=x^2`))

// 箱の上の積分
const boxes: [string, string][] = [
  [R`\int_{[0,1]^n}f(x)\,dx`, '@boxint(x;0;1;n)(f(x))'],
  [R`\int_{[0,1]^{n}}f(x)\,\mathrm{d}x`, '@boxint(x;0;1;n)(f(x))'],
  [R`\int_{\left[0,1\right]^n}\prod_{i=1}^nx_i\,dx`, '@boxint(x;0;1;n)(@prod(i,1,n)x_(i))'],
  [R`\int_{(0,1)^{2m}}y_1\,dy`, '@boxint(y;0;1;2m)(y_1)'],
  [R`\int_{[-1,a]^n}\sum_{k=1}^nx_k^2\,dx`, '@boxint(x;-1;a;n)(@sum(k,1,n)x_(k)^(2))'],
  [R`\int_{\mathbb{R}^n}e^{-\sum_{i=1}^nx_i^2}\,dx`, '@boxint(x;-∞;∞;n)(e^(-@sum(i,1,n)x_(i)^(2)))'],
  [R`\int_{[0,1]^2}\prod_{i=1}^2(1+x_i)\,dx`, '@boxint(x;0;1;2)(@prod(i,1,2)(1+x_(i)))'],
  [R`\int_{[0,1]^3}x_1x_2\,dx`, '@boxint(x;0;1;3)(x_1x_2)'],
  [R`\int_{[0,1]^n}\prod_{i=1}^nx_i\,dx_1\cdots dx_n`, '@boxint(x;0;1;n)(@prod(i,1,n)x_(i))'],
  [R`2\int_{[0,1]^n}f(x)\,dx+1`, '2@boxint(x;0;1;n)(f(x))+1'],
]
for (const [latex, engine] of boxes) {
  same(latex, tight(text(latex)), engine)
  same(`${latex}（打った行）`, tight(latexToSetText(latex)), engine)
}
// 変数を全部書いた積分・1 次元・長さの違う区間の直積は、今までどおり
same('変数ごと', tight(text(R`\int_{[0,1]^2}xy\,dx\,dy`)), '@intset((x,y),0<=x<=1,0<=y<=1;{d_x},{d_y})(xy)')
for (const old of [R`\int_{[0,1]}x\,dx`, R`\int_{[0,1]^1}x\,dx`, R`\int_{\mathbb{R}}e^{-x^2}\,dx`, R`\int_{[0,1]\times[0,2]}x\,dx`, R`\int_{[0,1]^2}xy\,dA`]) {
  if (text(old).includes('@boxint')) throw new Error(`${old}: ${text(old)}`)
}
// 積分の種類の文
const kindOf = (latex: string) => integralKinds(latex)[0]?.kind ?? ''
for (const latex of [R`\int_{[0,1]^n}f(x)\,dx`, R`\int_{[0,1]^{100}}\sum_{i=1}^{100}x_i^2\,dx`, R`\int_{[0,1]^2}x_1x_2\,dx`]) same(latex, kindOf(latex), '箱の上の重積分')
for (const latex of [R`\int_{[0,1]^n}f(x)\,dx`, R`\int_{[0,1]^3}x_1x_2\,dx`]) {
  const view = integralDisplay(latex)
  if (!view || !('error' in view) || !integralKinds(latex)[0].undrawn) throw new Error(`${latex} の図`)
}
// 複素数の領域の上の面積・体積の積分は、区間の定積分や面積分と言わない
for (const latex of [R`\int_{\mathbb C}e^{-|z|^2}\,dA`, R`\int_{\mathbb{C}}e^{-\left|z\right|^2}\,dA=\pi`, R`\int_{\left\{z\in\mathbb C\mid\left|z\right|<1\right\}}dA`]) same(latex, kindOf(latex), '2 重積分（複素平面の領域の上の積分）')
for (const latex of [R`\int_{\mathbb C^2}e^{-|z|^2-|w|^2}\,dV`, R`\int_{\left\{\left(z,w\right)\in\mathbb C^2\mid\left|z\right|^2+\left|w\right|^2<1\right\}}dV`]) {
  same(latex, kindOf(latex), '4 重積分（ℂ^2 の領域の上の積分）')
  if (!integralKinds(latex)[0].undrawn) throw new Error(`${latex} の図`)
}
for (const latex of [R`\int_{|z|<1}dz\wedge d\bar z`, R`\int_{|z|<1}|z|^2dA(z)`, R`\int_{\{z\in\mathbb C\mid|z|<1\}}dz\wedge d\bar z`]) same(latex, kindOf(latex), '2 重積分（複素平面の領域の上の積分）')
same('円板 2 つ', kindOf(R`\int_{|z|<1,|w|<1}zw\,dA(z)dA(w)`), '4 重積分（ℂ^2 の領域の上の積分）')
// 図は、z = x + iy と置いた実の二重積分。dz∧dz̄ だけなら、掛ける −2i は文で言う
for (const [latex, height, times] of [
  [R`\int_{|z|<1}dz\wedge d\bar z`, 'z=1', true],
  [R`\int_{\mathbb C}e^{-|z|^2}\,dA`, R`z=e^{-\left |{\left (x+iy\right )}\right |^2}`, false],
  [R`\int_{\{w\in\mathbb C\mid|w|<2\}}\frac i2dw\wedge d\bar w`, R`z=(\frac i2)(-2i)`, false],
] as const) {
  const view = integralDisplay(latex)
  if (!view || 'error' in view) throw new Error(`${latex} の図: ${view && 'error' in view ? view.error : view}`)
  same(`${latex} の図`, `${view.surface} ${view.note.includes('−2i 倍') || view.note.includes('-2i 倍')}`, `${height} ${times}`)
}
same('円周の上は線積分', String(kindOf(R`\int_{|z|=1}\frac{dz}z`).includes('重積分')), 'false')
same('1 次元', kindOf(R`\int_{[0,1]}x\,dx`), '定積分')
same('変数ごと', kindOf(R`\int_{[0,1]^2}xy\,dx\,dy`), kindOf(R`\iint_{[0,1]^2}xy\,dx\,dy`))
