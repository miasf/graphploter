// 本で使う演算子の書き方（bookOperators.ts）
import { latexToSetText } from './latex.ts'

const R = String.raw
const plain = (s: string) => latexToSetText(s).replace(/\s+/g, '')
for (const [latex, want] of [
  [R`\det_{\mathbb R}Dg=2`, '@detDg=2'],
  [R`X\sim\operatorname{Unif}\{2,3i\}`, 'X∼U⦃2,3i⦄'],
  [R`X\sim\operatorname{Unif}(0,2)`, 'X∼U(0,2)'],
  [R`\mathbb E e^{isX}=\cos s`, '@mean(e^(isX))=coss'],
  [R`\mathbb EX^2+1`, '@mean(X^(2))+1'],
  [R`\mathbb E|X|=2`, '@mean(abs(X))=2'],
  [R`\mathbb E[X]=2`, '@mean(X)=2'],
  [R`\operatorname{Spec}_{\mathbb R}M=\varnothing`, '⦃{lambda}∣({lambda}∈ℝ)∧(@det({lambda}I-M)=0)⦄=∅'],
  [R`\operatorname{Spec}(M)=\{1,4\}`, '⦃{lambda}∣({lambda}∈ℂ)∧(@det({lambda}I-M)=0)⦄=⦃1,4⦄'],
  // 利用者の名前のまま
  [R`\operatorname{Spec}(n)=n+1`, '{Spec}(n)=n+1'],
] as const) {
  const got = plain(latex)
  if (got !== want) throw new Error(`${latex}: ${got} → expected ${want}`)
}
