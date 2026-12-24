// 代数の行・添字の演算・妥当と帰結（文書 32 の BA2）の LaTeX が、計算エンジンの文（core/tests/bool_algebra.rs の式）になる。
// 保存した行（latexToText）と新しく打った行（latexToSetText）は、同じ文。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'
import { viewDefinitionName } from './views/viewNames.ts'

let failures = 0
const clean = (f: (s: string) => string, latex: string) => {
  try {
    return f(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}
/** 文と、行の名前（定義の行でなければ null） */
function check(latex: string, want: string, name: string | null = null) {
  for (const [what, got, right] of [
    ['保存した行', clean(latexToText, latex), want],
    ['新しい行', clean(latexToSetText, latex), want],
    ['行の名前', want.startsWith('誤り') ? null : viewDefinitionName(latexToText(latex)), name],
  ]) {
    if (got === right) continue
    failures++
    console.log(`NG  ${latex}（${what}）\n    結果: ${got}\n    期待: ${right}`)
  }
}
const raw = String.raw

// 組の行。波括弧は、保存した行でも 1 要素でも集合
check(raw`B=\left(\{0,1\},\land,\lor,\lnot,0,1\right)`, 'B=(⦃0,1⦄,∧,∨,¬,0,1)', 'B')
check(raw`K=\left(\left\{0,\frac12,1\right\},\min,\max,x\mapsto1-x,0,1;\{1\}\right)`, 'K=(⦃0,((1)/(2)),1⦄,min,max,x↦1-x,0,1;⦃1⦄)', 'K')
check(raw`K_1=(D,\gcd,\operatorname{lcm},x\mapsto\frac{30}x,1,30)`, 'K_1=(D,gcd,lcm,x↦((30)/(x)),1,30)', 'K1')
check(raw`L=\left([0,1],\min,\max,x\mapsto1-x,0,1\right)`, 'L=([0,1],min,max,x↦1-x,0,1)', 'L')
check(raw`P=(\mathcal P(\{1,2,3\}),\cap,\cup,{}^c,\varnothing,\{1,2,3\})`, 'P=({cal_P}(⦃1,2,3⦄),∩,∪,()^(c),∅,⦃1,2,3⦄)', 'P')
check(raw`M=(\{0,u,1\},T,S,N,0,1)`, 'M=(⦃0,u,1⦄,T,S,N,0,1)', 'M')
check(raw`G=(\{0,1,2\},(a,b)\mapsto\operatorname{mod}(a+b,3))`, 'G=(⦃0,1,2⦄,(a,b)↦mod(a+b,3))', 'G')
// 妥当・帰結・値
check(raw`K\models x\lor\lnot x=1`, 'K⊨x∨¬x=1')
check(raw`x,\ \lnot x\lor y\models_K y`, 'x,¬x∨y⊨_(K)y')
check(raw`K\nvDash x`, 'K⊭x')
check(raw`[\![x\lor\lnot x]\!]_K`, '@class([x∨¬x],K)')
check(raw`\left[\!\left[x\lor\lnot x\right]\!\right]_{K}`, '@class([x∨¬x],K)')
check(raw`\llbracket x\lor\lnot x\rrbracket_K`, '@class([x∨¬x],K)')
// 添字の演算
check(raw`6\land_K10`, '6∧_(K)10')
check(raw`\lnot_K6\lor_{K}10`, '¬_(K)6∨_(K)10')
check(raw`2\le_K6`, '2<=_(K)6')
check(raw`6\geq_{K_1}2`, '6>=_(K_1)2')
check(raw`6\Rightarrow_K10=10`, '6⇒_(K)10=10')
check(raw`x\lor_K\lnot_Kx=1_K`, 'x∨_(K)¬_(K)x=1_(K)')
check(raw`\{x\in K\mid x\le_K6\}`, '⦃x∣(x∈K)∧(x<=_(K)6)⦄')
check(raw`\{1\}\land_P\{2,3\}`, '⦃1⦄∧_(P)⦃2,3⦄')
check(raw`0.8\Rightarrow_T0.3`, '0.8⇒_(T)0.3')
check(raw`R\circ_{\max,\min}S`, 'R∘_(max,min)S')
// 演算の行
check(raw`x\land_Dy=\gcd(x,y)`, 'x∧_(D)y=gcd(x,y)', 'D∧')
check(raw`\lnot_Dx=\frac{30}{x}`, '¬_(D)x=((30)/(x))', 'D¬')
check(raw`(a,b)\land_M(c,d)=(\min(a,c),\max(b,d))`, '(a,b)∧_(M)(c,d)=(min(a,c),max(b,d))', 'M∧')
check(raw`x\star y=\max(0,x+y-1)`, 'x⋆y=max(0,x+y-1)', '⋆')
check(raw`x\sqcap y=\gcd(x,y)`, 'x⊓y=gcd(x,y)', '⊓')
// 見出しつきの演算表
check(raw`T=\begin{array}{c|cc}\land&0&u\\\hline0&0&0\\u&0&u\end{array}`, 'T=@optable(0,u;0,0,0;u,0,u)', 'T')
check(raw`T=\begin{pmatrix}\land&0&u\\0&0&0\\u&0&u\end{pmatrix}`, 'T=@optable(0,u;0,0,0;u,0,u)', 'T')
check(raw`N=\begin{array}{c|cc}x&0&1\\\hline\lnot x&1&0\end{array}`, 'N=@optable(0,1;¬x,1,0)', 'N')
check(raw`T=\begin{array}{cc}0&1\\1&0\end{array}`, '誤り: array は、見出しを | で分けた演算表だけ使えます（例: {c|cc}。ふつうの行列は pmatrix）')
check(raw`x\lor_{}y`, '誤り: 記号の添字には、代数の名前を書いてください（例: x ∧_K y）')
// 今までの読みのまま
check(raw`P=(1,2)`, 'P=(1,2)')
check(raw`A=\begin{pmatrix}0&1\\1&0\end{pmatrix}`, 'A=⟦0,1;1,0⟧')
check(raw`x\land y=1`, 'x∧y=1')
check(raw`[a]_{\sim}`, '@class(a,∼)')
check(raw`w_2=1`, 'w_2=1')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexAlgebra: すべて成功')
