// 非表示でも計算する「値だけの行」の見分け（valueRow.ts）
import { latexToSetText } from './latex.ts'
import { isValueText, shownKind } from './valueRow.ts'

let failures = 0
const R = String.raw
const check = (latex: string, want: boolean, sliders: string[] = []) => {
  const text = latexToSetText(latex)
  if (isValueText(text, new Set(sliders)) === want) return
  failures++
  console.log(`NG  ${latex}（${text}）は ${want ? '値' : '値でない'} はず`)
}
// 種類の文
for (const [kind, source, valued, want] of [
  ['z = 定数（2D では塗らない）', 'abs(Q)', true, '数の値'],
  ['z = f(x, y)', 'abs(Q)', true, '数の値（高さがこの値の平面）'],
  ['z = f(x, y)（回したもの）', '2+3', true, '数の値（高さがこの値の平面）（回したもの）'],
  ['z = f(x, y)', 'z=2', true, 'z = f(x, y)'],
  ['z = 定数（2D では塗らない）', 'z=2', true, 'z = 定数（2D では塗らない）'],
  ['z = f(x, y)', 'abs(Q)x', false, 'z = f(x, y)'],
  ['z = f(x, y)', 'f', false, 'z = f(x, y)'],
  ['tr = 5（高さがこの値の平面）', '@tr Q', true, 'tr = 5（高さがこの値の平面）'],
] as const) {
  if (shownKind(kind, source, valued) === want) continue
  failures++
  console.log(`NG  ${kind}（${source}）は ${want} のはず（出た: ${shownKind(kind, source, valued)}）`)
}
// 値だけの行
for (const l of [
  R`\int_{[0,\infty)}e^{-x}\,d\lambda`,
  R`\int_{[0,\infty)}\frac{1}{1+x}\,d\lambda`,
  R`\int_0^1x^2dx`,
  R`4\int_0^1x^2dx+1`,
  R`\int_0^1\int_0^xxy\,dy\,dx`,
  R`\sum_{n=1}^{10}n^2`,
  R`\lim_{x\to0}\frac{\sin x}{x}`,
  R`\frac{\pi^2}{6}`,
  R`\lambda\left(\left\{x\in\left[0,1\right]\mid f\left(x\right)>0\right\}\right)`,
  R`\forall x\in\mathbb R\left(x^2+1>0\right)`,
  // 数から始まる等式・大小・所属の真偽（左が名前だと、定義かもしれない）
  R`3\star3^{\star\left(-1\right)}=0`,
  R`2+3=5`,
  R`\frac14\in C`,
  R`\int_0^1x\,dx<1`,
  R`\sum_{n=1}^{3}n=6`,
  // 条件で選んだ集合の個数
  R`\#\left\{f\mid f\colon X\to Y,\ \forall y\in Y,\ \exists x\in X,\ f\left(x\right)=y\right\}`,
  R`\left|\left\{x\in X\mid\exists y\in Y,\ x=y^2\right\}\right|`,
  // 添字の共有の長さ（core/src/views/shared_index.rs）
  R`w\left(Y\right)`,
  R`w\left(D_{\left\{P,Q\right\}}\left(2\right)\otimes D_{\left\{Q,R\right\}}\left(2\right)\right)`,
  R`w\left(Y\right)=\frac32`,
  R`\Delta\left(\left\{P,Q,R\right\}\right)-\Delta\left(\left\{P,Q\right\}\right)`,
  R`\left|\frac{45}{28}\right|_{2}=4`,
]) check(l, true)
check(R`\sqrt{t^2+1}`, true, ['t'])
// 図を描く行は、非表示の間は計算しない
for (const l of [
  R`y=x^2`,
  R`x^2+y^2+z^2=1`,
  R`x^2+y^2`,
  R`\int_0^xe^{-t}dt`,
  R`\left(\cos t,\sin t\right)`,
  R`\left(1,2\right)`,
  R`\left\{x\mid x^2<2\right\}`,
  R`x>0`,
  R`f\left(x\right)=x^2`,
  R`\exists a\in\left[0,1\right],y=ax`,
  R`\sqrt{t^2+1}`,
  R`2x=3`,
  R`w\left(x\right)`,
  R`w\left(x\right)=x+1`,
  R`\Delta\left(\left\{P,Q,\left(x,y\right)\right\}\right)`,
  R`\left|\frac{45}{28}\right|_{2}`,
  R`1<x`,
  R`\left(1,x\right)\in A`,
  R`a=3`,
  R`I=\frac16`,
  R`f\left(1\right)=2`,
  R`\left(a\star b\right)\star c=a\star\left(b\star c\right)`,
  R`x\star y=x+y+xy`,
  R`\left\{f\mid f\colon X\to Y,\ \forall y\in Y,\ \exists x\in X,\ f\left(x\right)=y\right\}`,
]) check(l, false)
if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('valueRow.test.ts: ok')
