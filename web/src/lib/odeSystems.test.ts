// 別々の行に書いた連立の微分方程式（odeSystems.ts）。実行: npm test -- odeSystems
import { latexToText } from './latex.ts'
import { givenConditions, solutionUses } from './odeConditions.ts'
import { loneStates, odeTakenNames, odeSystems, plainStates, writtenStates } from './odeSystems.ts'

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

// x, y, z でない未知関数 1 つの行: 計算エンジンは y と読み替えて返すので、行に書いた名前で条件を探す
check('行に書いた名前', [raw`w^{\prime}(t)=\frac1{1+t}`, raw`P'\left(t\right)=2P\left(t\right)`, raw`\frac{dN}{dt}=N`, raw`\dot\theta=-\theta`, raw`u''=-u`, raw`f'(x)=2x,\ f(0)=1`, raw`x'=y,\ y'=-x`, 'w=2t', raw`f(x)=2x`].map(loneStates), [['w'], ['P'], ['N'], ['theta'], ['u', "u'"], ['f'], null, null, null])
const sliders = new Set(['k'])
check('文だけで分かる数の方程式', [raw`w^{\prime}(t)=\frac{1}{1+t}`, raw`\frac{dP}{dt}=kP\left(1-P\right)`, raw`u''=-\sin u`, "U'(t)=AU(t)", raw`u'(t)=\left(-\sin t,\cos t\right)`, "f'=g"].map((l) => plainStates(l, sliders)), [['w'], ['P'], ['u', "u'"], null, null, null])
check('スライダーの点での値は、名前を決めない', [...odeTakenNames(['a=1+i', raw`w(a)=\ln(2+i)`, 'f(x)=x^2', 'g(b)=2', 'P(i)=3'])], ['a', 'f', 'g'])
check('返った名前を直す', [writtenStates("w'=-w", ['y']), writtenStates("u''=-u", ['y', "y'"]), writtenStates("y'=-y", ['y']), writtenStates("x'=y,\\ y'=-x", ['x', 'y']), writtenStates("w'=-w", undefined), writtenStates("w'=-w", ['y', "y'"])], [['w'], ['u', "u'"], ['y'], ['x', 'y'], undefined, ['y', "y'"]])
const renamed = (l: string[], states: string[]) => givenConditions(rows(l).map((r, k) => (k === 0 ? { ...r, states: writtenStates(r.latex, states) } : r))).get(0)
check('名前の違う条件は付かない', renamed(["w'=-w", 'u(0)=1'], ['y']), undefined)
check('同じ名前の条件が付く', renamed(["w'=-w", 'w(0)=3', 'w(1)=2'], ['y']), { latex: 'w(0)=3', rows: [1] })

if (failed > 0) throw new Error(`odeSystems.ts: ${failed} 件が期待と違う`)
console.log('odeSystems.ts: すべて成功')
