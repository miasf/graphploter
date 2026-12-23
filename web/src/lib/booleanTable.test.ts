// 目標の対の表 core/tests/data/boolean.tsv（文書 32 の BA0）を、画面と同じ変換で計算エンジンの文にする。
// 結果は core/tests/data/boolean.txt（計算エンジンの答え合わせ core/tests/boolean_pairs.rs が使う）。今の変換と違ったら落ちるので、作り直す:
//   BOOLEAN_WRITE=1 npm test -- booleanTable
// 1 行 = 短い行（新しく打った行の文）<TAB> 定義の行（同じ）<TAB> 短い行（保存した行の文）<TAB> 定義の行（同じ）。行は ␞ 区切り、変換できない行は「!誤りの文」
// @ts-ignore node の型を入れていない
import { readFileSync, writeFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'

// @ts-ignore node の型を入れていない
const env = process.env as Record<string, string | undefined>
const at = (name: string) => new URL(`../../../core/tests/data/${name}`, import.meta.url)
const read = (convert: (l: string) => string, rows: string) =>
  rows
    .split(';;')
    .map((latex) => {
      try {
        return convert(latex).replace(/\s+/g, ' ').trim()
      } catch (e) {
        return `!${(e as Error).message}`.replace(/\s+/g, ' ')
      }
    })
    .join('␞')
const table: string[] = readFileSync(at('boolean.tsv'), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const now = table.map((l) => {
  const [, , short, long] = l.split('\t')
  return [latexToSetText, latexToText].flatMap((f) => [read(f, short), read(f, long)]).join('\t')
})

const failures: string[] = []
if (table.length < 90) failures.push(`表の行が ${table.length} 個しか無い`)
const falsy = table.filter((l) => /^(?:偽|値なし)$/.test(l.split('\t')[4])).length
if (falsy * 4 < table.length) failures.push(`偽・値なしの行が ${falsy} 個しか無い（${table.length} 個の 1/4 以上に）`)
table.forEach((l, k) => {
  const [n, step, , , , state] = l.split('\t')
  if (n !== String(k + 1)) failures.push(`${k + 1} 行目の番号が ${n}`)
  if (!/^BA\d+$/.test(step) || !/^(?:通る|まだ)$/.test(state)) failures.push(`${n} 番: 欄の形が違う（${step}・${state}）`)
  if (state === '通る' && now[k].includes('!')) failures.push(`${n} 番: 「通る」なのに変換できない\n    ${now[k]}`)
})
if (env.BOOLEAN_WRITE) writeFileSync(at('boolean.txt'), now.join('\n') + '\n')
else {
  const kept: string[] = readFileSync(at('boolean.txt'), 'utf8').split(/\r?\n/).filter(Boolean)
  now.forEach((t, k) => {
    if (t !== kept[k]) failures.push(`${k + 1} 番: boolean.txt と違う（BOOLEAN_WRITE=1 npm test -- booleanTable で作り直す）\n    今: ${t}\n    表: ${kept[k]}`)
  })
}
for (const f of failures) console.log(`NG  ${f}`)
if (failures.length > 0) throw new Error(`${failures.length} 件失敗`)
console.log('booleanTable.test.ts: ok')
