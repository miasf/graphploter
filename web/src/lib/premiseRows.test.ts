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
  // 確率変数の符号・平均などの名前（views/chanceRows.ts）
  [[R`X\ge0`, R`P(X\ge a)\le\frac{E[X]}a`], '0'],
  [[R`E[X]=\mu`, R`V[X]=\sigma^2`, R`P(|X-\mu|\ge k\sigma)\le\frac1{k^2}`], '0,1'],
  [[R`\operatorname{Cov}(X,Y)=0`, R`V[X+Y]=V[X]+V[Y]`], '0'],
  [[R`E[XY]=E[X]E[Y]`, R`\operatorname{Cov}(X,Y)=0`], '0'],
  [[R`X\perp Y`, R`\rho(X,Y)=0`], '0'],
  [[R`a>0`, R`\sigma(aX)=a\sigma(X)`], '0'],
  [[R`\Omega=A\cup B`, R`A\cap B=\emptyset`, R`P(C)=P(C\cap A)+P(C\cap B)`], '0,1'],
  [[R`P(A\cap B)=P(A)P(B)`, R`P(A\cap B^c)=P(A)P(B^c)`], '0'],
  [[R`Y\ge0`, R`P(X\ge a)\le\frac{E[X]}a`], ''],
  [[R`a>0`, R`\sigma(aX)=a\sigma(X)`], '', ['a']],
  // 分布の行と、確率変数・データから作った量（views/chanceRows.ts の sourceRowsFor）
  [[R`X\sim\mathrm{Exp}(\lambda)`, R`E[X]=\frac1\lambda`], '0'],
  [[R`X_1,\dots,X_n\sim\mathrm{Ber}(p)`, R`E\left[\sum_{i=1}^nX_i\right]=np`], '0'],
  [[R`X_1,\dots,X_n\sim N(\mu,\sigma^2)`, R`\bar X=\frac1n\sum_{i=1}^nX_i`, R`\frac{\bar X-\mu}{\sigma/\sqrt n}\sim N(0,1)`], '0,1'],
  [[R`X\sim\mathrm{Po}(\lambda)`, R`Y\sim\mathrm{Po}(\mu)`, R`X+Y\sim\mathrm{Po}(\lambda+\mu)`], '0,1'],
  [[R`u^2=\frac1{n-1}\sum_{i=1}^n(x_i-\bar x)^2`, R`s^2=\frac1n\sum_{i=1}^n(x_i-\bar x)^2`, R`u^2=\frac n{n-1}s^2`], '0,1'],
  [[R`y_i=ax_i+b`, R`\sum_{i=1}^n(y_i-\bar y)^2=a^2\sum_{i=1}^n(x_i-\bar x)^2`], '0'],
  [[R`X\sim N(0,1)`, R`Y\sim N(0,1)`], ''],
  [[R`Y\sim N(0,1)`, R`E[X]=3`], ''],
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
