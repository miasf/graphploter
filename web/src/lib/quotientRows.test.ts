// ほかの行の読み方を決める行（はり合わせ・商・商の上の写像）の見分け（文書 42 の ST7）と、違う類 [a]≠[b] の変換
import { latexToSetText, latexToText } from './latex.ts'
import { argumentOfRange, isCompanionRow, isRangeRow, readsCompanions, readsRanges, pathOfRange } from './views/quotientRows.ts'
import { viewDefinitionName } from './views/viewNames.ts'

const R = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
}

// 射影平面 ℝP² は、球面の向かい合う点を同じ点にした商
for (const latex of [R`\mathbb{RP}^2`, R`\mathbb{R}P^{2}`, R`\mathbb RP^2`]) check(latex, latexToSetText(latex), 'S^(2)/(x∼-x)')
check('X=ℝP²', latexToSetText(R`X=\mathbb{RP}^2`), 'X=S^(2)/(x∼-x)')
check('ℝ^2 はそのまま', latexToSetText(R`X=\mathbb{R}^2`), 'X=ℝ^(2)')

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

// 乱数の分布を決める行は、全部をほかの行へ渡す（名前 f で 1 つに絞らない）
for (const latex of [
  R`f_{X,Y}(x,y)=x+y\ (0\le x,y\le1)`,
  R`f_X(x)=2x,\ 0\le x\le1`,
  R`f_X(x)=\frac{1}{\sqrt{2\pi}}e^{-x^2/2}`,
  R`p_X(k)=\frac{k}{10},\ k=1,2,3,4`,
  R`P(X=k)=\frac{k}{10},\ k=1,2,3,4`,
  R`f_{X_1,X_2}(x_1,x_2)=x_1+x_2\ (0\le x_1,x_2\le1)`,
  R`f_X(x)=1,\ 0\le x\le1`,
]) {
  check(latex, isCompanionRow(latexToText(latex)), true)
  check(latex, viewDefinitionName(latexToText(latex)), null)
}
for (const latex of [R`f_{X,Y}(x,y)=1`, R`f_n(x)=x^n`, R`p_A(x)=x^2-3x+2`, R`f(x)=2x`, R`P(X=1)=\frac12`]) check(latex, isCompanionRow(latexToText(latex)), false)
for (const latex of [R`E[X]`, R`P(X+Y\le1)`, R`Y=X^2`, R`f_X(x)`]) check(latex, readsCompanions(latex), true)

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
  [R`\int_{\partial M}\iota^*\omega`, true],
  [R`x^2+1`, false],
] as const)
  check(latex, readsCompanions(latex), want)

const class1 = R`\left[\frac12\right]_{\mathbb{R}/\mathbb{Z}}`
const class2 = R`\left[\frac13\right]_{\mathbb{R}/\mathbb{Z}}`
check('違う類', latexToText(`${class1}\\ne${class2}`).replace(/\s+/g, ''), '[((1)/(2))]_(ℝ/ℤ)≠[((1)/(3))]_(ℝ/ℤ)')
check('違う類 \\neq', latexToText(`${class1}\\neq ${class2}`).replace(/\s+/g, ''), '[((1)/(2))]_(ℝ/ℤ)≠[((1)/(3))]_(ℝ/ℤ)')
check('同じ類', latexToText(`${class1}=${class2}`).replace(/\s+/g, ''), '[((1)/(2))]_(ℝ/ℤ)=[((1)/(3))]_(ℝ/ℤ)')

// 範囲の行を使っている経路: C(t)=… と、C の上の積分が両方あるときだけ
for (const [rows, want] of [
  [['C(t)=(1+i)t', '@intset(C; {d_z})(conj(z))'], 'C'],
  [['{gamma} (t)=e^(it)', '@intset({gamma}; {d_z})(1)'], '{gamma}'],
  [['C(t)=(t,t^2)', '@intset((x,y),(x,y)∈C; {d_s})(x)'], 'C'],
  [['C(t)=(1+i)t'], null],
  [['C(s)=(1+i)s', '@intset(C; {d_z})(1)'], null],
  [['C(t)=t', '@intset(D; {d_z})(1)', null], null],
] as const)
  check(`範囲の経路 ${rows.join(' ; ')}`, pathOfRange('0<=t<=1', [...rows]), want)
check('引数の範囲', argumentOfRange('0<=t<=1', ['C(t)=(1+i)t']), 'C')
check('ほかの文字の範囲', argumentOfRange('0<=t<=1', ['C(s)=(1+i)s', 'y=x']), null)
check('範囲でない行', pathOfRange('x=1', ['C(t)=t', '@intset(C; {d_z})(1)']), null)

// 行列・テンソルの形だけの宣言は、縮約の順を数える行・行列の積の行へ渡す
for (const latex of [R`A\in\mathbb{R}^{50\times3}`, R`G\in\mathbb{R}^{2\times d},H\in\mathbb{R}^{d\times2\times d}`, R`A,B\in\mathbb{R}^{2\times2}`, R`A\in M_{2,3}\left(\mathbb{R}\right)`]) check(latex, isCompanionRow(latexToText(latex)), true)
for (const latex of [R`\left(x,y\right)\in\mathbb{R}^2`, R`f:\mathbb{R}\to\mathbb{R}`, R`\left\{A\in\mathbb{R}^{2\times2}\mid\det A=1\right\}`, R`A=\begin{pmatrix}1&2\\3&4\end{pmatrix}`]) check(latex, isCompanionRow(latexToText(latex)), false)
for (const [latex, want] of [[R`\operatorname{network}\left(ABC\right)`, true], [R`\sum_{j}A_{ij}B_{jk}`, true], [R`ABC`, true], [R`\left(AB\right)C`, true], [R`y=x^2`, false], [R`x^2+1`, false]] as const) check(latex, readsCompanions(latex), want)

// 包含写像の宣言は、引き戻し ι^*ω の行へ渡す
check('包含写像', isCompanionRow(latexToText(R`\iota:\partial M\hookrightarrow M`)), true)

// 決めていない行列の宣言と、その仮定（ほかの等式を、どの行列でもの文と読む。core/src/matrix_letters.rs）
for (const [latex, want] of [
  [R`A,B\in M_2(\mathbb{R})`, true],
  [R`A,B\in SO(2)`, true],
  [R`A\in GL_n(\mathbb{R})`, true],
  [R`A,B\in O(n)`, true],
  [R`A,B\in SL(2,\mathbb R)`, true],
  [R`A\in\mathrm{SO}(3)`, true],
  [R`A,B\in\operatorname{GL}_2(\mathbb C)`, true],
  [R`A\in O_3(\mathbb R),B\in M_3(\mathbb R)`, true],
  [R`P\in\mathbb{R}^{2\times3}`, true],
  [R`P\in M_{2,3}(\mathbb{R}),Q\in M_2(\mathbb{C})`, true],
  [R`A^{\mathsf{T}}=A`, true],
  [R`Q^{\mathsf{T}}Q=I`, true],
  [R`A^2=O`, true],
  [R`A^{\mathsf{T}}=B`, false],
  [R`x\in\mathbb{R}`, false],
  [R`x^2=x`, false],
] as const)
  check(`行列の宣言 ${latex}`, isCompanionRow(latexToText(latex)), want)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('quotientRows: すべて成功')
