// ベクトルの微分方程式の行・条件・解を使う行の割り当て（vectorOde.ts・odeConditions.ts）。実行: npm test -- vectorOde
import { latexToText } from './latex.ts'
import { fieldsFromRow, givenConditions, NEXT_ROW, rowWithInit, solutionUses } from './odeConditions.ts'
import { loneStates, odeTakenNames } from './odeSystems.ts'
import { boldNames, componentSpans, isVectorValue, laterEquations, vectorStates, vectorTaken } from './vectorOde.ts'

const raw = String.raw
let failed = 0
function check(what: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.log(`× ${what}\n  結果: ${JSON.stringify(got)}\n  期待: ${JSON.stringify(want)}`)
}

const R1 = ['vec_r']
const R2 = ['vec_r', "vec_r'"]
// 太字・矢印・点・分数の、どの書き方でも同じ名前
for (const l of [raw`\mathbf r'(t)=(1,2t)`, raw`\vec r'(t)=(1,2t)`, raw`\boldsymbol{r}'=(1,2t)`, raw`\dot{\mathbf r}=(1,2t)`, raw`\mathbf{\dot r}=(1,2t)`, raw`\frac{d\mathbf r}{dt}=(1,2t)`, raw`\frac{d\vec{r}(t)}{dt}=(1,2t)`, raw`\frac{d}{dt}\mathbf r(t)=(1,2t)`, raw`\mathbf r'(t)=(1,2t),\ \mathbf r(0)=(0,0)`]) check(l, vectorStates(l), R1)
for (const l of [raw`\mathbf r''=-\frac{\mathbf r}{|\mathbf r|^3}`, raw`\ddot{\vec r}=-\vec r`, raw`\frac{d^2\mathbf r}{dt^2}=(0,-g)`, raw`m\ddot{\mathbf r}=-k\mathbf r`, raw`\ddot{\mathbf r}+c\dot{\mathbf r}+k\mathbf r=\mathbf 0`, raw`\mathbf r''=\mathbf a,\ 0\le t\le5`]) check(l, vectorStates(l), R2)
// 解についての主張・条件・決めた曲線は、方程式ではない
for (const l of [raw`\mathbf r(t)\cdot\mathbf r'(t)=0`, raw`\frac d{dt}(\mathbf r\times\mathbf r')=\mathbf 0`, raw`|\mathbf r'(t)|=1`, raw`\mathbf r(0)=(1,0)`, raw`\mathbf r'(0)=(0,1)`, raw`\mathbf r(t)=(\cos t,\sin t)`, raw`\mathbf a=(1,2)`, "r'=2r"]) check(l, vectorStates(l), null)

check('ベクトルの値', ['(1,0)', raw`\left(-1,\frac12\right)`, raw`\mathbf v_0`, raw`\begin{pmatrix}1\\0\end{pmatrix}`, '1', raw`f(1,2)`, raw`(1+2)`, raw`-2(1,3)`].map(isVectorValue), [true, true, true, true, false, false, false, true])
check('太字の名前', [...boldNames(raw`|\mathbf r\times\vec{v}|+\mathbf r_0`)], ['vec_r', 'vec_v', 'vec_r0'])
check('成分の位置', componentSpans(raw`\left(1,\frac{2}{3}\right)`)?.map(([a, b]) => raw`\left(1,\frac{2}{3}\right)`.slice(a, b)), ['1', raw`\frac{2}{3}`])
check('太字のギリシャ文字', [raw`\boldsymbol\omega\times\mathbf r`, raw`\vec{\omega}`].map((l) => latexToText(l).replace(/\s/g, '')), ['{vec_omega}×{vec_r}', '{vec_omega}'])
check('点を落とさない', latexToText(raw`\mathbf{\ddot r}`).replace(/\s/g, ''), "{vec_r}''")

