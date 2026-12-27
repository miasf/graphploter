// 行列の値と文の読み方。答えの表 core/tests/data/matrix_values.tsv の行が、計算エンジンのテスト（core/tests/matrix_values.rs）が
// 読む matrix_values.txt と同じに変換されることと、ベクトルの時間の導関数の形
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'

let failures = 0
const R = String.raw
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const read = (latex: string, of = latexToSetText) => {
  try {
    return flat(of(latex))
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
const row = (latex: string, want: string) => {
  check(`${latex}（新しい行）`, read(latex), want)
  check(`${latex}（保存した行）`, read(latex, latexToText), want)
}

// 矢印・太字のベクトルの時間の導関数は、ベクトルの名前のまま
row(R`\dot{\vec{x}}=B\vec{x}`, "{vec_x} '=B {vec_x}")
row(R`\dot{\mathbf x}=B\mathbf x`, "{vec_x} '=B {vec_x}")
row(R`\ddot{\vec x}=-A\vec x`, "{vec_x} ''=-A {vec_x}")
row(R`\dot x=-2x`, "x'=-2x")
row(R`\dot{x}=y,\ \dot{y}=-x`, "x'=y, y'=-x")

const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const table = lines('matrix_values.tsv').map((l) => l.split('\t'))
const converted = lines('matrix_values.txt')
check('行の数', table.length, converted.length)
for (const [k, r] of table.entries()) check(`${r[0]} 番`, r[2].split(';;').map((t) => read(t)).join(' ; '), converted[k].split(' ; ').map(flat).join(' ; '))
const count = (t: string) => table.filter((r) => r[3] === t).length
check('真と偽の数がほぼ同じ', Math.abs(count('真') - count('偽')) <= table.length * 0.1, true)

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`latexMatrixValues.test.ts: ok（文 ${table.length} 個）`)
