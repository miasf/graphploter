// ブロック行列の答えの表 core/tests/data/block_matrices.tsv・block_definitions.tsv の行が、計算エンジンのテスト
// （core/tests/block_matrices.rs・block_definitions.rs）が読む .txt と同じに変換されること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
for (const name of ['block_matrices', 'block_definitions']) {
  const table = lines(`${name}.tsv`).map((l) => l.split('\t'))
  const converted = lines(`${name}.txt`)
  if (table.length !== converted.length) throw new Error(`${name}: 行の数が違う: ${table.length} と ${converted.length}`)
  for (const [k, r] of table.entries()) {
    const got = r[2].split(';;').map((t) => flat(latexToSetText(t))).join(' ; ')
    if (got !== flat(converted[k])) throw new Error(`${name} の ${r[0]} 番\n    結果: ${got}\n    期待: ${converted[k]}`)
  }
  console.log(`latexBlockMatrices.test.ts: ok（${name} の文 ${table.length} 個）`)
}
