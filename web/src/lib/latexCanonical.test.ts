// 標準形・行列の関数の書き方（文書 37 の LN4）が、計算エンジンの文（core/tests/canonical_forms.rs と同じ形）になるか。実行: npm test
import { latexToText } from './latex.ts'

const R = String.raw
let failures = 0
for (const [latex, want] of [
  [R`\operatorname{charpoly}\left(A\right)`, '{charpoly} (A)'],
  [R`\operatorname{minpoly}\left(A,\left(1,0\right)\right)`, '{minpoly} (A,(1,0))'],
  [R`\operatorname{smith}\begin{pmatrix}4&0\\0&6\end{pmatrix}`, '{smith} ⟦4,0;0,6⟧'],
  [R`\operatorname{diagonalize}\left(A,\mathbb{R}\right)`, '@diagonalize (A,ℝ)'],
  [R`\operatorname{diagonalize}\left(A,\mathbb{F}_5\right)`, '@diagonalize (A, {vec_F}_5)'],
  [R`\operatorname{jordan}\left(A,\mathbb{F}_{5}\right)`, '@jordan (A, {vec_F}_5)'],
  [R`\operatorname{eig}\left(A,B\right)`, '@eig (A,B)'],
  [R`\chi_A\left(A\right)=O`, '{chi_A} (A)=O'],
  [R`\chi_{A}\left(t\right)`, '{chi_A} (t)'],
  [R`m_A\left(t\right)`, 'm_(A)(t)'],
  [R`e^{tA}`, 'e^(tA)'],
  [R`\sqrt{A}`, 'sqrt(A)'],
  [R`A^{\frac{1}{2}}`, 'A^(((1)/(2)))'],
  [R`\vec{x}'=A\vec{x}`, "{vec_x} '=A {vec_x}"],
  [R`x'=Ax`, "x'=Ax"],
]) {
  const got = latexToText(latex).trim()
  if (got !== want) {
    failures++
    console.log(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexCanonical: すべて成功')
