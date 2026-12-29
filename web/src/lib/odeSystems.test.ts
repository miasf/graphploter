// 別々の行に書いた連立の微分方程式（odeSystems.ts）。実行: npm test -- odeSystems
import { latexToText } from './latex.ts'
import { givenConditions, solutionUses } from './odeConditions.ts'
import { odeTakenNames, odeSystems } from './odeSystems.ts'

const raw = String.raw
let failed = 0
function check(what: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.log(`× ${what}\n  結果: ${JSON.stringify(got)}\n  期待: ${JSON.stringify(want)}`)
}
const rows = (l: string[]) => l.map((latex, id) => ({ id, latex }))
const systems = (l: string[]) => odeSystems(rows(l), odeTakenNames(l)).map((s) => [s.owner, s.members, s.states.join()])

check('2 行の連立', systems([raw`\dot x=v`, raw`\dot v=-x`]), [[0, [1], 'x,v']])
check('間に別の行・条件', systems([raw`\dot x=v`, 'x(0)=1', 'y=x^2', raw`\dot v=-x`]), [[0, [3], 'x,v']])
check('ギリシャ文字と dx/dt', systems([raw`\frac{d\theta}{dt}=\omega`, raw`\frac{d\omega}{dt}=-\sin\theta`]), [[0, [1], 'theta,omega']])
check('並べた文字 SI', systems(["S'=-SI", "I'=SI-I", "R'=I"]), [[0, [1, 2], 'S,I,R']])
check('座標どうし', systems(["x'=y", "y'=-x"]), [[0, [1], 'x,y']])
check('2 階の式', systems([raw`\ddot x=-y`, raw`\dot y=x`]), [[0, [1], "x,x',y"]])
check('場合分けの括弧の 1 行', systems([raw`\begin{cases}\dot q=p\\\dot p=-\sin q\end{cases}`]), [[0, [], 'q,p']])
check('運動量 p_x', systems([raw`\dot x=p_x`, raw`\dot p_x=-x`]), [[0, [1], 'x,p_x']])
check('運動量 p_θ', systems([raw`\dot\theta=p_{\theta}`, raw`\dot p_{\theta}=-\sin\theta`]), [[0, [1], 'theta,p_theta']])
check('速度の成分', systems([raw`\dot v_x=-v_y`, raw`\dot v_y=v_x`]), [[0, [1], 'v_x,v_y']])
check(
  '運動量の条件',
  [...givenConditions([raw`\dot x=p_x`, raw`\dot p_x=-x`, 'x(0)=1', 'p_x(0)=0'].map((latex, id) => ({ id, latex })), new Set())].map(([id, g]) => [id, g.rows]),
  [[0, [1, 2, 3]]],
)
check('番号の付いた式は、ここではまとめない', systems([raw`\dot x_i=y_i`, raw`\dot y_i=-x_i`]), [])
// まとめない
check('関係の無い 2 行', systems(["y'=y", "u'=2u"]), [])
check("y'=x-y の x は独立変数", systems(["x'=-x", "y'=x-y"]), [])
check('時間の微分なら x も状態', systems([raw`\dot x=-x`, raw`\dot y=x-y`]), [[0, [1], 'x,y']])
check('関数の等式', systems([raw`f(x)=\sin x`, raw`g(x)=\cos x`, "f'=g", "g'=-f"]), [])
check('スライダーの文字', systems(['v=3', raw`\dot x=v`]), [])
check('同じ文字の式が 2 つ', systems([raw`\dot x=v`, raw`\dot v=-x`, raw`\dot v=-2x`]), [[0, [1], 'x,v']])

// 条件と、解の値
const list = rows([raw`\dot x=v`, raw`\dot v=-x`, 'x(0)=1', 'v(0)=0', 'x(1)', 'x(1)=2'])
const given = givenConditions(list)
check('条件も同じ行へ', given.get(0), { latex: raw`\dot v=-x,\ x(0)=1,\ v(0)=0`, rows: [1, 2, 3] })
check('そろった後の行は値', solutionUses(list, given).get(4), raw`\dot x=v,\ \dot v=-x,\ x(0)=1,\ v(0)=0`)
check('そろった後の等式は主張', solutionUses(list, given).get(5), raw`\dot x=v,\ \dot v=-x,\ x(0)=1,\ v(0)=0`)
const greek = givenConditions(rows([raw`\dot\theta=\omega`, raw`\dot\omega=-\theta`, raw`\theta(0)=1`, raw`\omega(0)=0`]))
check('ギリシャ文字の条件', greek.get(0)?.rows, [1, 2, 3])
const one = givenConditions(rows([raw`\begin{cases}\dot q=p\\\dot p=-q\end{cases}`, 'q(0)=1']))
check('1 行の連立の条件', one.get(0), { latex: 'q(0)=1', rows: [1] })
check('方程式が無ければ付かない', givenConditions(rows(['x(0)=1'])).size, 0)

// 波括弧で写すギリシャ文字の微分（前は分数の割り算のままだった）
const text = (l: string) => latexToText(l).replace(/\s+/g, '')
check('dω/dt', text(raw`\frac{d\omega}{dt}=1`), '@diff(t){omega}=1')
check('d²α/dt²', text(raw`\frac{d^2\alpha}{dt^2}=1`), '@diff(t,2){alpha}=1')
check('∂E/∂β', text(raw`\frac{\partial E}{\partial\beta}`), '@diff({beta})E')
check('d/dβ', text(raw`\frac{d}{d\beta}\beta^2`), '@diff({beta}){beta}^(2)')
check('測度の密度 dν/dλ はそのまま', text(raw`\frac{d\nu}{d\lambda}`), '@rnd(nu,{lambda})')

if (failed > 0) throw new Error(`odeSystems.ts: ${failed} 件が期待と違う`)
console.log('odeSystems.ts: すべて成功')
