// 集合・論理・位相・関係の行（担当 ka3）: 答えの表 core/tests/data/sets_logic_topology.tsv の行が、計算エンジンのテスト
// （core/tests/sets_logic_topology.rs）が読む sets_logic_topology.txt と同じに変換されること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

let failures = 0
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/)
const rows = read('sets_logic_topology.tsv').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
const texts = read('sets_logic_topology.txt').filter((l) => l)
if (texts.length !== rows.length) throw new Error(`行の数が違う: ${rows.length} と ${texts.length}`)
rows.forEach(([n, , latex], k) => {
  const got = latex.split(';;').map((l) => flat(latexToSetText(l))).join(' ; ')
  if (got === texts[k]) return
  failures++
  console.log(`NG  ${n} 番\n    結果: ${got}\n    期待: ${texts[k]}`)
})

if (failures > 0) throw new Error(`latexSetsLogicTopology: ${failures} 個失敗`)
console.log(`latexSetsLogicTopology: すべて成功（文 ${rows.length} 個）`)
