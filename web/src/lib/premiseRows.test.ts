// 公式の行の前提の行の受け渡し（views/premiseRows.ts）: A∩B=∅・X⟂Y・m=(a+b)/2 は定義ではないので、使う行にだけ渡す
import { latexToText } from './latex.ts'
import { isOpenClaim, isPremiseRow, premiseRowsFor } from './views/premiseRows.ts'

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
  // スライダーの値は計算エンジンが入れるので、ほかの文字でつながれば渡す
  [[R`a+b=3`, R`a^2+b^2=5`], '0', ['a']],
  [[R`b>a`, R`b^2>a^2`], '0', ['a']],
  [[R`a+b=3`, R`a^2+b^2=5`], '', ['a', 'b']],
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
  [[R`n=qd+r`, R`0\le r<d`, R`\left\lfloor\frac nd\right\rfloor=q`], '0,1'],
  [[R`a+b=1`, R`ab\le\frac14`], '0'],
  [[R`a>0`, R`b>0`, R`ab=4`, R`a+b\ge4`], '0,1,2'],
  [[R`a+b=3`, R`ab=2`, R`a^2+b^2=5`], '0,1'],
  // 点・集合の文字、値のある文字には渡さない
  [[R`A+B=C`, R`(A+B)^2=C^2`], '0'],
  [[R`\vec a\cdot\vec b=0`, R`\vec a=(1,2)`, R`|\vec a+\vec b|=|\vec a-\vec b|`], '0,1'],
  [[R`a>b`, R`a,b\in\mathbb R`, R`a+1>b+1`], '0,1'],
  [[R`a>b`, R`a+1>b+1`], '0', ['a']],
  [[R`a>b`, R`a+1>b+1`], '', ['a', 'b']],
  [[R`x>y`, R`x+1>y+1`], ''],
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
  // 文字の範囲・数列の条件・関数の条件・媒介変数の式（views/linkedRows.ts・parametricRows.ts）
  [[R`a>0`, R`a+\frac1a\ge2`], '0'],
  [[R`a>0`, R`a+\frac1a\ge2`], '', ['a']],
  [[R`a>0`, R`b^2+1\ge2b`], ''],
  [[R`a_n\to\alpha`, R`b_n\to\beta`, R`\lim_{n\to\infty}(a_n+b_n)=\alpha+\beta`], '0,1'],
  [[R`0\le a_n\le b_n`, R`\sum_{n=1}^\infty b_n\text{ は収束}`, R`\sum_{n=1}^\infty a_n\text{ は収束}`], '0,1'],
  [[R`f(-x)=-f(x)`, R`\int_{-a}^af(x)dx=0`], '0'],
  [[R`x=a(t-\sin t)`, R`y=a(1-\cos t)`, R`\frac{dy}{dx}=\frac{\sin t}{1-\cos t}`], '0,1'],
  // 中身を決めていない集合
  [[R`A\cap B=\emptyset`, R`A\cup B=B`], '0'],
  [[R`A\subset B`, R`B\subset C`, R`A\subset C`], '0,1'],
  [[R`A\cap B=A\cap C`, R`A\cup B=A\cup C`, R`B=C`], '0,1'],
  [[R`A\subset B`, R`|A|\le|B|`], '0'],
  [[R`A\subset B`, R`C\cup D=D`], ''],
  [[R`A\text{ は閉集合}`, R`B\subset A`, R`\overline B\subset A`], '0,1'],
  [[R`A\text{ は開集合}`, R`B\text{ は開集合}`, R`A\cap B\text{ は開集合}`], '0,1'],
  [[R`A\text{ は閉集合}`, R`A=\{1\}`, R`A\cup B=B`], '0,1'],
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
  // 中身を決めていない B でつながる
  [[R`A\subset B`, R`A=\{1,2\}`, R`A\cap B=A`], '0'],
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
  // 情報量・重み・漸近の主張・面の数・漸化式（views/linkedRows.ts）
  [[R`X\perp Y`, R`H(X,Y)=H(X)+H(Y)`], '0'],
  [[R`X\to Y\to Z`, R`I(X;Z)\le I(X;Y)`], '0'],
  [[R`\sum_{i=1}^np_i=1`, R`\sum_{i=1}^nq_i=1`, R`\sum_{i=1}^np_i\log\frac{p_i}{q_i}\ge0`], '0,1'],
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
  // 行の形によらない決まり（views/linkedRows.ts）
  [[R`f(a)=0`, R`f'(a)=0`, R`\lim_{x\to a}\frac{f(x)}{(x-a)^2}=f''(a)`], '1'],
  [[R`E[X]=0`, R`V[X]=E[X^2]`], '0'],
  [[R`\rho(X,Y)=1`, R`\operatorname{Cov}(X,Y)=\sigma(X)\sigma(Y)`], '0'],
  [[R`R\text{ は対称的}`, R`R\text{ は推移的}`, R`xRy\Rightarrow xRx`], '0,1'],
  [[R`xRy\Leftrightarrow x^2=y^2`, R`\forall x\forall y\forall z\ xRy\land yRz\Rightarrow xRz`], '0'],
  [[R`G=\mathbb Z/10\mathbb Z`, R`H=\{0,5\}`, R`H\subseteq G`, R`\forall g\in H\ \forall h\in H\ g-h\in H`], '2'],
  // 定義を通して使う文字
  [[R`T(z)=\frac{z-a}{1-\overline az}`, R`|a|<1`, R`|z|<1`, R`|T(z)|<1`], '1,2'],
  // つながらない行
  [[R`p^2=2q^2`, R`a+b\ge2\sqrt{ab}`], ''],
  // 複素数の条件（views/complexPremises.ts）
  [[R`|z|=|w|`, R`z\bar z=w\bar w`], '0'],
  [[R`z+w=0`, R`|z|=|w|`], '0'],
  [[R`|z|=|w|`, R`z=w`], '0'],
  [[R`z^n=1`, R`z\ne1`, R`\sum_{k=0}^{n-1}z^k=0`], '0,1'],
  // e を数と決めた行
  [[R`e=3`, R`e^2=9`], '0'],
  [[R`e=3`, R`x^2=9`], ''],
  [[R`e=3`, R`\sec x=2`], ''],
  // 名前の付かない決め方（views/symbolRows.ts）
  [[R`(z_1,z_2;z_3,z_4)=\frac{(z_1-z_3)(z_2-z_4)}{(z_1-z_4)(z_2-z_3)}`, R`(0,1;2,3)=\frac43`], '0'],
  [[R`x\in[0,1]`, R`\max_xx^2=1`], '0'],
  [[R`x\in[0,1]`, R`\max_tt^2=1`], ''],
  [[R`\theta=\sqrt[3]2`, R`K=\mathbb Q(\theta)`, R`[K:\mathbb Q]=3`], '0,1'],
  // 使わない行・値の決まった名前
  [[R`m=\frac{a+b}2`, R`(a-c)^2=0`], ''],
  [[R`m=\frac{a+b}2`, R`2m=a+b`], '', ['m']],
  [[R`m=\frac{a+b}2`, R`x^2+y^2`], ''],
] as [string[], string, string[]?][]) {
  const at = rows.length >= 3 ? rows.length - 1 : want === '1' ? 0 : 1
  const got = given(rows, at, values)
  if (got !== want) throw new Error(`${rows.join(' ; ')}: ${got} → ${want}`)
}
// 値の決まった文字と決まっていない文字の混ざった条件は、単独では主張と読まれる
for (const [values, want] of [[['', 'a'], true], [[''], false], [['', 'a', 'b', 'c'], false]] as [string[], boolean][]) {
  if (isOpenClaim(['a+b=c', 'c-b=2'], 0, new Set(values)) !== want) throw new Error(`a+b=c は主張と読まれる行か: ${values}`)
}
// 極座標の曲線を並べた一覧
if (given([R`r=1+\cos\theta`, R`r=2\cos\theta`, R`r=\sqrt{\theta}`], 2) !== '') throw new Error('極座標の曲線を条件として渡した')
// 上の行から出る結論の行 a=b は、上の行へ決める行として渡さない。m=(a+b)/2 は渡す
for (const [rows, want] of [[[R`a^2=b^2`, 'a>0', 'b>0', 'a=b'], ''], [[R`a^2=b^2`, 'a=-b'], ''], [[R`(a-m)^2+(b-m)^2=\frac{(a-b)^2}2`, R`m=\frac{a+b}2`], '1']] as [string[], string][]) {
  const got = given(rows, 0)
  if (got !== want) throw new Error(`${rows.join(' ; ')}: ${got}`)
}
for (const [latex, want] of [[R`A\cap B=\emptyset`, true], [R`X\perp Y`, true], [R`m=\frac{a+b}2`, true], [R`A=\{1,2\}`, false], [R`x^2+y^2=1`, false], [R`m=2`, false], [R`x+y=3`, false], [R`f(a)=3`, true], [R`\alpha+\beta=3`, true]] as const) {
  if (isPremiseRow(latexToText(latex)) !== want) throw new Error(`${latex}: ${latexToText(latex)}`)
}
console.log('premiseRows: ok')
