// 共変微分・リー微分・形式の内積の書き方が、計算エンジンの文になるか（読むのは core/src/derivatives/covariant.rs・notations.rs）。実行: npm test
import { latexToText } from './latex.ts'
import { autoCoord } from './coords.ts'

const failures: string[] = []
const text = (latex: string) => latexToText(latex).replace(/\s+/g, ' ').trim()
const eq = (latex: string, want: string) => {
  let got: string
  try {
    got = text(latex)
  } catch (e) {
    got = `誤り: ${(e as Error).message}`
  }
  if (got !== want) failures.push(`${latex}: ${got}（正しくは ${want}）`)
}
const refused = (latex: string) => {
  let got: string
  try {
    got = text(latex)
  } catch {
    return
  }
  failures.push(`${latex}: 断るはずが ${got}`)
}

// 上下の添字の間の空の { } は、並びをずらすだけ。空の { } の無い下付きは、今までどおり断る
eq('\\Gamma^{r}{}_{\\theta\\theta}=-r', '{Gamma} ^(r)_(theta theta)=-r')
eq('R^{k}{}_{lij}=0', 'R^(k)_(lij)=0')
eq('{}_nC_k', 'nCr(n,k)')
refused('g(r,\\theta)_{22}')

// 曲線の速度に沿った ∇。ほかの下付きは、今までどおり
eq('\\nabla_{\\dot\\gamma}\\dot\\gamma=0', "@bdiff({gamma}') {gamma}'=0")
eq("\\nabla_{c'}c'=0", "@bdiff(c') c'=0")
eq('\\nabla_{x,h}f', '@bdiff(x,h) f')
refused('\\nabla_{2x}f')

// \pounds は 𝓛 の別の書体
eq('\\pounds_Xh=-y', '{scr_L}_(X)h=-y')

// 積分の中の ⟨da, β⟩ の d a は、積分の dx ではない
eq('\\int_{-1}^1\\int_{-1}^1\\langle da,\\beta\\rangle\\,dx\\,dy', '@int(y,-1,1)(@int(x,-1,1)(@dot(da,{beta})))')

// Γ・∇ の行の r・θ は、極座標の図の変数でない。r=1+cos θ は、今までどおり極座標
for (const latex of ['ds^2=dr^2+r^2d\\theta^2', '\\Gamma^r_{\\theta\\theta}=-r', '\\Gamma^{r}{}_{\\theta\\theta}=-r', '\\Gamma^1_{22}=-r', '\\nabla_XY=(r,\\theta)', '\\nabla_\\theta V=(r,0)', '\\lim_{r\\to0}\\frac{\\nu((1-r,1+r))}{2r}=3']) {
  if (autoCoord(latexToText(latex), false, new Set()) !== null) failures.push(`${latex}: 図の座標の行と読んだ`)
}
if (autoCoord(latexToText('r=1+\\cos\\theta'), true, new Set())?.kind !== 'polar') failures.push('r=1+cos θ: 極座標でない')

if (failures.length > 0) {
  console.error(failures.join('\n'))
  throw new Error(`covariantText: ${failures.length} 件失敗`)
}
console.log('covariantText.test.ts: すべて成功')
