// 文と集合の書き方の違い（statementSpellings.ts）: 同じ計算エンジンの文になるか・関係の無い式を変えないか
import { latexToSetText } from './latex.ts'
import { statementSpellings } from './statementSpellings.ts'

const R = String.raw
let failures = 0
const text = (latex: string) => {
  try {
    return latexToSetText(latex)!.replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
const same = (a: string, b: string) => {
  if (text(a) === text(b) && !text(a).startsWith('誤り')) return
  failures++
  console.log(`NG  ${a}: ${text(a)}\n    ${b}: ${text(b)}`)
}
same(R`{}^\forall x\in\mathbb R,\ x^2\ge0`, R`\forall x\in\mathbb R,\ x^2\ge0`)
same(R`{}^{\exists}x\in\mathbb R,\ x^2=2`, R`\exists x\in\mathbb R,\ x^2=2`)
same(R`\exists x\in\mathbb R\text{ s.t. }x^2=2`, R`\exists x\in\mathbb R,\ x^2=2`)
same(R`\forall y>0\ \exists x\in\mathbb R\ \mathrm{s.t.}\ x^2=y`, R`\forall y>0\ \exists x\in\mathbb R,\ x^2=y`)
same(R`\operatorname{card}(A)=3`, R`\#(A)=3`)
same(R`\operatorname{card}A=3`, R`\#(A)=3`)
same(R`\{x\in\mathbb R;x^2=4\}=\{-2,2\}`, R`\{x\in\mathbb R\mid x^2=4\}=\{-2,2\}`)
same(R`A=\{x\in\mathbb R\,;\,x^2<4\}`, R`A=\{x\in\mathbb R\mid x^2<4\}`)
same(R`\{2n\mid n\in\mathbb Z\}\ni4`, R`4\in\{2n\mid n\in\mathbb Z\}`)
same(R`\forall x\in\mathbb R\ (x^2=4\iff x=\pm2)`, R`\forall x\in\mathbb R\ (x^2=4\iff (x=2\lor x=-2))`)
same(R`17\equiv2\ (\mathrm{mod}\ 5)`, R`17\equiv2\pmod{5}`)
same(R`17\equiv2\ (\operatorname{mod}5)`, R`17\equiv2\pmod{5}`)
same(R`17\equiv2\ (\bmod\ 5)`, R`17\equiv2\pmod{5}`)
same(R`17\equiv2\ (5)`, R`17\equiv2\pmod{5}`)
same(R`a^2\equiv b\quad\left(p\right)`, R`a^2\equiv b\pmod{p}`)
same(R`\int_0^\pi\sin x\;{\rm d}x=2`, R`\int_0^\pi\sin x\,dx=2`)
same(R`\int_1^2\frac{\mathrm d x}{x}=\ln2`, R`\int_1^2\frac{dx}{x}=\ln2`)
same(R`\lim a_n=1`, R`\lim_{n\to\infty}a_n=1`)
same(R`\lim\sup_{n\to\infty}a_n=1`, R`\limsup_{n\to\infty}a_n=1`)
same(R`\nabla\times F=\vec0`, R`\nabla\times F=0`)
same(R`\sum_{i<j}^{3}ij=11`, R`\sum_{\substack{i,j=1\\i<j}}^{3}ij=11`)
same(R`\prod_{i\ne j}^nx_ix_j`, R`\prod_{\substack{i,j=1\\i\ne j}}^nx_ix_j`)
same(R`\sum_{i,j}^3ij=36`, R`\sum_{i,j=1}^3ij=36`)
const pieces = R`f(x)=\begin{cases}x&x\ge0\\-x&x<0\end{cases}`
same(R`f(x)=\begin{cases}x,&x\ge0,\\-x,&x<0.\end{cases}`, pieces)
same(R`f(x)=\begin{cases}x,\ &x\ge0;\\[2pt]-x,&x<0\end{cases}`, pieces)
const kinds = R`f(x)=\begin{cases}1&x\in\mathbb Q\\0&x\notin\mathbb Q\end{cases}`
same(R`f(x)=\begin{cases}1&(x\text{ は有理数})\\0&(x\text{ は無理数})\end{cases}`, R`f(x)=\begin{cases}1&(x\in\mathbb Q)\\0&(x\notin\mathbb Q)\end{cases}`)
same(R`f(x)=\begin{cases}1,&x\text{ is rational},\\0,&x\text{ is irrational}.\end{cases}`, kinds)
same(R`\forall n\in\mathbb Z\ n^2\equiv0\pmod4\lor n^2\equiv1\pmod4`, R`\forall n\in\mathbb Z,\ n^2\equiv0\pmod4\lor n^2\equiv1\pmod4`)
same(R`\exists_1x\in\mathbb R\ x^3=2`, R`\exists!x\in\mathbb R\ x^3=2`)
same(R`\not\exists x\in\mathbb R\ x^2=-1`, R`\nexists x\in\mathbb R\ x^2=-1`)
same(R`\forall p\in\mathbb P\ (p\ge5\Rightarrow p\equiv\pm1\pmod6)`, R`\forall p\in\mathbb P\ (p\ge5\Rightarrow (p\equiv1\pmod6\lor p\equiv-1\pmod6))`)
same(R`\forall n\in\mathbb N\ (n\ge5),\ n^2<2^n`, R`\forall n\in\mathbb N,\ n\ge5\Rightarrow n^2<2^n`)
same(R`\forall n\ge5,n\in\mathbb N,\ n^2<2^n`, R`\forall n\in\mathbb N,\ n\ge5\Rightarrow n^2<2^n`)
same(R`\forall x\in\mathbb R\ (x>1),\ x>2\Rightarrow x^2>4`, R`\forall x\in\mathbb R,\ x>1\Rightarrow (x>2\Rightarrow x^2>4)`)
same(R`\forall n\in\mathbb Z,\ n^2\equiv0,1\pmod4`, R`\forall n\in\mathbb Z,\ (n^2\equiv0\pmod4\lor n^2\equiv1\pmod4)`)
same(R`\forall n\in\mathbb Z,\ n^2\not\equiv2\text{ または }3\pmod4`, R`\forall n\in\mathbb Z,\ (\neg(n^2\equiv2\pmod4)\land\neg(n^2\equiv3\pmod4))`)
same(R`\forall n\in\mathbb Z\ (n\equiv1\pmod2\Rightarrow (n+1)^2\equiv0,4\pmod8)`, R`\forall n\in\mathbb Z\ (n\equiv1\pmod2\Rightarrow ((n+1)^2\equiv0\pmod8\lor (n+1)^2\equiv4\pmod8))`)
same(R`\mathrm B(2,3)=\frac1{12}`, R`\operatorname{beta}(2,3)=\frac1{12}`)
same(R`\operatorname{LCM}(4,6)=12`, R`\operatorname{lcm}(4,6)=12`)
same(R`x^2=4\therefore x=\pm2`, R`x^2=4\Rightarrow (x=2\lor x=-2)`)
same(R`\therefore x=2`, R`x=2`)
same(R`\vec a\cdot\vec b=0\iff\vec a\perp\vec b`, R`\vec a\cdot\vec b=0\iff\vec a\cdot \vec b=0`)
// 英語の性質の文
same(R`f\text{ has a local minimum at }x=1`, R`f\text{ は }x=1\text{ で極小}`)
same(R`x=1\text{ is a local maximum point of }f`, R`f\text{ は }x=1\text{ で極大}`)
same(R`f\text{ is not differentiable at }x=0`, R`f\text{ は }x=0\text{ で微分可能でない}`)
same(R`f(x)\text{ is strictly increasing on }(0,\infty)`, R`f(x)\text{ は }(0,\infty)\text{ で狭義単調増加}`)
same(R`f\text{ is an odd function}`, R`f\text{ は奇関数}`)
same(R`\sqrt2\text{ is irrational}`, R`\sqrt2\text{ は無理数}`)
// 命題の上線は否定・n( ) は要素の数
same(R`\overline{p\land q}\iff\bar p\lor\bar q`, R`\neg(p\land q)\iff\neg p\lor\neg q`)
same(R`\overline{\bar p\lor q}\iff p\land\bar q`, R`\neg(\neg p\lor q)\iff p\land\neg q`)
same(R`n(A\cup B)=n(A)+n(B)-n(A\cap B)`, R`\#(A\cup B)=\#(A)+\#(B)-\#(A\cap B)`)
// 変えない式
for (const latex of [R`x=\pm2`, R`4\text{ is even}`, R`a\text{ is large}`, R`\vec a\perp\vec b`, R`\overline{pq}=\bar p\bar q`, R`\overline{z+w}=\bar z+\bar w`, R`n(a+b)=na+nb`, R`n(A)=3`, R`\forall x\in\mathbb R\ (x^2\ge0)`, R`\forall x\in\mathbb R,\ (x^2\ge0),\ x<x+1`, R`a\equiv1\pmod5`, R`y=\pm\sqrt{1-x^2}`, R`A\ni2`, R`[1,2;3,4]`, R`\{1,2,3\}`, R`P(A;B)`, R`\{(x,y);x<y\}`, R`x^2`, R`f(x)\equiv2(x+1)`, R`\lim_{x\to0}x`, R`\limsup_{n\to\infty}a_n`, R`f(3)=2(5)`, pieces, R`f(x)=\begin{cases}1.5&x>0\\(1,2)_1&x<0\end{cases}`, R`\sum_{i<j}a_{ij}`, R`\sum_{i,j\in S}^{}ij`]) {
  if (statementSpellings(latex) === latex) continue
  failures++
  console.log(`NG  変わった ${latex} → ${statementSpellings(latex)}`)
}
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('statementSpellings: ok')
