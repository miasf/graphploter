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
  // ベクトル・行列・合同式・整除・大小の条件
  [[R`\vec a\cdot\vec b=0`, R`|\vec a+\vec b|^2=|\vec a|^2+|\vec b|^2`], '0'],
  [[R`\vec a\perp\vec b`, R`\vec c\perp\vec d`, R`|\vec a+\vec b|=|\vec a-\vec b|`], '0'],
  [[R`\|\mathbf u\|=1`, R`\|\mathbf v\|=1`, R`(\mathbf u+\mathbf v)\cdot(\mathbf u-\mathbf v)=0`], '0,1'],
  [[R`AB=BA`, R`(A+B)^2=A^2+2AB+B^2`], '0'],
  [[R`A^\top=A`, R`B^\top=B`, R`(A+B)^\top=A+B`], '0,1'],
  [[R`a\equiv b\pmod n`, R`c\equiv d\pmod n`, R`ac\equiv bd\pmod n`], '0,1'],
  [[R`a\mid b`, R`b\mid c`, R`a\mid c`], '0,1'],
  [[R`\gcd(a,b)=1`, R`a\mid bc`, R`a\mid c`], '0,1'],
  [[R`a>b`, R`c>0`, R`ac>bc`], '0,1'],
  [[R`a+b=1`, R`ab\le\frac14`], '0'],
  [[R`a>0`, R`b>0`, R`ab=4`, R`a+b\ge4`], '0,1,2'],
  [[R`a+b=3`, R`ab=2`, R`a^2+b^2=5`], '0,1'],
  // 点・集合の文字、値や宣言のある文字には渡さない
  [[R`A+B=C`, R`(A+B)^2=C^2`], ''],
  [[R`\vec a\cdot\vec b=0`, R`\vec a=(1,2)`, R`|\vec a+\vec b|=|\vec a-\vec b|`], ''],
  [[R`a>b`, R`a,b\in\mathbb R`, R`a+1>b+1`], ''],
  [[R`a>b`, R`a+1>b+1`], '', ['a']],
  [[R`x>y`, R`x+1>y+1`], ''],
  // 情報量・重み・漸近の主張・面の数・漸化式（views/statementRows.ts）
  [[R`X\perp Y`, R`H(X,Y)=H(X)+H(Y)`], '0'],
  [[R`X\to Y\to Z`, R`I(X;Z)\le I(X;Y)`], '0'],
  [[R`\sum_{i=1}^np_i=1`, R`\sum_{i=1}^nq_i=1`, R`\sum_{i=1}^np_i\log\frac{p_i}{q_i}\ge0`], '0,1'],
  [[R`\sum_{i=1}^np_i=1`, R`\sum_{i=1}^nx_i^2\ge0`], ''],
  [[R`\sum_{i=1}^n\lambda_i=1`, R`\lambda_i\ge0`, R`\left(\sum_{i=1}^n\lambda_ix_i\right)^2\le\sum_{i=1}^n\lambda_ix_i^2`], '0,1'],
  [[R`a_{ij}=a_{ji}`, R`\sum_{i=1}^n\sum_{j=1}^na_{ij}=0`], '0'],
  [[R`f(n)=O(g(n))`, R`g(n)=O(h(n))`, R`f(n)=O(h(n))`], '0,1'],
  [[R`V-E+F=2`, R`3F\le2E`, R`E\le3V-6`], '0,1'],
  [[R`V-E+F=2`, R`3F\le2E`, R`E\le3V-6`], '', ['E']],
  [[R`T(n)=2T\left(\frac n2\right)+n`, R`T(1)=0`, R`T(8)=24`], '0,1'],
  [[R`v-e+f=2`, R`3f\le2e`, R`e\le3v-6`], '0,1'],
  [[R`a=3`, R`3f\le2e`, R`e\le3v-6`], ''],
  [[R`X=Y`, R`H(X,Y)=H(X)`], '0'],
  [[R`Ax=b`, R`\|b\|\le\|A\|\|x\|`], '0'],
  [[R`M=hf(\frac h2)`, R`T=\frac h2(f(0)+f(h))`, R`S=\frac{2M+T}3`, R`S=\frac h6(f(0)+4f(\frac h2)+f(h))`], '0,1,2'],
  [[R`f(x)=x^2`, R`x\in[0,2]`, R`\max_xf(x)=4`], '1'],
  [[R`f(x)=x^2`, R`0\le x\le2`, R`\max_xf(x)=4`], '1'],
  [[R`f(x)=x^2`, R`x\in[0,2]`, R`f(x)=4`], ''],
  // 使わない行・値の決まった名前
  [[R`A\cap B=\emptyset`, R`A\cup B=B`], ''],
  [[R`m=\frac{a+b}2`, R`(a-c)^2=0`], ''],
  [[R`m=\frac{a+b}2`, R`2m=a+b`], '', ['m']],
  [[R`E[X]=np`, R`V[X]=np(1-p)`], ''],
  [[R`m=\frac{a+b}2`, R`x^2+y^2`], ''],
] as [string[], string, string[]?][]) {
  const at = rows.length >= 3 ? rows.length - 1 : want === '1' ? 0 : 1
  const got = given(rows, at, values)
  if (got !== want) throw new Error(`${rows.join(' ; ')}: ${got} → ${want}`)
}
for (const [latex, want] of [[R`A\cap B=\emptyset`, true], [R`X\perp Y`, true], [R`m=\frac{a+b}2`, true], [R`A=\{1,2\}`, false], [R`x^2+y^2=1`, false], [R`m=2`, false], [R`x+y=3`, false], [R`f(a)=3`, false], [R`\alpha+\beta=3`, true]] as const) {
  if (isPremiseRow(latexToText(latex)) !== want) throw new Error(`${latex}: ${latexToText(latex)}`)
}
console.log('premiseRows: ok')
