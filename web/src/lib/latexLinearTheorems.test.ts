// 線型代数の定理のつながり（文書 37 の LN8）: 文の表の変換・「A は可逆」の読み方・⚙ と表を出す行・表の言葉・キー・サンプル
// 答えの表 core/tests/data/linear_theorems.tsv の行が、計算エンジンのテスト（core/tests/linear_theorems.rs）が読む linear_theorems.txt と同じに変換されること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { MATRIX_ROWS } from './calcKeys.ts'
import { latexToSetText, latexToText } from './latex.ts'
import { fixedConditions, matrixViews } from './subspacesView.ts'
import { hasFeature } from './views/features.ts'
import { counted, MARKS, switched, type Condition, type Conditions, type Truth } from './views/conditions.ts'
import { READY_FEATURES } from './views/viewNames.ts'
import { SAMPLES } from './samples/views/linearTheorems.ts'
import type { PlotItem } from './types.ts'

let failures = 0
const R = String.raw
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

// 1. 文の表
const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/)
const rows = read('linear_theorems.tsv').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
const texts = read('linear_theorems.txt').filter((l) => l)
check('行の数', texts.length, rows.length)
rows.forEach(([n, , latex], k) => check(`${n} 番`, latex.split(';;').map((l) => flat(latexToSetText(l))).join(' ; '), texts[k]))

// 2. 「A は可逆」（新しい行と、保存した行）
for (const [latex, want] of [
  [R`A\text{ は可逆}`, '{invertible} (A)'],
  [R`A\text{は正則}`, '{invertible} (A)'],
  [R`AB\text{ が可逆}`, '{invertible} (AB)'],
  [R`A-3I\text{ is invertible}`, '{invertible} (A-3I)'],
  [R`\operatorname{invertible}\left(A\right)`, '{invertible} (A)'],
  // ほかの言葉・文の中は、今までのまま
  [R`A\text{ は対称}`, 'A は対称'],
] as const) {
  check(latex, flat(latexToSetText(latex)), want)
  check(`${latex}（保存した行）`, flat(latexToText(latex)), want)
}

// 3. ⚙ と表を出す行
const row = (latex: string, kind = '', more: object = {}) => ({ latex, kind, visible: true, ...more }) as unknown as PlotItem
const scene = { scene: { feature: 'conditions' } }
const M = R`A=\begin{pmatrix}2&1\\4&5\end{pmatrix}`
const all = ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv']
check('見せ方（前）', matrixViews(row(M, 'A の定義（列ベクトル）')), all)
check('見せ方（後）', matrixViews(row(M, 'A の定義（A と、同値な 8 つの条件）', scene)), all)
check('見せ方（後・積）', matrixViews(row('AB', '(AB) と、同値な 8 つの条件', scene)), all)
check('見せ方（後・長方形）', matrixViews(row('W', 'W と、可逆の条件（長方形では分かれる）', scene)), all)
check('誤りになっても戻せる', matrixViews(row('AB', '', { error: '使えません', view: { linalg: 'equiv' } })), ['equiv'])
const said = row(R`A\text{ は可逆}`, '成り立つ（真）: A は可逆', scene)
check('いつもの行', [fixedConditions(said), matrixViews(said), hasFeature(said, 'conditions')], [true, [], true])
check('ほかの行には出さない', hasFeature(row(M, 'A の定義（列ベクトル）'), 'conditions'), false)

// 4. 表の言葉
const line = (key: string, truth: Truth): Condition => ({ key, what: '', truth, why: '' })
const made = (truths: Truth[], rows = 2): Conditions => ({ label: 'A', rows, cols: 2, lines: truths.map((t, k) => line(`c${k}`, t)), whole: [line('unit', 'no')], apart: '' })
check('切り替わったもの', switched(made(['yes', 'yes', 'no']), made(['no', 'yes', 'yes'])), ['c0', 'c2'])
check('初めと、大きさが変わったときは光らせない', [switched(null, made(['yes'])), switched(made(['yes'], 3), made(['no']))], [[], []])
check('数', counted(made(['yes', 'absent', 'no', 'unsure'])), '3 つ中 1 つが成り立つ')
check('印は全部違う', new Set(Object.values(MARKS).map((m) => m.mark)).size, 4)

// 5. キー
check('できている機能', READY_FEATURES.includes('conditions'), true)
const converted = (t: string) => {
  try {
    return flat(latexToText(t))
  } catch {
    // 空欄だけでは読めないキー
    return ''
  }
}
const inserts = MATRIX_ROWS.flat().flatMap((k) => [k.insert, ...(k.variants ?? [])]).map((t) => converted((t ?? '').replaceAll('#?', 'A').replaceAll('#@', 'A')))
for (const want of ['{invertible} (A)', '@det A≠0⇔ @ker A= @fracpart(0)', '@rank (AB)<= min ( @rank A, @rank B)', 'A^(-1)∈ℤ^(2×2)', '{lambda}_1(A)', '{lambda}_(min)(A)', '{lambda}_(max)(A)']) check(`キー ${want}`, inserts.includes(want), true)

// 6. サンプル: 座標の名前のスライダーを使わず、動かせるものがある
const samples = Object.values(SAMPLES).flat()
check('数', samples.length, 5)
for (const s of samples) {
  const params = s.items.filter((i) => i.param !== undefined).map((i) => i.param!)
  check(`${s.label.slice(0, 12)} のスライダー`, [params.length > 0, params.filter((p) => 'wxyztr'.includes(p))], [true, []])
  for (const i of s.items) latexToText(i.latex)
}

if (failures > 0) throw new Error(`latexLinearTheorems: ${failures} 個失敗`)
console.log(`latexLinearTheorems: すべて成功（文 ${rows.length} 個）`)
