// 写像・変分・楕円関数の公式の行に渡す前提の行（lawPremises.ts）と、その行の文への変換。計算の答えは core/tests/fields_curves_topology.rs。
// 実行: npm test -- lawPremises
import { latexToSetText } from './latex.ts'
import { lawPremisesFor } from './views/lawPremises.ts'
import { isPremiseRow, premiseRowsFor } from './views/premiseRows.ts'

const R = String.raw
const bare = (s: string) => s.replace(/\s+/g, '')
function check(what: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw Error(`${what}: ${JSON.stringify(got)} は ${JSON.stringify(want)} でない`)
}

// 引数を括弧で囲まないヤコビの楕円関数 dn（微分記号 d n ではない）
check('dn u', bare(latexToSetText(R`\frac{d}{du}\operatorname{dn}u=-k^2\operatorname{sn}u\operatorname{cn}u`)), '@diff(u)jacobiDNu=-k^(2)jacobiSNujacobiCNu')
check('dn の積', bare(latexToSetText(R`\operatorname{sn}'u=\operatorname{cn}u\operatorname{dn}u`)), "jacobiSN'u=jacobiCNujacobiDNu")
check('∫ の dn は微分記号', bare(latexToSetText(R`\int_0^1n^2\,\mathrm{d}n`)).startsWith('@int(n,0,1)'), true)

// 次元が文字の実射影空間
check('RP^n', bare(latexToSetText(R`\pi_1(\mathbb{RP}^n)\cong\mathbb{Z}/2\mathbb{Z}`)).includes('ℝP^(n)'), true)
check('RP^2 は今までどおり', bare(latexToSetText(R`\chi(\mathbb{RP}^2)=1`)).includes('S^(2)/(x∼-x)'), true)

/** LaTeX の行の並びの、終わりの行に渡す行の番号 */
const given = (...latex: string[]) => {
  const rows = latex.map((l) => latexToSetText(l))
  return lawPremisesFor(rows, rows.length - 1)
}
const J = R`J[y]=\int_0^1y'^2\,dx`
const first = R`\left.\frac{d}{d\varepsilon}J[y+\varepsilon\eta]\right|_{\varepsilon=0}=-2\int_0^1y''\eta\,dx`

check('不動点', given(R`f:[0,1]\to[0,1]\text{ は連続}`, R`\exists x\in[0,1],\ f(x)=x`), [0])
check('ほかの写像は渡さない', given(R`g:[0,1]\to[0,1]\text{ は連続}`, R`\exists x\in[0,1],\ f(x)=x`), [])
check('中間値の定理', given(R`f:[0,2]\to\mathbb{R}\text{ は連続}`, R`f(0)=-3`, R`f(2)=5`, R`\exists x\in[0,2],\ f(x)=1`), [0, 1, 2])
check('写像度', given(R`f:S^3\to S^3,\ f(x)=-x`, R`\deg f=1`), [0])
check('変分の端の条件', given(J, R`\eta(0)=\eta(1)=0`, first), [0, 1])
check('曲線の行', given(J, R`y=3x+1`, R`\frac{\delta J}{\delta y}=0`), [0, 1])
check('曲線だけの一覧には渡さない', given(R`y=3x+1`, R`\frac{dy}{dx}=3`), [])
check('被積分関数', given(R`F=F(y,y')`, R`\frac{\partial F}{\partial y'}=0`), [0])
check('℘ の曲線', given(R`x=\wp(z)`, R`y=\wp'(z)`, R`y^2=4x^3-g_2x-g_3`), [0, 1])

check('ヤコビの楕円関数に名前', given(R`y=\operatorname{sn}u`, R`\left(\frac{dy}{du}\right)^2=(1-y^2)(1-k^2y^2)`), [0])
check('数体の名前', given(R`K=\mathbb{Q}(\zeta_5)`, R`\operatorname{Tr}_{K/\mathbb{Q}}(\zeta_5)=-1`), [0])
check('判別式の K', given(R`K=\mathbb{Q}(\zeta_5)`, R`d_K=125`), [0])
check('数体の θ（極座標の曲線とも読める行）', given(R`\theta=\sqrt[3]{2}`, R`K=\mathbb{Q}(\theta)`, R`[K:\mathbb{Q}]=3`), [0, 1])
check('体の行が無ければ θ は渡さない', given(R`\theta=\sqrt{2}`, R`\theta=x`), [])
check('ガロア群の名前', given(R`K=\mathbb{Q}(\zeta_5)`, R`G=\operatorname{Gal}(K/\mathbb{Q})`, R`|G|=4`), [0, 1])
check('ラグランジアンの T と V', given(R`T=\frac12m\dot{q}^2`, R`V=\frac12kq^2`, R`L=T-V`, R`\frac{\partial L}{\partial\dot{q}}=m\dot{q}`), [0, 1, 2])

// 下にある行は渡さない
const rows = [R`\exists x\in[0,1],\ f(x)=x`, R`f:[0,1]\to[0,1]\text{ は連続}`].map((l) => latexToSetText(l))
check('下の行', premiseRowsFor(rows, 0, new Set()), [])
check('前提になりうる行', isPremiseRow(rows[1]), true)
console.log('lawPremises ok')
