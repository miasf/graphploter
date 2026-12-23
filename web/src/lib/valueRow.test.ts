// 非表示でも計算する「値だけの行」の見分け（valueRow.ts）
import { latexToSetText } from './latex.ts'
import { isValueText } from './valueRow.ts'

let failures = 0
const R = String.raw
const check = (latex: string, want: boolean, sliders: string[] = []) => {
  const text = latexToSetText(latex)
  if (isValueText(text, new Set(sliders)) === want) return
  failures++
  console.log(`NG  ${latex}（${text}）は ${want ? '値' : '値でない'} はず`)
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
]) check(l, false)
if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('valueRow.test.ts: ok')
