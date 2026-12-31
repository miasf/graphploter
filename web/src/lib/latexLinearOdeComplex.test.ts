// 線型代数・微分方程式・複素数と四元数の、教科書の書き方のままの行（担当 ka4）: 答えの表 core/tests/data/linear_ode_complex.tsv の行が、
// 計算エンジンのテスト（core/tests/linear_ode_complex.rs）が読む linear_ode_complex.txt と同じに変換されること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

let failures = 0
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/)
const rows = read('linear_ode_complex.tsv').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
const texts = read('linear_ode_complex.txt').filter((l) => l)
if (texts.length !== rows.length) throw new Error(`行の数が違う: ${rows.length} と ${texts.length}`)
rows.forEach(([n, , latex], k) => {
  const got = latex.split(';;').map((l) => flat(latexToSetText(l))).join(' ; ')
  if (got === texts[k]) return
  failures++
  console.log(`NG  ${n} 番\n    結果: ${got}\n    期待: ${texts[k]}`)
})

if (failures > 0) throw new Error(`latexLinearOdeComplex: ${failures} 個失敗`)
console.log(`latexLinearOdeComplex: すべて成功（文 ${rows.length} 個）`)
