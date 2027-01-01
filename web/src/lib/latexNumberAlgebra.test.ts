// 整数・組合せ・数列・群の教科書の行（担当 kc7）: 表 core/tests/data/number_algebra.tsv の行が、計算エンジンのテスト
// （core/tests/number_algebra.rs）が読む number_algebra.txt と同じに変換されることと、上に書いた条件の行が、画面で終わりの行に届くこと
// @ts-ignore node の型を入れていない
import { readFileSync, writeFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'
import { premiseRowsFor } from './views/premiseRows.ts'

let failures = 0
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/)
const rows = read('number_algebra.tsv').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
const texts = rows.map(([, , latex]) => latex.split(';;').map((l) => flat(latexToSetText(l))))
// @ts-ignore 変換を変えたときに、表を作り直す: WRITE=1 node --experimental-strip-types src/lib/latexNumberAlgebra.test.ts
if (globalThis.process?.env?.WRITE) writeFileSync(new URL('../../../core/tests/data/number_algebra.txt', import.meta.url), texts.map((t) => t.join(' ; ')).join('\n') + '\n')
const want = read('number_algebra.txt').filter((l) => l)
if (want.length !== rows.length) throw new Error(`行の数が違う: ${rows.length} と ${want.length}`)
texts.forEach((t, k) => {
  if (t.join(' ; ') === want[k]) return
  failures++
  console.log(`NG  ${rows[k][0]} 番\n    結果: ${t.join(' ; ')}\n    期待: ${want[k]}`)
})

/** 名前を決める行（定義・初項・スライダー）。ほかの行へ、いつも渡る */
const defines = (t: string) => /^[A-Za-z](?:_?\d+|_\([^()]*\))?=/.test(t.replace(/\s/g, ''))
texts.forEach((t, k) => {
  if (t.length < 2) return
  const given = new Set(premiseRowsFor(t, t.length - 1, new Set()))
  t.slice(0, -1).forEach((row, j) => {
    if (defines(row) || given.has(j)) return
    failures++
    console.log(`NG  ${rows[k][0]} 番: 条件の行「${row}」が「${t.at(-1)}」に届かない`)
  })
})

if (failures > 0) throw new Error(`latexNumberAlgebra: ${failures} 個失敗`)
console.log(`latexNumberAlgebra: すべて成功（文 ${rows.length} 個）`)
