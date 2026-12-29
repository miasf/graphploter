// 複素解析の行の読み方を決める行（views/complexRows.ts）と、リーマン球面・格子の上の和の変換
import { latexToText } from './latex.ts'
import { complexRowsFor, isComplexRow, unitPoints } from './views/complexRows.ts'

const R = String.raw
let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`✗ ${name}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
}
const tight = (s: string) => s.replace(/\s/g, '')
const given = (rows: string[]) => complexRowsFor(rows.map((r) => latexToText(r)), rows.length - 1)

// 展開の行は、係数を使う行にだけ
const f = R`f(z)=\frac{e^z}{z^3}`
const laurent = R`f(z)=\sum_{n=-\infty}^{\infty}c_n(z-a)^n`
check('係数の行に', given([f, laurent, 'c_{-1}']), [1])
check('番号の添字にも', given([f, laurent, 'c_2']), [1])
check('等式にも', given([f, laurent, R`c_{-1}=\frac{1}{2\pi i}\oint_{\lvert z\rvert=1}f(z)\,dz`]), [1])
check('ほかの文字には渡さない', given([f, laurent, 'b_2']), [])
check('円環の行も一緒に', given([f, R`1<\lvert z\rvert<2`, laurent, 'c_0']), [1, 2])
check('数列の定義は展開でない', given([R`a_n=\sum_{k=1}^n\frac1k`, 'a_3']), [])
// 正則の行は、決めていない関数の行に
check('調和共役', given([R`u=x^2-y^2`, R`u+iv\text{ が正則}`, 'v']), [1])
check('調和共役の値', given([R`u=x^2-y^2`, R`u+iv\text{ が正則}`, 'v(1,2)-v(0,0)']), [1])
check('コーシー・リーマン', given([R`u=x^2-y^2`, R`\frac{\partial u}{\partial x}=\frac{\partial v}{\partial y}`, R`\frac{\partial u}{\partial y}=-\frac{\partial v}{\partial x}`, 'v']), [1, 2])
check('関係の無い行には渡さない', given([R`u+iv\text{ が正則}`, 'x^2+y^2=1']), [])
check('f=u+iv の f の正則', given([R`u=x^2-y^2`, 'f=u+iv', R`f\text{ は正則}`, 'v']), [2])
// 複素数の微分方程式と条件は、値の行に
check('u(π)', given(["u'(t)=(1+i)u(t)", 'u(0)=2', R`u(\pi)`]), [0, 1])
check('y(π)', given(["y'=iy", 'y(0)=1', R`y(\pi)=-1`]), [0, 1])
check('条件だけ複素数', given(["y''=-y", 'y(0)=1', "y'(0)=i", R`y(\frac{\pi}{2})`]), [0, 1, 2])
check('実数の方程式は渡さない', given(["y'=-y", 'y(0)=1', 'y(1)']), [])
check('sin・π の i は虚数単位でない', given([R`u'=u\sin t+\pi`, 'u(0)=1', 'u(1)']), [])
// 文字の範囲は、円の上の積分に
check('半径の範囲', given([R`0<\varepsilon<1`, R`\oint_{\lvert z\rvert=\varepsilon}\frac{dz}{z(z-1)}`]), [0])
check('R > 2', given(['R>2', R`\oint_{\lvert z\rvert=R}\frac{dz}{z^2+1}`]), [0])
check('ほかの行には渡さない', given(['R>2', 'y=x^2']), [])
check('座標の不等式は、文字の範囲でない', isComplexRow(latexToText('x>2')), false)
// 確率微分方程式の初めの値は、方程式の行と、過程を使う行に
check('X(0)=1', [0, 2, 3].map((at) => complexRowsFor([R`dX=-2X\,dt+0.3\,dW`, 'X(0)=1', R`E[X(1)]`, 'y=x'].map(latexToText), at)), [[1], [1], []])
check('方程式が無ければ、ただの等式', given(['X(0)=1', 'X(1)']), [])
check('ふつうの曲線', isComplexRow(latexToText('y=x^2')), false)
// 特異点のほどき（core/src/views/singular）: 座標だけの等式を、同じ座標とほかの文字の等式に
check('x²+y²=ε', given(['x^2+y^2=0', R`x^2+y^2=\varepsilon`]), [0])
check('円錐', given(['x^2+y^2-z^2=0', 'x^2+y^2-z^2=q']), [0])
check('xy=a', given(['xy=0', 'xy=a']), [0])
check('座標が違えば渡さない', given(['x^2+y^2=0', 'x^2+y^2-z^2=a']), [])
check('グラフの行は渡さない', given(['y=x^2', 'y^2=x^3+a']), [])
check('文字の無い等式には渡さない', given(['x^2+y^2=0', 'x^2+y^2=1']), [])
check('陰関数の曲線', isComplexRow(latexToText('y^2=x^3')), true)
// 判別式の定義の式と、留数
check('Res(f, f′)', tight(latexToText(R`\operatorname{Res}(f,f')`)), "@resultant(f;f')")
check('留数の点', tight(latexToText(R`\operatorname{Res}(f,a)`)), '(@res(z,a)(f))')

// リーマン球面は、定義のまま ℂ ∪ {∞}
for (const s of [R`\widehat{\mathbb{C}}`, R`\hat{\mathbb C}`, R`\mathbb{C}_\infty`]) check(s, tight(latexToText(R`\infty\in${s}`)), '∞∈(ℂ∪⦃∞⦄)')
check('アクセントの文字はそのまま', tight(latexToText(R`\hat{x}`)), '{hat_x}')
// 格子の上の和
check('格子', tight(latexToText(R`\sum_{\omega\in\Lambda\setminus\{0\}}\frac{1}{\omega^4}`)), '@sumset({omega};{omega}∈{Lambda}∖⦃0⦄)((1)/({omega}^(4)))')
check('複素の行列式', tight(latexToText(R`\det_{\mathbb{C}}Df`)), "f'(z)")
check('実の行列式', tight(latexToText(R`\det_{\mathbb{R}}Df`)), '@detDf')

check('虚数の点での値', [unitPoints(["w'(t)=w(t)", 'w(0)=1', 'w(i)=e^(i)', 'f(i)=i^(2)']), unitPoints(['f(i)=i^(2)'])], [[2], []])

if (failed) throw Error(`${failed} 件落ちました`)
console.log('complexRows: 通りました')