// 一覧の行 → [条件の行, 使う行 → 方程式]
const sheetUses = (list: string[]) => {
  const rows = list.map((latex, id) => ({ id, latex, states: vectorStates(latex) ?? undefined, vector: vectorStates(latex) !== null }))
  return solutionUses(rows, givenConditions(rows))
}
const sheet = (list: string[], vector: number[] = []) => {
  const plain = list.map((latex, id) => ({ id, latex }))
  const taken = vectorTaken(plain, odeTakenNames(list))
  const later = laterEquations(plain)
  const rows = plain.map((r) => {
    const states = vectorStates(r.latex) ?? (vector.includes(r.id) ? loneStates(r.latex) : null)
    return { ...r, states: states && !later.has(r.id) && !taken.has(states[0]!) ? states : undefined, vector: vectorStates(r.latex) !== null || vector.includes(r.id) }
  })
  const given = givenConditions(rows, taken)
  return { given: [...given].map(([id, g]) => [id, g.rows]), uses: [...solutionUses(rows, given, taken).keys()] }
}
const kepler = raw`\mathbf r''=-\frac{\mathbf r}{|\mathbf r|^3}`
const [r0, v0] = [raw`\mathbf r(0)=(1,0)`, raw`\mathbf r'(0)=(0,1)`]
check('条件と主張', sheet([kepler, r0, v0, raw`|\mathbf r(t)|=1`, raw`\frac d{dt}(\mathbf r\times\mathbf r')=0`, raw`\mathbf r(\pi)=(-1,0)`]), { given: [[0, [1, 2]]], uses: [3, 4, 5] })
check('条件が上', sheet([r0, v0, kepler, raw`|\mathbf r|=1`]), { given: [[2, [0, 1]]], uses: [3] })
check('条件が 1 つ足りない', sheet([kepler, r0, raw`|\mathbf r|=1`]), { given: [[0, [1]]], uses: [2] })
check('条件が無くても、保存則は答えられる', sheet([kepler, raw`\frac d{dt}(\mathbf r\times\mathbf r')=\mathbf 0`]), { given: [], uses: [1] })
check('別の名前の条件は付かない', sheet([kepler, raw`\mathbf p(0)=(1,0)`]), { given: [], uses: [] })
check('解の式の主張', sheet([raw`\mathbf r'(t)=(-\sin t,\cos t)`, r0, raw`\mathbf r(t)=(\cos t,\sin t)`]), { given: [[0, [1]]], uses: [2] })
check('決めた曲線の下の導関数は、確かめる等式', sheet([raw`\mathbf r(t)=(\cos t,\sin t)`, raw`\mathbf r'(t)=(-\sin t,\cos t)`, r0]), { given: [], uses: [] })
check('解の量を使う行', sheet([kepler, r0, v0, raw`E(t)=\frac12|\mathbf r'(t)|^2-\frac1{|\mathbf r(t)|}`, "E'(t)=0"]), { given: [[0, [1, 2]]], uses: [3, 4] })
check('細字のベクトル', sheet([raw`u'(t)=Bu(t)`, raw`B=\begin{pmatrix}0&-1\\1&0\end{pmatrix}`, 'u(0)=(1,0)', raw`u(\pi)=(-1,0)`, '|u|=1'], [0]), { given: [[0, [2]]], uses: [3, 4] })
check('太字のギリシャ文字の条件', sheet([raw`\boldsymbol\omega'=(1,2)`, raw`\boldsymbol\omega(0)=(0,0)`, raw`\boldsymbol\omega(1)=(1,2)`]), { given: [[0, [1]]], uses: [2] })
check('成分と、下に書いた導関数', sheet([raw`\mathbf r''=(0,-g)`, r0, v0, raw`\mathbf r'(t)=(1,2-gt)`, raw`r_2(t)=t`, raw`r_{1}'(t)=1`, raw`A=\begin{pmatrix}1&0\\0&1\end{pmatrix}`]), { given: [[0, [1, 2]]], uses: [3, 4, 5] })
const [r1, r2] = [raw`\mathbf r_1''=\frac{\mathbf r_2-\mathbf r_1}{|\mathbf r_2-\mathbf r_1|^3}`, raw`\mathbf r_2''=\frac{\mathbf r_1-\mathbf r_2}{|\mathbf r_1-\mathbf r_2|^3}`]
check('番号の付いた 2 つのベクトル', sheet([r1, r2, raw`\mathbf r_1(0)=(1,0)`, raw`\mathbf r_2(0)=(-1,0)`, raw`\mathbf r_1'(0)=(0,1)`, raw`\mathbf r_2'(0)=(0,-1)`, raw`\mathbf r_1+\mathbf r_2=\mathbf 0`]), { given: [[0, [1, 2, 3, 4, 5]]], uses: [6] })
const both = sheetUses([raw`\mathbf r'=(1,1)`, r0, raw`\mathbf p'=(2,1)`, raw`\mathbf p(0)=(0,0)`, raw`\mathbf r(1)=\mathbf p(1)`])
check('2 つの方程式の解を使う行', both.get(4)?.split(NEXT_ROW).length, 2)
check('条件の無い 2 つの方程式は、そのまま', [...laterEquations([raw`\mathbf r'=(1,t)`, raw`\mathbf r'=(2,t)`, "y'=y", "y'=2y", 'y(0)=1'].map((latex, id) => ({ id, latex })))], [])
check('使い合う 2 本', sheet([raw`\mathbf r'=\mathbf v`, raw`\mathbf v'=-\mathbf r`, r0, raw`\mathbf v(0)=(0,1)`, raw`\mathbf r\cdot\mathbf v=0`]), { given: [[0, [1, 2, 3]]], uses: [4] })

// 計算エンジンが座標 x・y で返す行の、初期値の欄
const flow = raw`\mathbf x'=A\mathbf x,\ \mathbf x(0)=(1,2)`
check('欄の値', fieldsFromRow(flow, ['x', 'y'], undefined), { init: ['1', '2'], t0: '0' })
check('欄を直す', rowWithInit(flow, ['x', 'y'], 1, '5'), raw`\mathbf x'=A\mathbf x,\ \mathbf x(0)=(1,5)`)

if (failed > 0) throw new Error(`vectorOde.ts: ${failed} 件が期待と違う`)
console.log('vectorOde.ts: すべて成功')
