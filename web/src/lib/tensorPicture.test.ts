// スライダー 2 つの平面・成分の格子の ⚙ の、画面に依らない部分（views/tensorPicture.ts）と、小窓に出せる種類・保存
import { paneKind, savedPlace } from './paramPane.ts'
import { SAMPLES } from './samples/views/tensorPicture.ts'
import type { PlotItem } from './types'
import { hasFeature } from './views/features.ts'
import { paletteIndex, paletteTable } from './views/sceneColors.ts'
import { savedViewSettings } from './views/settings.ts'
import { axesOf, chooseRole, isFamilyRow, isPlaneRow, isSumRow, slidersOf } from './views/tensorPicture.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  const [a, b] = [JSON.stringify(got), JSON.stringify(want)]
  if (a === b) return
  failures++
  console.error(`${name}: ${a}（正しくは ${b}）`)
}
const R = String.raw
const row = (latex: string, kind: string, used: string[], more: object = {}) => ({ latex, kind, usedParams: used, params: [], visible: true, ...more }) as unknown as PlotItem
const FALSE = '成り立たない（偽）（左 −0.25、右 0）'

// 1. ⚙ を出す行: 真か偽かを答える、等号か不等号 1 つの、スライダー 2 つ以上の行だけ
const rows: [string, PlotItem, boolean][] = [
  ['行列式', row(R`\det\left(uA+vB\right)=0`, FALSE, ['u', 'v']), true],
  ['不等式', row(R`b^2\le4c`, '成り立つ（真）', ['b', 'c']), true],
  ['行列をその場に', row(R`\det\begin{pmatrix}1+p&q\\q&1-p\end{pmatrix}=0`, FALSE, ['p', 'q']), true],
  ['スライダー 1 つ', row(R`\det\left(A+kB\right)=0`, FALSE, ['k']), false],
  ['同じ名前を 2 回数えない', { ...row('k^2=k', FALSE, ['k']), params: ['k'] } as PlotItem, false],
  ['曲線の行', row('ax+by=1', '陰関数の曲線', ['a', 'b']), false],
  ['量化の文', row(R`\forall x\in\mathbb{R},\ ax=b`, '成り立たない（偽）', ['a', 'b']), false],
  ['2 つの関係', row('0<a<b', '成り立つ（真）', ['a', 'b']), false],
  ['スライダーの行', row('a=1', '', ['a', 'b'], { param: { name: 'a', re: 1, im: 0 } }), false],
  // 入れた後は、種類の文が図のものになっても、誤りになっても、切れるように出しておく
  ['入れた後', row(R`\det\left(uA+vB\right)=0`, 'スライダーの平面 (u, v)', ['u', 'v'], { view: { plane: true } }), true],
  ['入れた後の誤り', row(R`\det\left(uA+vB\right)=0`, '', [], { view: { plane: true }, error: '行列式は正方行列で使えます' }), true],
]
for (const [name, item, want] of rows) check(name, [isPlaneRow(item), hasFeature(item, 'tensor_picture')], [want, want])
const FAMILY = 'T_{ijk} の定義（番号の付いた数の族。1≤i≤2, 1≤j≤3, 1≤k≤2）'
check('番号の付いた族', [
  row(R`T_{ijk}=i+jk,\ 1\le i\le2,\ 1\le j\le3,\ 1\le k\le2`, FAMILY, []),
  row(R`T_{i,j,k}=i+jk`, FAMILY, []),
  row(R`x_i=i^2,\ 1\le i\le5`, 'x_i の定義（番号の付いた数の族。1≤i≤5）', []),
  row(R`p_{ij}=(i,j)`, 'p_{ij} の定義（番号の付いた点の族。…）', []),
  row(R`T=u\otimes v\otimes w`, 'T の定義（2×2×3 のテンソル（軸 3 本、成分 12 個））', [], { scene: { feature: 'tensors' } }),
  row(R`R\in\mathbb{R}^{2\times2\times2\times2}`, 'R の形の宣言。2×2×2×2（軸 4 本、成分 16 個）', [], { scene: { feature: 'tensors' } }),
  row('T_{ijk}=i', '', [], { view: { tcells: true }, error: '範囲' }),
].map((r) => [isFamilyRow(r), hasFeature(r, 'tensor_picture')]), [[true, true], [true, true], [false, false], [false, false], [true, true], [false, false], [true, true]])
// 成分を足す行（和の内訳）と、数列・級数の和（出さない）
const sums: [string, boolean][] = [
  [R`\sum_{k}T_{ijk}w_k`, true],
  [R`\sum_kT_{ijk}w_k`, true],
  [R`S_{ij}=\sum_{k=1}^{2}T_{ijk}w_{k}`, true],
  [R`\sum_{j,k}E_{ijk}p_jq_k`, true],
  [R`C_{ik}=\sum_{j}A_{ij}B_{jk}`, true],
  [R`\sum_{i}a_ib_i`, true],
  [R`2\sum_{j}A_{ij}B_{jk}`, true],
  [R`P_{ik}=\frac{1}{2}\sum_{j}A_{ij}B_{jk}`, true],
  [R`C=\operatorname{einsum}\left("ij,jk->ik",A,B\right)`, true],
  [R`\sum_{k=1}^{5}a_k`, false],
  [R`\sum_{n=1}^{\infty}\frac{1}{n^2}`, false],
  [R`y=\sum_{n=1}^{5}\frac{x^n}{n}`, false],
  [R`\sum_{k}T_{ijk}w_k=0`, false],
  [R`A_{ij}`, false],
]
for (const [latex, want] of sums) check(`和の行 ${latex}`, isSumRow(latex), want)
check('スライダーの名前', slidersOf({ ...row('', '', ['u', 'v']), params: ['v', 'a'] } as PlotItem), ['u', 'v', 'a'])

