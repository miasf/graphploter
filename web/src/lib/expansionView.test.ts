// 確率の展開の ⚙（views/expansion.ts）と、時刻ごとの推移・見えない状態の列の行の見分け（chainView.ts）、サンプルの形
import { isChainRow, isCourse, isHiddenStates } from './chainView.ts'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/chanceExpansions.ts'
import { expansionOf, expansionsFor, isMeanRow, stageOf, startTerms } from './views/expansion.ts'

const R = String.raw
let failures = 0
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) === JSON.stringify(expected)) return
  failures++
  console.log(`NG  ${name}: ${JSON.stringify(actual)}（期待 ${JSON.stringify(expected)}）`)
}

// 平均だけの行には組み分け、量・宣言の行には項の和
for (const l of [R`E\left[XYZW\right]`, R`E[X^4]`, R`\mathbb{E}\left[X_1X_2\right]`]) check(l, expansionsFor({ latex: l }), ['pairs'])
for (const l of [R`E\left[X\right]E\left[Y\right]`, R`E\left[X\mid Y\right]`, R`E\left[X\right]=1`]) check(l, isMeanRow(l), false)
for (const l of ['X+Y', R`Z=XY`, R`e^X`, R`\left(X+a\right)\left(Y+a\right)`, R`f\left(X,Y\right)`]) check(l, expansionsFor({ latex: l }), ['kappa', 'poly', 'effects'])
check('宣言', expansionsFor({ latex: R`X\sim N\left(0,1\right)` }), ['kappa', 'poly'])
for (const l of [R`\left(X,Y\right)`, R`\left(X,Y\right)\sim N\left(\left(0,0\right),\begin{pmatrix}1&0\\0&1\end{pmatrix}\right)`, R`P\left(X\le1\right)`, R`\operatorname{Var}\left(X\right)`, R`\kappa_3\left(X\right)`, R`X\perp Y`]) {
  check(l, expansionsFor({ latex: l }), [])
}

// ⚙ の値の読み取り
check('選んでいない', [expansionOf({ latex: 'X' }), stageOf({ latex: 'X' })], [null, 'sum'])
check('知らない値', [expansionOf({ latex: 'X', view: { expand: 'other' } }), stageOf({ latex: 'X', view: { exstage: 'other' } })], [null, 'sum'])
check('選んだ', [expansionOf({ latex: 'X', view: { expand: 'poly' } }), stageOf({ latex: 'X', view: { exstage: 'rest' } })], ['poly', 'rest'])
check('既定の項の数', startTerms({ latex: 'X', view: { expand: 'effects' }, kind: '主効果と交互作用: 4 項を足した所まで' }), 4)

// 推移の行
for (const l of [R`p_{t+1}=p_tP_t`, R`q_{n+1}=q_{n}M`, R`p_{t+1}=p_t\begin{pmatrix}1&0\\0&1\end{pmatrix}`]) check(l, [isCourse(l), isChainRow({ latex: l } as Parameters<typeof isChainRow>[0])], [true, true])
for (const l of [R`a_{n+1}=2a_n`, R`a_{n+1}=a_n+1`, R`a_{n+1}=a_nb_n`, R`p_{t+1}=q_tP`]) check(l, isCourse(l), false)
check('見えない状態', [R`\operatorname{viterbi}\left(p,A,B,o\right)`, R`F=\operatorname{forward}\left(p,A,B,o\right)`, 'A'].map(isHiddenStates), [true, true, false])

// サンプル: 1 題に 1 個で 5 個、動かせるものがあり、読める
const samples = Object.values(SAMPLES).flat()
check('数', samples.length, 5)
for (const s of samples) {
  const params = s.items.filter((i) => i.param !== undefined).map((i) => i.param!)
  check(`${s.label.slice(0, 12)} のスライダー`, params.length > 0 && !params.some((p) => 'wxyztr'.includes(p)), true)
  s.items.forEach((i) => latexToText(i.latex))
}

if (failures > 0) throw Error(`${failures} 件が違います`)
console.log('expansionView: OK')
