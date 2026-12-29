// 縮約の順とテンソルネットワークの図（core/tests/tensor_networks.rs）の行: 入力欄の LaTeX を、計算エンジンの文に
import { latexToSetText, latexToText } from './latex.ts'

const wrong: string[] = []
let cases = 0
/** 保存した行・新しく打った行の、どちらの文も `want` */
const both = (latex: string, want: string) => {
  for (const [how, read] of [['保存した行', latexToText], ['打った行', latexToSetText]] as const) {
    cases++
    let got: string
    try {
      got = read(latex).trim().replace(/\s+/g, ' ')
    } catch (e) {
      got = `誤り: ${(e as Error).message}`
    }
    if (got !== want) wrong.push(`${latex}（${how}）\n    ${got}\n    は ${want} のはず`)
  }
}

both(String.raw`\operatorname{contractionorder}\left(A,B,C\right)`, '{contractionorder} (A,B,C)')
both(String.raw`\operatorname{network}\left(\left(AB\right)C\right)`, '{network} ((AB)C)')
both(String.raw`\operatorname{network}\left(\sum_{j,k}A_{ij}B_{jk}C_{kl}\right)`, '{network} ( @sumset((j,k); ⊤) A_(ij)B_(jk)C_(kl))')
both(String.raw`\operatorname{network}\left(\operatorname{tr}\left(ABC\right)\right)`, '{network} ( @tr (ABC))')
both(String.raw`A\in\mathbb{R}^{50\times3}`, 'A∈ℝ^(50×3)')

// 続けて書いた番号・ギリシャ文字の番号・数字の添字の付いた番号
both(String.raw`\sum_{ijk}A_{ij}B_{jk}C_{ki}`, '@sumset((i,j,k); ⊤) A_(ij)B_(jk)C_(ki)')
both(String.raw`\sum_{i,j,k}A_{ij}B_{jk}C_{ki}`, '@sumset((i,j,k); ⊤) A_(ij)B_(jk)C_(ki)')
both(String.raw`\sum_{\alpha,\beta}A_{i\alpha}B_{\alpha\beta}C_{\beta l}`, '@sumset(({alpha},{beta}); ⊤) A_(i {alpha})B_({alpha} {beta})C_({beta} l)')
both(String.raw`\operatorname{network}(\sum_{a,b,c}A_{ia}R_{ab}(R^{-1})_{bc}B_{ck})`, '{network} ( @sumset((a,b,c); ⊤) A_(ia)R_(ab) @falling(R^(-1),bc) B_(ck))')
both(String.raw`\operatorname{network}(D_{li}=\sum_{j}A_{ij}B_{jl})`, '{network} (D_(li)= @sumset(j; ⊤) A_(ij)B_(jl))')
both(String.raw`\sum_{\mu\nu}A_{\mu\nu}B_{\nu\mu}`, '@sumset(({mu},{nu}); ⊤) A_(mu nu)B_(nu mu)')
both(String.raw`\sum_{\alpha}A_{i\alpha}B_{\alpha j}`, '@sumset({alpha}; ⊤) A_(i {alpha})B_({alpha} j)')
both(String.raw`\sum_{\alpha=1}^{2}A_{i\alpha}B_{\alpha j}`, '@sum({alpha},1,2) A_(i {alpha})B_({alpha} j)')
both(String.raw`\sum_{i_1,i_2}A_{i_1i_2}B_{i_2i_1}`, '@sumset((i_1,i_2); ⊤) A_(i_1i_2)B_(i_2i_1)')
// 同じ字を 2 度・数だけの下付きは、番号の並びではない
both(String.raw`\sum_{ii}A_{ii}`, '誤り: Σ の下に、n ∈ S や 1 ≤ n ≤ 10 のように添字を書いてください')
both(String.raw`\sum_{12}A_{ij}`, '誤り: Σ の下に、n ∈ S や 1 ≤ n ≤ 10 のように添字を書いてください')
// 前から読めた形はそのまま
both(String.raw`\sum_{p}\frac{1}{p^2}`, '@sumset(p; ⊤) ((1)/(p^(2)))')
both(String.raw`\sum_{j,k=1}^{2}A_{jk}`, '@sum(j,1,2) @sum(k,1,2) A_(jk)')

if (wrong.length > 0) throw new Error(`${wrong.length} 件違う:\n${wrong.join('\n')}`)
console.log(`latexNetworks.test: ${cases} 件`)