// 2. 小窓に出せる種類・保存
check('小窓', ['スライダーの平面 (u, v)', '陰関数の曲線', '不等式の領域', 'M の定義（M の混ぜ方（単位円の像））'].map(paneKind), [true, true, true, false])
check('保存', [savedViewSettings({ plane: true, planeX: 'v', planeY: 'u', tax2: 'sum', tat3: 2, tw2: 'p,2,-1' }), savedPlace('pane')], [{ plane: true, planeX: 'v', planeY: 'u', tax2: 'sum', tat3: 2, tw2: 'p,2,-1' }, 'pane'])

// 3. 軸の役: 縦・横は 1 つずつ（入れ替わる）。ほかの軸の役は変わらない
const knobs = (...v: [number, string, number][]) => ({ scene: { knobs: v.flatMap(([value, name, at]) => [{ key: 'taxis', name, value, slider: null }, { key: 'tindex', name, value: at, slider: null }]) } }) as unknown as PlotItem
const four = axesOf(knobs([2, 'down', 1], [3, 'across', 1], [4, 'fix', 9], [5, 'sum', 1]))
check('軸', four.map((a) => [a.size, a.role, a.index]), [[2, 'down', 1], [3, 'across', 1], [4, 'fix', 9], [5, 'sum', 1]])
check('足す', chooseRole(four, 1, 'sum'), { tax1: 'down', tax2: 'sum', tax3: 'fix', tax4: 'sum' })
check('縦を移すと、元の縦は固定に', chooseRole(four, 2, 'down'), { tax1: 'fix', tax2: 'across', tax3: 'down', tax4: 'sum' })
check('縦と横の入れ替え', chooseRole(four, 0, 'across'), { tax1: 'across', tax2: 'down', tax3: 'fix', tax4: 'sum' })
check('絵の無い行', axesOf({} as PlotItem), [])

// 4. 偏角の色の輪: 1 周で同じ色に戻る。範囲（値の目盛り）には依らない
const wheel = paletteTable('phase', false)
check('輪', [0, 1, 0.5, 1.5, -0.25].map((v) => paletteIndex('phase', wheel, [5, 6], v) / 3), [0, 0, 128, 128, 192])
check('値なし', paletteIndex('phase', wheel, [0, 1], NaN), -1)

// 5. サンプル: 3 個、座標の名前のスライダーを使わない
const samples = Object.values(SAMPLES).flat()
check('サンプルの数', samples.length, 3)
for (const s of samples) check(s.label.slice(0, 12), s.items.some((i) => i.param !== undefined) && !s.items.some((i) => i.param !== undefined && 'wxyztr'.includes(i.param)), true)

if (failures > 0) throw Error(`${failures} 件が違います`)
console.log('tensorPicture: OK')
