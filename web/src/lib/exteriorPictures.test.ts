// 外積の図（文書 40 の EA5）の ⚙ の見せ方と、つかんだ矢先を、ベクトルを決めた行の数へ書き戻す番号
import { latexToSetText, latexToText } from './latex.ts'
import { exteriorGhosts, exteriorNoteGhost, wideNumbers } from './kindReserve.ts'
import { EXTERIOR_PICTURES, exteriorChoices, exteriorShow, rewriteBasis, rowBasis, rowNumber, showPatch } from './views/exteriorPictures.ts'
import { hasFeature } from './views/features.ts'
import { engineNumbers, rewriteNumber } from './views/rewrite.ts'
import type { SceneData } from './views/scene.ts'

const R = String.raw
let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`✗ ${name}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
}

const scene = (names: string, feature = 'exterior') => ({ feature, knobs: [{ key: 'extpics', name: names, value: 0, slider: null }] }) as unknown as SceneData
const row = (names: string, view?: Record<string, string>) => ({ scene: scene(names), view })

check('選べる見せ方', exteriorChoices(row('area,table,none')), ['area', 'table', 'none'])
check('始めは 1 つ目', exteriorShow(row('area,table,none')), 'area')
check('選んだ図', exteriorShow(row('area,table,none', { extpic: 'table' })), 'table')
check('図を消す', exteriorShow(row('area,table,none', { extpic: 'none' })), 'none')
check('ほかの種類の行の名前は使わない', exteriorShow(row('cards,none', { extpic: 'table' })), 'cards')
check('ほかの機能の行', exteriorChoices({ scene: scene('area,none', 'forms') }), [])
check('絵の無い行', exteriorChoices({ scene: null as unknown as undefined }), [])
check('名前は全部ある', 'area,table,quotient,shadows,solid,terms,cards,minors,none'.split(',').filter((n) => !EXTERIOR_PICTURES[n]), [])
check('⚙ を出す行', hasFeature({ latex: R`u\wedge v`, kind: '', scene: scene('area,none') } as Parameters<typeof hasFeature>[0], 'exterior'), true)
check('⚙ を出さない行', hasFeature({ latex: R`p\wedge q`, kind: '' } as Parameters<typeof hasFeature>[0], 'exterior'), false)
check('見せ方を替えると、置き場所を決め直す', [showPatch('table', 'area').extpic, 'extw' in showPatch('table', 'area'), showPatch('area', 'area').extpic], ['table', true, undefined])

check('ほかの行の番号', rowNumber('row:u:1'), { name: 'u', k: 1 })
check('字の長い名前', rowNumber('row:vec_u:12'), { name: 'vec_u', k: 12 })
check('ほかの鍵', [rowNumber('number:1'), rowNumber('param:u'), rowNumber('fps0')], [null, null, null])

// core/tests/exterior_pictures.rs と同じ番号: 行の書き方ごとの、数の並び
for (const [latex, numbers, k, value, want] of [
  [R`u=\left(3,1\right)`, [3, 1], 1, -2, R`u=\left(3,-2\right)`],
  [R`u=\left(-3,1\right)`, [3, 1], 0, 2.5, R`u=\left(2.5,1\right)`],
  [R`u=3e_1+4e_2`, [3, 4], 1, 0.5, R`u=3e_1+0.5e_2`],
  [R`u=3e_1+4e_2`, [3, 4], 0, -1, R`u=-1e_1+4e_2`],
  [R`A=\begin{pmatrix}3&1\\1&2\end{pmatrix}`, [3, 1, 1, 2], 2, -4, R`A=\begin{pmatrix}3&1\\-4&2\end{pmatrix}`],
  [R`\left(3,1\right)\wedge\left(1,2\right)`, [3, 1, 1, 2], 3, 0, R`\left(3,1\right)\wedge\left(1,0\right)`],
] as const) {
  for (const f of [latexToText, latexToSetText]) check(`${latex} の数`, engineNumbers(f(latex)), numbers)
  check(`${latex} の書き換え`, rewriteNumber(latex, k, value), want)
}

// 高さを取る写し: 桁が変わっても同じ文
check('数の桁', [wideNumbers('値は 3、−2.5 と 7/2'), wideNumbers('値は −1、12 と 0')], ['値は −12.34、−12.34 と −12.34', '値は −12.34、−12.34 と −12.34'])
check('省いた 1', [wideNumbers('(3 e₁ + e₂)∧(e₁ + 2 e₂)', true), wideNumbers('e₁∧e₂', true)], ['(−12.34 e₁ + −12.34 e₂)∧(−12.34 e₁ + −12.34 e₂)', '−12.34 e₁∧e₂'])
const flat = (n: string) => exteriorGhosts(`数の値（外積 ${n} e₁∧e₂。式の中では、e₁∧e₂ の係数の数）`)
check('平面の説明', flat('5'), flat('−7.5'))
check('消えた項があっても 3 項の高さ', exteriorGhosts('点（外積 6 e₂∧e₃。3 成分は …）'), ['点（外積 −12.34 e₁∧e₂ − −12.34 e₁∧e₃ − −12.34 e₂∧e₃。3 成分は …）'])
check('ほかの行の説明', [exteriorGhosts('y = f(x)'), exteriorGhosts(undefined)], [undefined, undefined])
check('戻せる・戻せない', exteriorNoteGhost('1 枚の面には戻せない: ξ₁₂ξ₃₄ − ξ₁₃ξ₂₄ + ξ₁₄ξ₂₃ = 1（戻せる元では 0）'), exteriorNoteGhost('1 枚の面に戻せる: 1 本目 = (1, 0, 0, 0)、2 本目 = (0, 1, 0, 0)（同じ面を張る組は、ほかにもある）'))

if (failed) throw new Error(`${failed} 個の食い違い`)
console.log('exteriorPictures: OK')

// 書いていない 1 の係数（文書 40 の EX7）
check('基本のベクトルの番号', [rowBasis('basis:u:1'), rowBasis('basis::0'), rowBasis('row:u:1')], [{ name: 'u', k: 1 }, { name: '', k: 0 }, null])
for (const [latex, k, v, want] of [
  [R`u=3e_1+e_2`, 1, 1.5, R`u=3e_1+1.5e_2`],
  [R`u=3e_1+e_2`, 1, -1.5, R`u=3e_1-1.5e_2`],
  [R`u=3e_1-e_2`, 1, 2, R`u=3e_1+2e_2`],
  [R`u=e_1+4e_2`, 0, 2, R`u=2e_1+4e_2`],
  [R`u=e_1+4e_2`, 0, -2, R`u=-2e_1+4e_2`],
  [R`u=-e_1`, 0, 3, R`u=3e_1`],
  // もう書いてある係数（つかんだままの 2 回目から）
  [R`u=2e_1+4e_2`, 1, 4.5, R`u=2e_1+4.5e_2`],
  [R`u=2e_1-4e_2`, 1, 0, R`u=2e_1+0e_2`],
  [R`u=2.5\,e_{1}+0.5\cdot e_{2}`, 0, 1, R`u=1e_{1}+0.5\cdot e_{2}`],
  [R`u=\mathbf{e}_1+\mathbf e_2`, 1, 7, R`u=\mathbf{e}_1+7\mathbf e_2`],
  [R`\left(e_1+2e_2\right)\wedge\left(3e_1+e_2\right)`, 3, 5, R`\left(e_1+2e_2\right)\wedge\left(3e_1+5e_2\right)`],
  [R`e_1\wedge e_2`, 1, -2, R`e_1\wedge -2e_2`],
  // 文字の係数・無い番号
  [R`u=ae_1+e_2`, 0, 2, null],
  [R`u=e_1`, 3, 2, null],
] as const) check(`${latex} の ${k} 番目を ${v} に`, rewriteBasis(latex, k, v), want)
