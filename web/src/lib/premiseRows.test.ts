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
  // 文字の範囲だけの行は、積分・極限・関数のある主張の条件に
  [[R`a>0`, R`\int_{-\infty}^{\infty}e^{-ax^2}dx=\sqrt{\frac{\pi}{a}}`], '0'],
  [[R`n\in\mathbb{N}`, R`\int_0^{2\pi}\sin^2nx\,dx=\pi`], '0'],
  [[R`m,n\in\mathbb{N}`, R`m\ne n`, R`\int_0^{2\pi}\sin mx\sin nx\,dx=0`], '0,1'],
  [[R`|r|<1`, R`\lim_{n\to\infty}r^n=0`], '0'],
  [[R`0<\theta<\pi`, R`\sqrt{1-\cos^2\theta}=\sin\theta`], '0'],
  [[R`a>b`, R`b>0`, R`c>0`, R`\int_0^{2\pi}\frac{d\theta}{a+b\cos\theta}=\frac{2\pi}{\sqrt{a^2-b^2}}`], '0,1'],
  [[R`a>0`, R`\int_0^{\infty}e^{-ax}dx=\frac1a`], '', ['a']],
  [[R`a>0`, R`y=\sin ax`], ''],
  [[R`a>0`, R`f(x)=e^{-ax}`], ''],
  [[R`x>0`, R`\sqrt{x^2}=x`], ''],
  [[R`b>0`, R`\int_0^{\infty}e^{-ax}dx=\frac1a`], ''],
  // 写像 D の行があれば、D は「どの行列でも」の文字でない
  [[R`D:V\to V,\ p\mapsto p'`, R`D^{2}=O`, R`D^{3}=O`], ''],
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
