// 行列値の微分形式の書き方（文書 39 の WF7）: LaTeX → 計算エンジンの文と、定義の行の名前。計算は core/tests/matrix_forms.rs
import { latexToSetText, latexToText } from './latex.ts'
import { autoCoord } from './coords.ts'
import { viewDefinitionName } from './views/viewNames.ts'

const R = String.raw
const failures: string[] = []
const plain = (s: string) => s.replace(/\s+/g, '')

for (const [latex, want] of [
  [R`A=\begin{pmatrix}0&dx\\dy&0\end{pmatrix}`, 'A=⟦0,dx;dy,0⟧'],
  [R`A=\begin{bmatrix}0&\mathrm dx\\\mathrm{d}y&0\end{bmatrix}`, 'A=⟦0,dx;dy,0⟧'],
  [R`A\wedge A=\begin{pmatrix}dx\wedge dy&0\\0&-dx\wedge dy\end{pmatrix}`, 'A∧A=⟦dx∧dy,0;0,-dx∧dy⟧'],
  [R`F=dA+A\wedge A`, 'F=dA+A∧A'],
  [R`dF+A\wedge F-F\wedge A=0`, 'dF+A∧F-F∧A=0'],
  [R`B=g^{-1}Ag+g^{-1}\,dg`, 'B=g^(-1)Ag+g^(-1)dg'],
  [R`\operatorname{tr}(A\wedge B)=-\operatorname{tr}(B\wedge A)`, '@tr(A∧B)=-@tr(B∧A)'],
  [R`A\wedge A=[P,Q]\,dx\wedge dy`, 'A∧A=[P,Q]dx∧dy'],
  [R`(A\wedge A)_{1,2}`, '@submat(A∧A,1,2)'],
  [R`\alpha\wedge d\alpha\neq0`, '{alpha}∧d{alpha}≠0'],
]) {
  for (const f of [latexToText, latexToSetText]) {
    const got = plain(f(latex))
    if (got !== want) failures.push(`${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}

// 隠したまま開いた定義の行の名前
for (const [latex, name] of [
  [R`A=\begin{pmatrix}0&dx\\dy&0\end{pmatrix}`, 'A'],
  [R`F=dA+A\wedge A`, 'F'],
  [R`B=g^{-1}Ag+g^{-1}\,dg`, 'B'],
  [R`\Omega=d\omega+\omega\wedge\omega`, 'Omega'],
  [R`dA+A\wedge A=0`, null],
  [R`A\wedge A=B`, null],
  [R`D=ad-bc`, null],
] as [string, string | null][]) {
  const got = viewDefinitionName(latexToText(latex))
  if (got !== name) failures.push(`${latex} の名前\n    結果: ${got}\n    期待: ${name}`)
}
// θ という名前の形式は、極座標の式でない
for (const [latex, kind] of [
  [R`\theta=g^{-1}\,dg`, null],
  [R`d\theta+\theta\wedge\theta=0`, null],
  [R`\theta=p\,dq`, null],
  [R`r=1+\cos\theta`, 'cylinder'],
  [R`\theta=1`, 'cylinder'],
] as [string, string | null][]) {
  const got = autoCoord(latexToText(latex), false, new Set())?.kind ?? null
  if (got !== kind) failures.push(`${latex} の座標系: ${got}（期待 ${kind}）`)
}
if (failures.length > 0) throw new Error(`${failures.length} 件失敗\n${failures.join('\n')}`)
console.log('ok latexMatrixForms')
