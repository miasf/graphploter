// 引数の無い定義の行（行列・ベクトルなど）の見分け（#384）。実行: npm test
import { latexToText } from './latex.ts'
import { dependentParamNames, letterValueName, mayDefineName, valueDefinitionNames } from './valueDefs.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const names = (rows: string[], defined: string[] = []) => valueDefinitionNames(rows.map((r) => latexToText(r)), defined)

const A = raw`A=\begin{pmatrix}1&1\\0&1\end{pmatrix}`
const B = raw`B=\begin{pmatrix}2&0\\0&1\end{pmatrix}`

check('行列', names([A, raw`\vec x^TA\vec x=1`, raw`A(\cos t,\sin t)`]), ['A', null, null])
check('添字・書体の名前', names([raw`A_1=\begin{pmatrix}1&1\\0&1\end{pmatrix}`, raw`\mathcal{M}=\begin{bmatrix}1&0\\0&2\end{bmatrix}`]), ['A1', 'cal_M'])
check('ベクトル', names([raw`\vec{b}=\left(1,2,4\right)`, raw`c=2(1,0)`]), ['vec_b', 'c'])
check('成分がスライダーの行列', names([raw`R=\begin{pmatrix}\cos a&-\sin a\\\sin a&\cos a\end{pmatrix}`, 'a=1']), ['R', null])
// 波括弧の付かないギリシャ文字の名前と、テンソル積の和（隠した行は、形だけで定義と見分ける）
const M2 = raw`\begin{pmatrix}1&0\\0&2\end{pmatrix}`
check('応力・状態の名前', names([raw`\sigma=${M2}`, raw`\psi=\cos a\,e_1\otimes e_1+\sin a\,e_2\otimes e_2`, raw`\rho=${M2}`, raw`\tau=2\sigma`, raw`\phi=e_1\otimes e_2`]), ['sigma', 'psi', 'rho', 'tau', 'phi'])
check('角度・数の名前', names([raw`\rho=2\cos\theta`, raw`\theta=1`, raw`\phi=\frac{\pi}{4}`, raw`\sigma=2`]), [null, null, null, null])
// 行列の名前を使う式（使う行が上にあっても）
check('行列の積・逆行列', names([raw`P=X(X^TX)^{-1}X^T`, 'C=AB', A, B, raw`X=\begin{pmatrix}1&0\\1&1\\1&2\end{pmatrix}`, 'D=C^{-1}']), ['P', 'C', 'A', 'B', 'X', 'D'])
check('関数の合成', names([raw`h=f\circ g`, 'k=2h'], ['f', 'g']), ['h', 'k'])

// 微分した写像に付けた名前（点での微分は行列、点の無い形は関数）
const F = raw`F(x,y)=\left(x^2-y,xy\right)`
const G = raw`G(u,v)=\left(u+v,uv\right)`
const derived = (row: string, above: string[] = [], functions = ['F', 'G', 'f']) => names([F, G, 'f(x)=x^3', ...above, row], functions).at(-1)
for (const row of ['L=DF(1,2)', "L=F'(1,2)", 'L=dF_{(1,2)}', 'L=dF_p', 'L=J_F(1,2)', raw`L=D(G\circ F)(1,2)`, raw`L=DG(F(1,2))\circ DF(1,2)`, 'L=DF', "L=f'"]) check(row, derived(row), 'L')
check('D が行列のとき', derived('L=DF(1,2)', ['D=3']), null)

// 行列の括弧の無い定義（文書 37 の LN1）。同じ名前を数で決めてあれば、そちら
check('単位行列・行列単位・1 のベクトル', names(['J=E_{21}-E_{12}', 'C=I_2+kE_{12}', raw`Z=O_{2\times3}`, raw`N=\frac{\mathbf 1\mathbf 1^{\mathsf T}}{3}`, 'D=JC']), ['J', 'C', 'Z', 'N', 'D'])
check('スライダー E_12 があるとき', valueDefinitionNames(['q=2E_12', 'c=I_3'].map((r) => latexToText(r)), [], ['E12', 'I3']), [null, null])
check('電流・特殊関数', names(['V=I_1R', 'c=I_2(1)', 'E=5', 'q=E_{12}']), [null, null, null, null])

// 定義でないもの: 方程式・パラメータ・関数の呼び出しだけの式・座標と媒介変数の名前・1 行に 2 つ以上の式
check(
  '定義でない行',
  names(['y=x^2', 'a=2b', 'c=f(2)', raw`d=\max(1,2)`, 'R=x^2+y^2', 'x=(1,2)', 't=(1,2)', 'a=1,b=2', raw`(x,y)=(1,2)`, 'AB=C', raw`m=\sin 2`], ['f']),
  Array(11).fill(null),
)
check('変換できない行', valueDefinitionNames([null, latexToText(A)], []), [null, 'A'])
check('自分だけを使う行', names(['a=2a']), [null])

// 環を書いて決めた元（隠した行でも、下の行が使える）
check('四元数の元', names([raw`q=e^{\frac{s}{2}\mathbf n}\in\mathbb{H}`, raw`p=1+2i\text{ in }\mathbb{H}`, 'r=qp', raw`s\in\mathbb{H}`, raw`qp=pq\text{ in }\mathbb{H}`]), ['q', 'p', 'r', null, null])

// 剰余環の元 θ=[x]
check('剰余環の元', names([raw`K=\mathbb F_2[x]/(x^3+x+1)`, raw`\theta=[x]`]), [null, 'theta'])
check('角 θ', names([raw`\theta=\frac\pi3`, raw`\theta=x`]), [null, null])

