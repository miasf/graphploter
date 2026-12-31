// 文字の入った級数・無限積・極限と、決めていない数列の和の行（担当 ka1）: 答えの表 core/tests/data/letters_in_series.tsv の行が、計算エンジンのテスト
// （core/tests/letters_in_series.rs）が読む letters_in_series.txt と同じに変換されること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

let failures = 0
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/)
const rows = read('letters_in_series.tsv').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
const texts = read('letters_in_series.txt').filter((l) => l)
if (texts.length !== rows.length) throw new Error(`行の数が違う: ${rows.length} と ${texts.length}`)
rows.forEach(([n, , latex], k) => {
  const got = latex.split(';;').map((l) => flat(latexToSetText(l))).join(' ; ')
  if (got === texts[k]) return
  failures++
  console.log(`NG  ${n} 番\n    結果: ${got}\n    期待: ${texts[k]}`)
})

if (failures > 0) throw new Error(`latexLettersInSeries: ${failures} 個失敗`)
console.log(`latexLettersInSeries: すべて成功（文 ${rows.length} 個）`)
