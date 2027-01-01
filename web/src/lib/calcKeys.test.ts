// calcKeys.ts のテスト。実行: npm test
// 「∑∫∈」のタブの全部のキーの雛形が、空欄を埋めると計算エンジン用の式に変換できること（「まだ使えません」にならないこと）
import { CALC_PAGES, EXTERIOR_KEYS, TENSOR_KEYS, TENSOR_RANK_KEYS, FUNCTION_PAGES, LINEAR_KEYS, MATRIX_ROWS } from './calcKeys.ts'
import { latexToText, setRegions } from './latex.ts'

// 名前で書いた積分の範囲（∬_D など）の、範囲の欄の中身
setRegions({
  D: '\\left\\{\\left(x,y\\right)\\mid x^2+y^2<1\\right\\}',
  V: '\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2+z^2<1\\right\\}',
  C: '\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}',
  S: '\\left\\{\\left(u,v,0\\right)\\mid0\\le u\\le1,0\\le v\\le1\\right\\}',
})

let failures = 0
for (const page of [...CALC_PAGES, ...FUNCTION_PAGES, { title: '行列', rows: [...MATRIX_ROWS, ...LINEAR_KEYS, ...EXTERIOR_KEYS, ...TENSOR_KEYS, ...TENSOR_RANK_KEYS] }]) {
  for (const row of page.rows) {
    // 長押しで出る別のキー（∮・∯ など）も
    for (const [k, insert] of row.flatMap((k) => [k.insert, ...(k.variants ?? [])].map((ins) => [k, ins] as const))) {
      // 空欄と、選んでいた部分（#0・#@）を埋める
      let latex = insert.replace(/#\?/g, ' x').replace(/#0/g, ' x').replace(/#@/g, 'f')
      // 単独では式にならない記号（関係・∃・≡ (mod n)）は、使う形の中で試す
      if (/^\\(perp|parallel|bmod|equiv)$/.test(latex)) latex = `x${latex} 1`
      if (/^\\(exists|forall)/.test(latex)) latex = `${latex}x<1`
      if (/^\\pmod/.test(latex)) latex = `x\\equiv1${latex}`
      // スターリング数の括弧の上下は、番号の文字か数
      if (/^\{.*\\brac[ek]/.test(latex)) latex = latex.replace(/ x/g, ' n')
      // 名前の無い関数 x ↦ … は、一般の定義に渡す引数（文書 29）
      if (/^x\\mapsto/.test(latex)) latex = `T(${latex},1)`
      try {
        latexToText(latex)
      } catch (e) {
        failures++
        console.log(`NG  ${page.title} の ${k.label}: ${latex}\n    ${e instanceof Error ? e.message : e}`)
      }
    }
  }
}
if (failures > 0) throw new Error(`${failures} 件失敗`)

const limitKey = CALC_PAGES.find((page) => page.title === '微積')?.rows.flat().find((key) => key.label === 'lim')
const limitArgs = ['x', '0', '\\frac{\\sin x}{x}']
if (!limitKey || limitKey.insert.match(/#\?/g)?.length !== limitArgs.length) {
  throw new Error('微積の lim に変数・近づく先・式の入力欄が必要です')
}
let limitArg = 0
const limit = latexToText(limitKey.insert.replace(/#\?/g, () => limitArgs[limitArg++]))
if (limit !== '@lim(x,0) ((sin x)/(x))') throw new Error('lim: ' + limit)

const recurrenceKeys = CALC_PAGES.find((page) => page.title === '漸化式')?.rows.flat() ?? []
for (const [label, args, expected] of [
  ['cobweb', ['a_0', '12'], '@cobweb (a_0,12)'],
  ['orbit₁', ['a_0', 'N'], '@orbit (a_0,N)'],
  ['orbit₂', ['a_0', 'b_0', 'N'], '@orbit (a_0,b_0,N)'],
  ['orbit₃', ['a_0', 'b_0', 'c_0', 'N'], '@orbit (a_0,b_0,c_0,N)'],
  ['行列軌道', ['A', '1', '2', 'N'], '@orbit (A,(1,2),N)'],
  ['点₁', ['a_0', 'N'], '@orbitpoints (a_0,N)'],
  ['軌道の点', ['a_0', 'b_0', 'N'], '@orbitpoints (a_0,b_0,N)'],
  ['近接網', ['a_0', '32', '0.1'], '@recurrence (a_0,32,0.1)'],
  ['分岐図', ['f', '0.2', '2.5', '4'], '@bifurcation (f,0.2,2.5,4)'],
] as const) {
  const template = recurrenceKeys.find((key) => key.label === label)
  if (!template || template.insert.match(/#\?/g)?.length !== args.length) {
    throw new Error(`漸化式の ${label} に ${args.length} 個の入力欄が必要です`)
  }
  let index = 0
  const actual = latexToText(template.insert.replace(/#\?/g, () => args[index++]))
  if (actual !== expected) throw new Error(`${label}: ${actual} ≠ ${expected}`)
}

console.log('calcKeys.ts: すべて成功')
