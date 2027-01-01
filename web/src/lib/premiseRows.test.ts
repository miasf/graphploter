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
  // 複素数の条件と、文字の決め方（complexPremises.ts）
  [[R`|z|=1`, R`\bar z=\frac1z`], '0'],
  [[R`|z|=|w|=1`, R`|zw|=1`], '0'],
  [[R`|z|=1`, R`|w|=1`, R`|zw|=1`], '0,1'],
  [[R`z+\bar z=0`, R`z^2=-|z|^2`], '0'],
  [[R`z=re^{i\theta}`, R`z^n=r^ne^{in\theta}`], '0'],
  [[R`z=x+iy`, R`|e^z|=e^x`], '0'],
  [[R`z^2+z+1=0`, R`z^3=1`], '0'],
  [[R`z^5=1`, R`z\ne1`, R`z^4+z^3+z^2+z+1=0`], '0,1'],
  [[R`|z|>1`, R`\frac1{1-z}=\sum_{n=0}^\infty z^n`], '0'],
  [[R`\omega=e^{2\pi i/n}`, R`\omega^n=1`], '0'],
  [[R`\operatorname{Re}z>0`, R`\operatorname{Re}w>0`, R`\operatorname{Arg}(zw)=\operatorname{Arg}z+\operatorname{Arg}w`], '0,1'],
  // 実数の図・つながらない行には渡さない
  [[R`x^2+y^2=1`, R`z=x^2+y^2`], ''],
  [[R`z=x^2-y^2`, R`x^2+y^2+z^2=4`], ''],
  [[R`|z|=1`, R`|w|=2`], ''],
  [[R`|z|=1`, R`x^2+y^2=1`], ''],
  // 使わない行・値の決まった名前
  [[R`A\cap B=\emptyset`, R`A\cup B=B`], ''],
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
