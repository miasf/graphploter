// テンソルの書き方の変換（tensorLatex.ts と、latex.ts のほかの読みに残す所）
import { latexToText } from './latex.ts'

const R = String.raw
function check(latex: string, expected: string) {
  const text = latexToText(latex).replace(/\s+/g, '')
  if (text !== expected.replace(/\s+/g, '')) throw new Error(`${latex} → ${text}（${expected} のはず）`)
}

// einsum の 1 つ目の引数は、どの打ち方でも同じ
const einsum = '{einsum}("ij,jk->ik",A,B)'
for (const latex of [
  R`\operatorname{einsum}("ij,jk->ik",A,B)`,
  R`\operatorname{einsum}\left("ij,jk\to ik",A,B\right)`,
  R`\operatorname{einsum}\left("ij,jk\rightarrow ik",A,B\right)`,
  R`\operatorname{einsum}(\text{ij,jk->ik},A,B)`,
  R`\operatorname{einsum}(\text{"ij,jk->ik"},A,B)`,
  R`\operatorname{einsum}(\text{ij,jk}\to\text{ik},A,B)`,
]) check(latex, einsum)
check(R`\operatorname{einsum}\left("ii",A\right)`, '{einsum}("ii",A)')
check(R`\operatorname{einsum}\left("ij\to",A\right)`, '{einsum}("ij->",A)')
check(R`C=\operatorname{einsum}\left("ij,jk\to ik",A,B\right)`, `C=${einsum}`)

// 成分・断面・縮約
check(R`T_{ijk}=i-2j+3k,\ 1\le i\le2,\ 1\le j,k\le3`, 'T_(ijk)=i-2j+3k,1<=i<=2,1<=j<=3,1<=k<=3')
check(R`T_{::1}=A`, 'T_(::1)=A')
check(R`T_{\cdot\cdot1}`, 'T_(**1)')
check(R`T\left(\cdot,v,w\right)`, 'T(*,v,w)')
check(R`T=v^{\otimes3}`, 'T=v^(⊗3)')
check(R`T=\sum_{r=1}^{2}a_r\otimes b_r\otimes c_r`, 'T=@sum(r,1,2)a_(r)⊗b_(r)⊗c_(r)')

// 番号がギリシャ文字の Σ・カンマの無い Σ
check(R`\sum_{\rho}T_{\mu\nu\rho}`, '@sumset({rho};⊤)T_(munurho)')
check(R`\sum_{\mu,\nu}T_{\mu\nu}`, '@sumset(({mu},{nu});⊤)T_(munu)')
check(R`\sum_{ij}A_{ij}B_{ij}`, '@sumset((i,j);⊤)A_(ij)B_(ij)')

// ほかの → は、今までのまま
check(R`\lim_{x\to0}x`, '@lim(x,0)x')

console.log('tensorLatex ok')
