// テンソルの書き方の変換（tensorLatex.ts と、latex.ts のほかの読みに残す所）
import { definitionKey } from './params.ts'
import { tensorHead } from './tensorRows.ts'
import { viewDefinitionName } from './views/viewNames.ts'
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

// テンソルを決める行の名前（計算の前から分かる）。断面は、断面ごとに別の行
const named = (latex: string, want: string | null) => {
  const got = viewDefinitionName(latexToText(latex))
  if (got !== want) throw Error(`名前 ${latex}: ${got}（正: ${want}）`)
}
named(R`T=u\otimes v\otimes w`, 'T')
named(R`T=\sum_{r=1}^{2}a_r\otimes b_r\otimes c_r`, 'T')
named(R`C=\operatorname{einsum}("ij,jk->ik",A,B)`, 'C')
named(R`S=\operatorname{Sym}(T)`, 'S')
named(R`T_{::1}=A`, 'T')
named(R`T_{\cdot1\cdot}=A`, 'T')
named(R`u\otimes v=v\otimes u`, null)
named(R`a_{2\cdot3}=5`, null)
const keys = [R`T_{::1}=A`, R`T_{::2}=B`, R`T_{\cdot\cdot1}=B`, R`T_{1::}=A`].map((l) => definitionKey('T', latexToText(l)))
if (keys[0] === keys[1] || keys[0] !== keys[2] || keys[0] === keys[3]) throw Error(`断面の行の見分け: ${keys.join(' ')}`)

// 同じ名前の 2 つ目の行が、確かめる等式か（範囲を分けて決める行・自分を使う行は除く）
const heads = (latex: string, want: string | null) => {
  const h = tensorHead(latexToText(latex))
  const got = h && `${h.name}${h.ranged ? ' 範囲' : ''}`
  if (got !== want) throw Error(`左辺 ${latex}: ${got}（正: ${want}）`)
}
heads(R`T=u\otimes v\otimes w`, 'T')
heads(R`T_{ijk}=u_iv_jw_k`, 'T')
heads(R`T_{\mu\nu}=u_\mu v_\nu`, 'T')
heads(R`T_{ijk}=i+j+k,\ 1\le i,j,k\le2`, 'T 範囲')
heads(R`T_{ijk}=T_{jik}`, null)
heads(R`T_{ij1}=A_{ij}`, null)
heads(R`T_{::1}=A`, null)
heads(R`u_{xy}=0`, null)
heads(R`a_n=2n`, null)

console.log('tensorLatex ok')
