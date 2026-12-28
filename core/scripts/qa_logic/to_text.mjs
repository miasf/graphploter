// 検算の表（gen.py が作る TSV: 組・期待・LaTeX の行。行は「;;」区切り、`$n=4` はスライダー）の LaTeX を、計算エンジンの文に直す。
//   node --experimental-strip-types --no-warnings to_text.mjs 表.tsv 文.txt
// 変換できない行は「変換できない: 理由」と書く
import { readFileSync, writeFileSync } from 'node:fs'
import { latexToSetText } from '../../../web/src/lib/latex.ts'

const [, , input, out] = process.argv
const text = (latex) => (latex.startsWith('$') ? latex : latexToSetText(latex).replace(/\s+/g, ' ').trim())
const lines = readFileSync(input, 'utf8').split('\n').filter(Boolean)
const done = lines.map((l) => {
  const latex = l.split('\t')[2]
  try {
    return latex.split(';;').map((r) => text(r.trim())).join(' ; ')
  } catch (e) {
    return `変換できない: ${e.message}`.replace(/\s+/g, ' ')
  }
})
writeFileSync(out, done.join('\n') + '\n')
