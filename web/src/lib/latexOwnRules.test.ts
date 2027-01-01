// 前の番号や自分自身を使って決める定義の行（core/tests/data/own_rules.tsv）が、計算エンジンのテスト（core/tests/own_rules.rs）が読む
// own_rules.txt と同じに変換されること。変換を変えたら、この 1 つの命令で作り直す:
//   node --experimental-strip-types --no-warnings src/lib/latexOwnRules.test.ts --write
// @ts-ignore node の型を入れていない
import { readFileSync, writeFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

const at = (name: string) => new URL(`../../../core/tests/data/${name}`, import.meta.url)
const lines = (name: string): string[] => readFileSync(at(name), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const rows = lines('own_rules.tsv').map((l) => l.split('\t'))
const now = rows.map(([, , latex]) => latex.split(';;').map((l) => latexToSetText(l).replace(/\s+/g, ' ').trim()).join(' ; '))
declare const process: { argv: string[] }
if (process.argv.includes('--write')) {
  writeFileSync(at('own_rules.txt'), now.join('\n') + '\n')
  console.log(`${now.length} 行を書いた`)
} else {
  const kept = lines('own_rules.txt')
  if (kept.length !== rows.length) throw new Error(`表の行が ${rows.length} 個、直した行が ${kept.length} 個`)
  const bad = now.flatMap((t, k) => (t === kept[k] ? [] : [`${rows[k][0]} 番\n    今: ${t}\n    表: ${kept[k]}`]))
  if (bad.length > 0) throw new Error(`${bad.length} 行が違う:\n${bad.join('\n')}`)
  console.log(`latexOwnRules: すべて成功（文 ${rows.length} 個）`)
}
