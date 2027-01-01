// 成分を決めていないテンソル・形式の公式の、画面での読み（core は core/tests/any_tensor.rs）:
// 番号をまたぐ反対称化（indexBrackets.ts）・\nabla^\mu と T'_{ij} の変換・上の行の条件の受け渡し（views/tensorPremises.ts）
import { gatherBrackets } from './indexBrackets.ts'
import { latexToSetText, latexToText } from './latex.ts'
import { isPremiseRow, premiseRowsFor } from './views/premiseRows.ts'
import { isTensorPremise } from './views/tensorPremises.ts'

const R = String.raw
const same = (got: unknown, want: unknown, what: string) => {
  if (got !== want) throw new Error(`${what}: ${String(got)} → ${String(want)}`)
}

for (const [latex, want] of [
  [R`\partial_{[i}F_{jk]}=0`, R`\left(\partial_{i}F_{jk}\right)_{[ijk]}=0`],
  [R`\nabla_{[\mu}R_{\nu\rho]\sigma\tau}=0`, R`\left(\nabla_{\mu}R_{\nu \rho \sigma \tau}\right)_{[\mu \nu \rho]}=0`],
  [R`\nabla_{[i}\nabla_{j]}f=0`, R`\left(\nabla_{i}\nabla_{j}\right)_{[ij]}f=0`],
  // 1 つの記号の中の括弧・区間はそのまま
  [R`T_{[ij]}=0`, R`T_{[ij]}=0`],
  [R`\chi_{[0,1]}(x)`, R`\chi_{[0,1]}(x)`],
  [R`\partial_{[0,2)}A`, R`\partial_{[0,2)}A`],
] as const) same(gatherBrackets(latex), want, latex)

for (const [latex, want] of [
  [R`\nabla^\mu G_{\mu\nu}=0`, '@backdiff(mu) G_(mu nu)=0'],
  [R`\nabla_\lambda R_{\mu\nu}=0`, '@bdiff({lambda}) R_(mu nu)=0'],
  [R`\nabla_{[X,Y]}Z`, '@bdiff([X,Y]) Z'],
  [R`\nabla_{fX+gY}Z`, '@bdiff(fX+gY) Z'],
  [R`T'_{ij}=R_{ik}R_{jl}T_{kl}`, "T'_(ij)=R_(ik)R_(jl)T_(kl)"],
  [R`p_\mu=mu_\mu`, '{p_mu} =m {u_mu}'],
  // 今までの読み
  [R`\nabla_xf`, '@bdiff(x) f'],
  [R`\nabla^2f`, '@lap f'],
] as const) {
  same(latexToText(latex).trim(), want, latex)
  same(latexToSetText(latex).trim(), want, latex)
}

const given = (rows: string[], values: string[] = []) => premiseRowsFor(rows.map((r) => latexToText(r)), rows.length - 1, new Set(values)).join(',')
for (const [rows, want] of [
  [[R`S_{ij}=S_{ji}`, R`A_{ij}=-A_{ji}`, R`S_{ij}A_{ij}=0`], '0,1'],
  [[R`\sigma_{ij}=\lambda\varepsilon_{kk}\delta_{ij}+2\mu\varepsilon_{ij}`, R`\sigma_{kk}=(3\lambda+2\mu)\varepsilon_{kk}`], '0'],
  [[R`F=dA`, R`dF=0`], '0'],
  [[R`F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu`, R`F_{\mu\nu}=-F_{\nu\mu}`], '0'],
  [[R`R_{ik}R_{jk}=\delta_{ij}`, R`B_{ij}=R_{ik}R_{jl}A_{kl}`, R`B_{ii}=A_{ii}`], '0,1'],
  [[R`R^{\mathsf T}R=I`, R`B=RAR^{\mathsf T}`, R`\operatorname{tr}B=\operatorname{tr}A`], '0,1'],
  [[R`d\omega=0`, R`\mathcal{L}_X\omega=d(\iota_X\omega)`], '0'],
  [[R`r=\sqrt{x_kx_k}`, R`\partial_ir=\frac{x_i}{r}`], '0'],
  [[R`r^2=x_kx_k`, R`\partial_i\partial_i\frac{1}{r}=0`], '0'],
  [[R`\alpha\in\Omega^1(M)`, R`\beta\in\Omega^1(M)`, R`\alpha\wedge\beta=-\beta\wedge\alpha`], '0,1'],
  [[R`p_\mu=mu_\mu`, R`u_\mu u^\mu=-1`, R`p_\mu p^\mu=-m^2`], '0,1'],
  // 極座標の行・円の行は、距離を決める行でない
  [[R`r^2=4`, R`\partial_ir=\frac{x_i}{r}`], ''],
  // 名前でつながらない行・集合の行は渡さない
  [[R`S_{ij}=S_{ji}`, R`T_{ij}=T_{(ij)}+T_{[ij]}`], ''],
  [[R`A=\{1,2\}`, R`A_{ij}B_{ji}=B_{ij}A_{ji}`], ''],
] as [string[], string][]) same(given(rows), want, rows.join(' ; '))
same(isPremiseRow(latexToText(R`S_{ij}=S_{ji}`)), true, 'S_{ij}=S_{ji}')
same(isTensorPremise(latexToText(R`a_n=2^n`)), false, 'a_n=2^n')

console.log('tensorPremises: ok')
