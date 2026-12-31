// 決めていない関数・場・条件の行の公式（担当 ka2）: 答えの表 core/tests/data/any_function.tsv の行が、計算エンジンのテスト
// （core/tests/any_function_table.rs）が読む any_function.txt と同じに変換されること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

let failures = 0
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/)
const rows = read('any_function.tsv').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
const texts = read('any_function.txt').filter((l) => l)
if (texts.length !== rows.length) throw new Error(`行の数が違う: ${rows.length} と ${texts.length}`)
rows.forEach(([n, , latex], k) => {
  const got = latex.split(';;').map((l) => flat(latexToSetText(l))).join(' ; ')
  if (got === texts[k]) return
  failures++
  console.log(`NG  ${n} 番\n    結果: ${got}\n    期待: ${texts[k]}`)
})

if (failures > 0) throw new Error(`latexAnyFunction: ${failures} 個失敗`)
console.log(`latexAnyFunction: すべて成功（文 ${rows.length} 個）`)
