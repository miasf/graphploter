// 数の種類を言葉で書いた条件（whenPhrases.ts）
import { latexToText } from './latex.ts'
import { whenPhrases } from './whenPhrases.ts'

const R = String.raw
for (const [latex, want] of [
  [R`\text{$p$ は素数}`, 'isprime (p)=1'],
  [R`p\text{ が素数ならば }a^p\equiv a\pmod p`, 'isprime (p)=1⇒mod((a^(p))-(a),p)=0'],
  [R`n\text{ が奇数のとき、}n^2\equiv1\pmod8`, 'mod (n,2)=1⇒mod((n^(2))-(1),8)=0'],
  [R`a\text{ と }b\text{ は互いに素}`, 'gcd (a,b)=1'],
  [R`a\text{ と }b\text{ が互いに素ならば }\varphi(ab)=\varphi(a)\varphi(b)`, 'gcd (a,b)=1⇒ phi (ab)= phi (a) phi (b)'],
  [R`p\text{ is an odd prime}`, 'p は奇素数'],
] as const) {
  const got = latexToText(latex).replace(/\s+/g, ' ').trim()
  if (got !== want) throw new Error(`${latex}: ${got} → ${want}`)
}
// ほかの文は変えない
for (const latex of [R`f\text{ は }x=0\text{ で連続}`, R`\text{面積}=12`, R`x\text{ は有理数}`, R`y=x^2`, R`f(n)=\begin{cases}1&n\text{ が奇数のとき}\\0&\text{otherwise}\end{cases}`, R`X\text{ と }Y\text{ は独立}`]) {
  if (whenPhrases(latex) !== latex) throw new Error(`${latex}: ${whenPhrases(latex)}`)
}
console.log('whenPhrases: ok')
