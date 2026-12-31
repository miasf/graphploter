// 行列の群 GL・SL・O・SO への所属: 量化の頭と中身・宣言の行の書き方（latex.ts の matrixGroupHead・matrixGroupMembers・matrixGroupNames）
import { latexToSetText, latexToText } from './latex.ts'

const raw = String.raw
let failures = 0
function check(name: string, actual: string, expected: string) {
  if (actual.replace(/\s+/g, '') === expected.replace(/\s+/g, '')) return
  failures++
  console.error(`NG  ${name}\n    結果: ${actual}\n    期待: ${expected}`)
}
const row = (latex: string, want: string) => check(latex, latexToSetText(latex), want)

// 中身の所属も条件に
row(raw`\forall A,B\in SL_2(\mathbb R)\ AB\in SL_2(\mathbb R)`, '@forall(A∈M_2(ℝ))@forall(B∈M_2(ℝ))(@detA=1∧@detB=1)⇒((@det(AB)=1))')
row(raw`\forall A,B\in GL_2(\mathbb R)\ A+B\in GL_2(\mathbb R)`, '@forall(A∈M_2(ℝ))@forall(B∈M_2(ℝ))(@detA≠0∧@detB≠0)⇒((@det(A+B)≠0))')
row(raw`\forall A\in SL_2(\mathbb R)\ 2A\in SL_2(\mathbb R)`, '@forall(A∈M_2(ℝ))(@detA=1)⇒((@det(2A)=1))')
row(raw`\forall A\in O_2(\mathbb R)\ A\in SO_2(\mathbb R)`, '@forall(A∈M_2(ℝ))(A^(T)A=I_2)⇒((A^(T)A=I_2∧@detA=1))')
row(raw`\forall A\in M_2(\mathbb R)\ (A\in SL_2(\mathbb R)\Rightarrow A\in GL_2(\mathbb R))`, '@forall(A∈M_2(ℝ))(@detA=1)⇒(@detA≠0)')
// 頭が続く文
row(raw`\forall A\in GL_2(\mathbb R)\ \forall B\in SL_2(\mathbb R)\ ABA^{-1}\in SL_2(\mathbb R)`, '@forall(A∈M_2(ℝ))(@detA≠0)⇒(@forall(B∈M_2(ℝ))(@detB=1)⇒((@det(ABA^(-1))=1)))')
// ほかの書き方
row(raw`\forall A\in\mathrm{SL}(2,\mathbb R)\ \det A=1`, '@forall(A∈M_2(ℝ))(@detA=1)⇒(@detA=1)')
row(raw`\forall P\in\mathrm{SO}(2)\ \det P=1`, '@forall(P∈{SO})(2)@detP=1')
// 宣言の行
for (const [latex, want] of [
  [raw`A,B\in\mathrm{GL}_2(\mathbb R)`, 'A,B∈GL_2(ℝ)'],
  [raw`A\in\operatorname{SL}(2,\mathbb R)`, 'A∈SL(2,ℝ)'],
  [raw`P\in\operatorname{SO}\left(3\right)`, 'P∈SO(3)'],
]) check(latex, latexToText(latex), want)

if (failures > 0) throw new Error(`失敗 ${failures} 件`)
console.log('matrixGroups: すべて成功')
