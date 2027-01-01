// 真偽の表に残った行（core/tests/data/strict_left.tsv）と、その形の対の表（strict_pairs.tsv）が、計算エンジンのテスト
// （core/tests/strict_pairs.rs）の読む .txt と同じに変換されること・表の欄がそろっていること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

let failures = 0
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))

let count = 0
// [表の名前, 行の欄, 欄の数（少なくとも）]
for (const [name, col, least] of [['strict_pairs', 2, 5], ['strict_left', 1, 3]] as [string, number, number][]) {
  const table = lines(`${name}.tsv`).map((l) => l.split('\t'))
  const converted = lines(`${name}.txt`)
  check(`${name} の行の数`, table.length, converted.length)
  for (const [k, r] of table.entries()) {
    check(`${name} ${k + 1} 行目の欄の数`, r.length >= least, true)
    check(`${name} ${k + 1} 行目`, r[col].split(';;').map((t) => flat(latexToSetText(t))).join(' ; '), converted[k].split(' ; ').map(flat).join(' ; '))
  }
  count += table.length
}

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`strictRows.test.ts: ok（行 ${count}）`)
