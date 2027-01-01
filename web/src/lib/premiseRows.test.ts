// 公式の行の前提の行の受け渡し（views/premiseRows.ts）: A∩B=∅・X⟂Y・m=(a+b)/2 は定義ではないので、使う行にだけ渡す
import { latexToText } from './latex.ts'
import { isPremiseRow, premiseRowsFor } from './views/premiseRows.ts'

const R = String.raw
const given = (rows: string[], at: number, values: string[] = []) => premiseRowsFor(rows.map((r) => latexToText(r)), at, new Set(values)).join(',')

for (const [rows, want, values] of [
  [[R`A\cap B=\emptyset`, R`P(A\cup B)=P(A)+P(B)`], '0'],
  [[R`P(A\cup B)=P(A)+P(B)`, R`A\cap B=\emptyset`], '1'],
  [[R`X\perp Y`, R`V[X+Y]=V[X]+V[Y]`], '0'],
  [[R`X\perp Y`, R`\operatorname{Cov}(X,Y)=0`], '0'],
  [[R`A\subset B`, R`P(A)\le P(B)`], '0'],
  [[R`m=\frac{a+b}2`, R`(a-m)^2+(b-m)^2=\frac{(a-b)^2}2`], '0'],
  [[R`m=\frac s2`, R`s=a+b`, R`2m=a+b`], '0,1'],
  // 上の等式を条件に
  [[R`\alpha+\beta=3`, R`\alpha\beta=2`, R`\alpha^2+\beta^2=5`], '0,1'],
  [[R`a+\frac1a=3`, R`a^3+\frac1{a^3}=18`], '0'],
  [[R`\omega^3=1`, R`\omega\ne1`, R`\omega^2+\omega+1=0`], '0,1'],
  [[R`a+b=3`, R`c^2=4`], ''],
  [[R`a+b=3`, R`a^2+b^2=5`], '', ['a']],
  [[R`x+y=3`, R`x^2+y^2=5`], ''],
  // 三角形の角と、三角関数の値
  [[R`A+B+C=\pi`, R`\sin(A+B)=\sin C`], '0'],
  [[R`\sin\theta+\cos\theta=\frac12`, R`\sin\theta\cos\theta=-\frac38`], '0'],
  [[R`A+B+C=\pi`, R`\frac a{\sin A}=\frac b{\sin B}=\frac c{\sin C}`, R`c^2=a^2+b^2-2ab\cos C`], '0,1'],
  [[R`A+B+C=\pi`, R`\sin(A+B)=\sin C`], '', ['A']],
  [[R`\sin x=\frac12`, R`\cos^2x=\frac34`], ''],
  // 中身を決めていない集合
  [[R`A\cap B=\emptyset`, R`A\cup B=B`], '0'],
  [[R`A\subset B`, R`B\subset C`, R`A\subset C`], '0,1'],
  [[R`A\cap B=A\cap C`, R`A\cup B=A\cup C`, R`B=C`], '0,1'],
  [[R`A\subset B`, R`|A|\le|B|`], '0'],
  [[R`A\subset B`, R`C\cup D=D`], ''],
  [[R`A\text{ は閉集合}`, R`B\subset A`, R`\overline B\subset A`], '0,1'],
  [[R`A\text{ は開集合}`, R`B\text{ は開集合}`, R`A\cap B\text{ は開集合}`], '0,1'],
  [[R`A\text{ は閉集合}`, R`A=\{1\}`, R`A\cup B=B`], ''],
  [[R`A\cap B=\emptyset`, R`\chi_{A\cup B}=\chi_A+\chi_B`], '0'],
  [[R`f\text{ は単射}`, R`f(A\cap B)=f(A)\cap f(B)`], '0'],
  [[R`f\text{ は連続}`, R`f(\overline A)\subset\overline{f(A)}`], '0'],
  [[R`f\text{ は単射}`, R`g\text{ は単射}`, R`g\circ f\text{ は単射}`], '0,1'],
  [[R`f\text{ は単射}`, R`f(x)=x^2`, R`f(1)=1`], ''],
  [[R`f\text{ は単射}`, R`f(A)\subset f(B)`, R`A\subset B`], '0,1'],
  [[R`f(A\cap B)=f(A)\cap f(B)`, R`f(A)\subset f(B)`], ''],
  [[R`R\subset S`, R`R\circ T\subset S\circ T`], '0'],
  [[R`R=R^{-1}`, R`(R\circ R)^{-1}=R\circ R`], '0'],
  [[R`\sim\text{ は同値関係}`, R`a\sim b`, R`b\sim a`], '0,1'],
  [[R`C=A\cup B`, R`A\cap B=A`], ''],
  [[R`(A\cup B)^c=A^c\cup B^c`, R`(A\cap B)^c=A^c\cap B^c`], ''],
  [[R`A\subset B`, R`A=\{1,2\}`, R`A\cap B=A`], ''],
  // 使わない行・値の決まった名前
  [[R`m=\frac{a+b}2`, R`(a-c)^2=0`], ''],
  [[R`m=\frac{a+b}2`, R`2m=a+b`], '', ['m']],
  [[R`E[X]=np`, R`V[X]=np(1-p)`], ''],
  [[R`m=\frac{a+b}2`, R`x^2+y^2`], ''],
] as [string[], string, string[]?][]) {
  const at = rows.length === 3 ? 2 : want === '1' ? 0 : 1
  const got = given(rows, at, values)
  if (got !== want) throw new Error(`${rows.join(' ; ')}: ${got} → ${want}`)
}
for (const [latex, want] of [[R`A\cap B=\emptyset`, true], [R`X\perp Y`, true], [R`m=\frac{a+b}2`, true], [R`A=\{1,2\}`, false], [R`x^2+y^2=1`, false], [R`m=2`, false], [R`x+y=3`, false], [R`f(a)=3`, false], [R`\alpha+\beta=3`, true]] as const) {
  if (isPremiseRow(latexToText(latex)) !== want) throw new Error(`${latex}: ${latexToText(latex)}`)
}
console.log('premiseRows: ok')
