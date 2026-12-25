// ほかの行の読み方を決める行（はり合わせ・商・商の上の写像）の見分け（文書 42 の ST7）と、違う類 [a]≠[b] の変換
import { latexToSetText, latexToText } from './latex.ts'
import { isCompanionRow, isRangeRow, readsCompanions, readsRanges } from './views/quotientRows.ts'

const R = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
}

for (const convert of [latexToText, latexToSetText]) {
  for (const latex of [
    R`\left(0,t\right)\sim\left(1,1-t\right)`,
    R`x\sim-x`,
    R`(0,t)\sim(1,t),(t,0)\sim(t,1)`,
    R`X/{\sim}`,
    R`[0,1]\times[0,1]/\sim`,
    R`X/R`,
    R`\bar{f}\left(\left[x\right]\right)=f\left(x\right)`,
    R`g([x]_{\sim})=[x^2]_{\sim}`,
  ])
    check(latex, isCompanionRow(convert(latex)), true)
  for (const latex of [
    R`x\sim y\iff x-y\in\mathbb{Z}`,
    R`X\sim N(0,1)`,
    R`X\sim f`,
    R`M=X/{\sim}`,
    R`y=\left[x\right]`,
    R`f\left(x\right)=x^2`,
    R`x^2+y^2=1`,
    R`X/{\sim}=P`,
    R`\left[1\right]=\left[2\right]`,
    R`\frac{x}{y}`,
    R`x/2`,
    R`\left[2\right]\in X/{\sim}`,
  ])
    check(latex, isCompanionRow(convert(latex)), false)
}
check('変換できない行', isCompanionRow(null), false)

// 経路の範囲だけの行（別の行の C(t)=(1+i)t の範囲。積分の行にだけ渡す）
for (const latex of [R`0\le t\le1`, R`0\leq t<2\pi`, R`-\frac{\pi}{2}\le\theta\le\frac{\pi}{2}`, R`a\le s\le b`]) check(latex, isRangeRow(latexToText(latex)), true)
for (const latex of [R`0\le x\le1`, R`0\le t`, R`x^2+y^2\le1`, R`0\le t\le1\le s`, R`y=t`, R`C(t)=e^{it},\ 0\le t\le1`, R`t\in[0,1]`]) check(latex, isRangeRow(latexToText(latex)), false)
for (const [latex, want] of [[R`\int_C\bar z\,dz`, true], [R`\oint_{\gamma}\frac1z\,dz`, true], [R`C(2)`, false], [R`\operatorname{index}`, false]] as const) check(latex, readsRanges(latex), want)

for (const [latex, want] of [
  [R`X/{\sim}`, true],
  [R`\left[a\right]=\left[b\right]`, true],
  [R`(0,a)\sim(1,a)`, true],
  [R`\left|X/{\sim}\right|`, true],
  [R`y=x^2`, false],
  [R`x\simeq y`, false],
] as const)
  check(latex, readsCompanions(latex), want)

const class1 = R`\left[\frac12\right]_{\mathbb{R}/\mathbb{Z}}`
const class2 = R`\left[\frac13\right]_{\mathbb{R}/\mathbb{Z}}`
check('違う類', latexToText(`${class1}\\ne${class2}`).replace(/\s+/g, ''), '[((1)/(2))]_(ℝ/ℤ)≠[((1)/(3))]_(ℝ/ℤ)')
check('違う類 \\neq', latexToText(`${class1}\\neq ${class2}`).replace(/\s+/g, ''), '[((1)/(2))]_(ℝ/ℤ)≠[((1)/(3))]_(ℝ/ℤ)')
check('同じ類', latexToText(`${class1}=${class2}`).replace(/\s+/g, ''), '[((1)/(2))]_(ℝ/ℤ)=[((1)/(3))]_(ℝ/ℤ)')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('quotientRows: すべて成功')