// ほかのスライダーから値の決まる行（隠した行も計算する）
const dependent = (rows: string[], known: string[]) => dependentParamNames(rows.map((r) => latexToText(r)), known)
check('スライダーを使う値', dependent(['q=a+1', 'c=2q', raw`k=\sqrt{1+a^2}\sin(2a)`], ['a']), ['q', 'c', 'k'])
check('下の行を使う値', dependent(['c=2q', 'q=a+1'], ['a']), ['c', 'q'])
check('添字・定数', dependent([raw`r_1=e^{a}+\pi`, raw`q=\pi a`], ['a']), ['r1', 'q'])
check('スライダーでない行', dependent(['q=x+a', 'q=b+a', 'y=a', 'q=a+q', 'q=2', 'c=d', 'd=c', 'q>a'], ['a']), Array(8).fill(null))

// 媒介変数と同じ字のベクトル（隠した行でも、下の行が使える）
const vectors = (rows: string[]) => valueDefinitionNames(rows.map((r) => latexToText(r)), [])
check('u・v・w のベクトル', vectors([raw`u=\frac1{\sqrt3}(1,1,1)^\top`, raw`H=I_3-2uu^\top`, 'v=(1,2)', 'w=(a,1)']), ['u', 'H', 'v', 'w'])
check('曲線・図の行は定義でない', vectors([raw`u=(\cos t,\sin t)`, 'v=(x,1)', 'x=(1,2)', 'u=v+1']), Array(4).fill(null))

// 計算エンジンの文で波括弧の付かないギリシャ文字（σ・ψ・ρ など）
const GREEK = ['theta', 'varphi', 'rho', 'sigma', 'tau', 'mu', 'nu', 'psi', 'alpha', 'omega']
for (const g of GREEK) {
  const own = g === 'varphi' ? 'phi' : g
  check(`行列 ${g}`, vectors(['\\' + g + raw`=\begin{pmatrix}1&2\\0&4\end{pmatrix}`, 'B=2\\' + g]), [own, 'B'])
  check(`ベクトル ${g}`, vectors([`\\${g}=(1,2)`, `C=\\${g}+(1,1)`]), [own, 'C'])
  check(`数の ${g} は定義でない`, vectors(['\\' + g + raw`=\frac12`, 'B=2\\' + g]), [null, null])
}
check('番号の付いたギリシャ文字', vectors([raw`\sigma_1=\begin{pmatrix}0&1\\1&0\end{pmatrix}`, raw`\alpha_2=(1,2)`, raw`M=2\sigma_1`, raw`b=3\alpha_2`, raw`c=3\alpha_3`]), ['sigma1', 'alpha2', 'M', 'b', null])
// 標準基底だけで書いた行
check('標準基底', vectors(['v=e_1+e_2', 'w=ae_1', raw`M=e_1\otimes e_2`, raw`\psi=\cos(a)e_1\otimes e_1+\sin(a)e_2\otimes e_2`, raw`\sigma=e_{12}`, 'b=2v']), ['v', 'w', 'M', 'psi', 'sigma', 'b'])
check('スライダー e_1 の倍', dependent(['w=2e_1'], ['e1']), [null])
check('e_1 がスライダー', valueDefinitionNames(['q=2e_1', 'p=e^2', 'r=2e_n'].map((r) => latexToText(r)), [], ['e1']), [null, null, null])
// 四元数の単位を使っているシート
const units = (rows: string[]) => valueDefinitionNames(rows.map((r) => latexToText(r)), [], [], true)
check('四元数の定義', units(['p=1+2i+3j', raw`\alpha=2-k`, 's=2', raw`r=p\alpha`]), ['p', 'alpha', null, 'r'])
check('単位と読んでいないとき', vectors(['p=1+2i', 'q=2-k']), [null, null])
check('定義かもしれない行', ['p=1+2i+3j', raw`X\sim B(4,\frac13)`, raw`\mu(n)=2n`, 'I=e_1x', raw`\sigma=u+1`, "U'(t)=AU(t)", "y''+y=0"].map((r) => mayDefineName(latexToText(r))), Array(7).fill(true))
check('定義でない行', ['y=x^2', 'x^2+y^2=1', 'z=xy', 'x=3', 'a<2', raw`2p=3`].map((r) => mayDefineName(latexToText(r))), Array(6).fill(false))
check('角を使う曲線', vectors([raw`\rho=(\cos\theta,1)`, raw`\theta=(x,1)`]), [null, null])
check('スライダーを使う μ', dependent([raw`\mu=2a`, raw`\sigma=\mu+1`], ['a']), ['mu', 'sigma'])

// 座標と同じ字の名前に付けた数
const letter = (rows: string[], dims = 3) => rows.map((r) => letterValueName(latexToText(r), dims))
check('数を付けた z・w', letter(['z=3+4i', raw`w=\frac12`, 'w=t^2', raw`w=\exp(2i)`]), ['z', 'w', 'w', 'w'])
check('図の行', letter(['z=3', 'z=x+iy', 'w=z^2', 'w=(1,2)', 'z=x^2+y^2', 'w+1=2', 'y=2i']), Array(7).fill(null))
check('w と一緒の z', ['z=t^2', 'z=x^2', 'z=x+iy', 'y=t'].map((r) => letterValueName(latexToText(r), 3, true)), ['z', null, null, null])
check('4 次元の w', letter(['w=2', 'z=2i'], 4), [null, 'z'])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('valueDefs.ts: すべて成功')
