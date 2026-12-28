// ブロック行列の答えの表 core/tests/data/block_matrices.tsv の行が、計算エンジンのテスト（core/tests/block_matrices.rs）が読む
// block_matrices.txt と同じに変換されること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const table = lines('block_matrices.tsv').map((l) => l.split('\t'))
const converted = lines('block_matrices.txt')
if (table.length !== converted.length) throw new Error(`行の数が違う: ${table.length} と ${converted.length}`)
for (const [k, r] of table.entries()) {
  const got = r[2].split(';;').map((t) => flat(latexToSetText(t))).join(' ; ')
  if (got !== flat(converted[k])) throw new Error(`${r[0]} 番\n    結果: ${got}\n    期待: ${converted[k]}`)
}
console.log(`latexBlockMatrices.test.ts: ok（文 ${table.length} 個）`)
