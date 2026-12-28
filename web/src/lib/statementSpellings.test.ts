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
// 変えない式
for (const latex of [R`x=\pm2`, R`y=\pm\sqrt{1-x^2}`, R`A\ni2`, R`[1,2;3,4]`, R`\{1,2,3\}`, R`P(A;B)`, R`\{(x,y);x<y\}`, R`x^2`, R`f(x)\equiv2(x+1)`, R`\lim_{x\to0}x`, R`\limsup_{n\to\infty}a_n`, R`f(3)=2(5)`]) {
  if (statementSpellings(latex) === latex) continue
  failures++
  console.log(`NG  変わった ${latex} → ${statementSpellings(latex)}`)
}
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('statementSpellings: ok')
