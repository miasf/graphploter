// 教科書の定義の式のままの行（担当 dg4。条件つきの不等式・三角形・複素解析・変換・集合と位相）: 答えの表 core/tests/data/analytic_forms.tsv の行が、
// 計算エンジンのテスト（core/tests/analytic_forms.rs）が読む analytic_forms.txt と同じに変換されること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

let failures = 0
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/)
const rows = read('analytic_forms.tsv').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
const texts = read('analytic_forms.txt').filter((l) => l)
if (texts.length !== rows.length) throw new Error(`行の数が違う: ${rows.length} と ${texts.length}`)
rows.forEach(([n, , latex], k) => {
  const got = latex.split(';;').map((l) => flat(latexToSetText(l))).join(' ; ')
  if (got === texts[k]) return
  failures++
  console.log(`NG  ${n} 番\n    結果: ${got}\n    期待: ${texts[k]}`)
})

if (failures > 0) throw new Error(`latexAnalyticForms: ${failures} 個失敗`)
console.log(`latexAnalyticForms: すべて成功（文 ${rows.length} 個）`)
