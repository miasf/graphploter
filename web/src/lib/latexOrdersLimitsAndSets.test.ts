// 数列と極限・重複度・集合の行（担当 rx1）: 答えの表 core/tests/data/orders_limits_and_sets.tsv の行が、計算エンジンのテスト
// （core/tests/orders_limits_and_sets.rs）が読む orders_limits_and_sets.txt と同じに変換されること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

let failures = 0
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/)
const rows = read('orders_limits_and_sets.tsv').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
const texts = read('orders_limits_and_sets.txt').filter((l) => l)
if (texts.length !== rows.length) throw new Error(`行の数が違う: ${rows.length} と ${texts.length}`)
rows.forEach(([n, , latex], k) => {
  const got = latex.split(';;').map((l) => flat(latexToSetText(l))).join(' ; ')
  if (got === texts[k]) return
  failures++
  console.log(`NG  ${n} 番\n    結果: ${got}\n    期待: ${texts[k]}`)
})

if (failures > 0) throw new Error(`latexOrdersLimitsAndSets: ${failures} 個失敗`)
console.log(`latexOrdersLimitsAndSets: すべて成功（文 ${rows.length} 個）`)
