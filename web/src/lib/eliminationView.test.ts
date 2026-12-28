// 掃き出し（文書 37 の LN3）: 手順の表の計算・⚙ を出す行の見分け・行の決める名前・キー・サンプル。node --experimental-strip-types で流す
import { latexToText } from './latex.ts'
import { fixedElimination, isAugmented, matrixViews } from './subspacesView.ts'
import { hasFeature } from './views/features.ts'
import { circled, coefficient, gridAt, movesDone, treeLines, widths, withMove, type Case, type Elimination } from './views/elimination.ts'
import { READY_FEATURES, VIEW_KEYS, viewDefinitionName } from './views/viewNames.ts'
import { SAMPLES } from './samples/views/elimination.ts'
import type { PlotItem } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw
const row = (latex: string, kind = '', more: object = {}) => ({ latex, kind, visible: true, ...more }) as unknown as PlotItem
const swept = { scene: { feature: 'elimination' } }
const M = R`A=\begin{pmatrix}2&1\\4&5\end{pmatrix}`

// 1. 見せ方の選択肢は、掃き出しを選んだ前後で同じ（選んだ欄が動かない）
const both: [string, string, object, string, string[]][] = [
  [M, 'A の定義（列ベクトル）', {}, 'A の定義（A の掃き出し（4 手））', ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv']],
  ['AB', '行列の列ベクトル', {}, '(AB) の掃き出し（4 手）', ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv']],
  [R`\operatorname{rref}\left(A\right)`, '行列の列ベクトル', {}, 'A の掃き出し（4 手）', ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv']],
  ['Ax=b', 'Ax = b の解 x = (0.5, 0)', { scene: { feature: 'subspaces' } }, '[A∣b] の掃き出し（4 手）', ['elim']],
  [R`A\vec{x}=\vec{b}`, 'Ax = b の解 x = (0.5, 0)', { scene: { feature: 'subspaces' } }, '[A∣b] の掃き出し（4 手）', ['elim']],
  [R`A\begin{pmatrix}x\\y\end{pmatrix}=\begin{pmatrix}1\\2\end{pmatrix}`, '', {}, '[A∣b] の掃き出し（4 手）', ['fit', 'elim']],
  ['x+2y=3,2x-y=1', '連立方程式の曲線', {}, '[A∣b] の掃き出し（4 手）', ['elim']],
  [R`\begin{cases}\frac{1}{2}x+2y=3\\2x-y=1\end{cases}`, '連立方程式の点', {}, '[A∣b] の掃き出し（4 手）', ['elim']],
]
for (const [latex, kind, more, after, want] of both) {
  check(`前 ${latex}`, matrixViews(row(latex, kind, more)), want)
  check(`後 ${latex}`, matrixViews(row(latex, after, { ...swept, view: { linalg: 'elim' } })), want)
}
// 出さない行: 1 次でない連立・いつも掃き出しの行・ふつうの行
for (const [latex, kind, more] of [
  ['x^2+y=3,x-y=1', '連立方程式の曲線', {}],
  ['xy=3,x-y=1', '連立方程式の曲線', {}],
  ['y=x=1', '連立方程式の曲線', { error: '' + '誤り' }],
  [R`\left[A\mid b\right]`, '[A∣b] の掃き出し（4 手）', swept],
  ['PA=LU', 'P の定義（分解 PA = LU（1 手））', swept],
  ['y=x', 'y = f(x)', {}],
] as [string, string, object][]) check(`出さない ${latex}`, matrixViews(row(latex, kind, more)), [])
check('いつも', [fixedElimination(row(R`\left[A\mid b\right]`, '', swept)), fixedElimination(row(M, 'A の定義（A の掃き出し（4 手））', swept))], [true, false])
check('右辺', [isAugmented(row(R`\left[A\mid b\right]`, '', swept)), isAugmented(row(M, 'A の掃き出し', swept))], [true, false])
// 手順の欄: 描いた行と、選んだ手が使えなくなった行
check('欄', [hasFeature(row(M, '', swept), 'elimination'), hasFeature(row(M, 'A の定義（列ベクトル）'), 'elimination'), hasFeature(row(M, '', { error: '使えません', view: { linalg: 'elim' } }), 'elimination')], [true, false, true])
check('大きさを変えて手が使えない [A∣b]', hasFeature(row(R`\left[A\mid b\right]`, '', { error: '使えません', view: { elimops: 's0,2' } }), 'elimination'), true)

// 2. 行の決める名前（計算の前にも分かるように）
for (const [latex, want] of [
  ['A=LU', 'L'], ['PA=LU', 'P'], ['P_1A_2=L_1U_1', 'P1'], [R`A=LDL^{\mathsf{T}}`, 'L'], ['A=CR', 'C'], [R`\left(X,Y\right)=\operatorname{lu}\left(A\right)`, 'X'],
  ['A=BU', null], ['A=UL', null], ['PA=CR', null], ['LU=A', null], [R`A=LDM^{\mathsf{T}}`, null],
] as [string, string | null][]) check(`名前 ${latex}`, viewDefinitionName(latexToText(latex)), want)

// 3. 手順の表
const move = (code: string, grid: string[]) => ({ code, say: '', factor: '1', total: '1', elementary: [], product: [], grid, clear: [], changed: [] })
const e = { rows: 2, cols: 2, start: ['1', '2', '3', '4'], moves: [move('a1,0,-3', ['1', '2', '0', '−2']), move('m1,-1/2', ['1', '2', '0', '1'])] } as unknown as Elimination
check('行列', [gridAt(e, 0)[2], gridAt(e, 1)[3], gridAt(e, 2)[3]], ['3', '−2', '1'])
check('終わった手', [0, 0.25, 1, 1.0833, 2].map(movesDone), [0, 1, 1, 2, 2])
check('幅', widths([e.start, ...e.moves.map((m) => m.grid)], 2), [1, 2])
check('手を選ぶ', [withMove(e, 0, 's0,1'), withMove(e, 1, 's0,1')], ['s0,1', 'a1,0,-3;s0,1'])
check('倍率', ['-2', '1/3', ' −1/2 ', '0.5', '', 'a', '1/0', '1/2/3'].map(coefficient), ['-2', '1/3', '-1/2', '0.5', null, null, null, null])
check('番号', [circled(0), circled(5)], ['①', '⑥'])
const one = (path: [string, boolean][]): Case => ({ conditions: [], path, rank: 0, verdict: '', result: [], now: false })
check('木', treeLines([one([['a', true], ['b', true]]), one([['a', true], ['b', false]]), one([['a', false]]), one([['a', false]])]).map((l) => `${l.depth}${l.ask || `#${l.leaf}`}`), ['0a ≠ 0', '1b ≠ 0', '2#0', '1b = 0', '2#1', '0a = 0', '1#2', '1#3'])
check('場合が 1 つ', treeLines([one([])]), [{ depth: 0, ask: '', leaf: 0 }])

// 4. キー: 掃き出しの記法に、全部入れ口がある
check('できている機能', READY_FEATURES.includes('elimination'), true)
const inserts = VIEW_KEYS.filter((k) => k.feature === 'elimination').flatMap((k) => [k.insert, ...(k.variants ?? []).map((v) => v.insert)]).map((t) => latexToText(t.replaceAll('#?', 'A')).trim())
for (const want of ['{rref} (A)', '{echelon} (A)', '{linv} (A)', '{rinv} (A)', '[A∣b]', '[A∣I]', 'PA=LU', 'A=LU', 'A=LDL^(T)', 'A=CR', '(P,L,U)= {plu} (A)', '{ldl} (A)']) check(`キー ${want}`, inserts.includes(want), true)

// 5. サンプル: 6 個、座標の名前のスライダーを使わない
const samples = Object.values(SAMPLES).flat()
check('数', samples.length, 6)
for (const s of samples) {
  const params = s.items.filter((i) => i.param !== undefined).map((i) => i.param!)
  check(`${s.label.slice(0, 12)} のスライダー`, params.length > 0 && !params.some((p) => 'wxyztr'.includes(p)), true)
  for (const i of s.items) latexToText(i.latex)
}

if (failures > 0) throw Error(`${failures} 件が違います`)
console.log('eliminationView: OK')
