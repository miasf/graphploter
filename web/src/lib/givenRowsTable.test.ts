// 上の行を条件にした主張の表（core/tests/data/given_rows.tsv）: LaTeX が今の変換で given_rows.txt と同じ文になるか、条件の行が画面でも下の行に渡るか
// 表を直したら `node --experimental-strip-types --no-warnings src/lib/givenRowsTable.test.ts --write` で .txt を作り直す
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { readFileSync, writeFileSync } from 'node:fs'
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { dirname, join } from 'node:path'
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { fileURLToPath } from 'node:url'
import { latexToSetText, latexToText } from './latex.ts'
import { functionDefinitionName, sequenceDefinitionName } from './params.ts'
import { halfPremisesFor, isHalfPremise } from './views/halfKnown.ts'
import { isPremiseRow, premiseRowsFor } from './views/premiseRows.ts'

declare const process: { argv: string[] }

const data = join(dirname(fileURLToPath(import.meta.url)), '../../../core/tests/data')
const read = (name: string) => (readFileSync(join(data, name), 'utf8') as string).replaceAll('\r', '').split('\n').filter((l) => l !== '' && !l.startsWith('#'))
const tight = (s: string) => s.replace(/\s/g, '')
/** 値だけの行 a=2（スライダー） */
const VALUE = /^(?:[a-zA-Z](?:_\d+)?|\{[a-z]{2,7}\})=-?[0-9.]+$/
/** 定義・分布として渡る行 */
const defines = (s: string) => s.includes('∼') || sequenceDefinitionName(s) !== null || functionDefinitionName(s) !== null || /^(?:[A-Za-z]|\{\w+\})(?:_\([a-z]+\)(?:\^\(2\))?)?=/.test(tight(s))

const wrong: string[] = []
const texts: string[] = []
const table = read('given_rows.tsv')
for (const line of table) {
  const [number, , latex] = line.split('\t')
  for (const convert of [latexToSetText, latexToText]) {
    const rows = latex.split(' ;; ').map((l) => convert(l).replace(/\s+/g, ' ').trim())
    const last = rows.length - 1
    const slider = (r: string, k: number) => k < last && VALUE.test(tight(r))
    if (convert === latexToSetText) texts.push(rows.map((r, k) => (slider(r, k) ? `$${tight(r).replace(/[{}_]/g, '')}` : r)).join(' ; '))
    // 画面のスライダーの名前の集合には、スライダーでない行の空の名前も入る
    const values = new Set(['', ...rows.filter(slider).map((r) => tight(r).split('=')[0].replace(/[{}_]/g, ''))])
    const given = premiseRowsFor(rows, last, values)
    const lost = rows.slice(0, last).filter((r, k) => !given.includes(k) && !slider(r, k) && !defines(r))
    if (lost.length > 0) wrong.push(`${number} 渡らない条件: ${latex}\n    ${lost.join(' ;; ')}`)
    for (const k of given) if (!isPremiseRow(rows[k])) wrong.push(`${number} 条件になりうる行と見ていない: ${rows[k]}`)
  }
}
if (process.argv.includes('--write')) writeFileSync(join(data, 'given_rows.txt'), `${texts.join('\n')}\n`)
read('given_rows.txt').forEach((t, k) => t !== texts[k] && wrong.push(`変換: ${table[k]}\n    表 ${t}\n    今 ${texts[k]}`))
if (read('given_rows.txt').length !== texts.length) wrong.push('given_rows.txt の行の数が違う')

// 渡さない行: 決めた名前だけでつながる行・別の文字の行・どの文字にも値のある行
const R = String.raw
for (const [rows, want, values] of [
  [[R`A=\{1,2\}`, R`A\subset B`, R`A\cap B=A`], '1'],
  [[R`A=\{1,2\}`, R`A\subset C`, R`A\cap B=A`], ''],
  [[R`A=\{1,2\}`, R`A\subset C`, R`C\subset B`, R`1\in B`], '1,2'],
  [[R`A=\{1,2\}`, R`B=\{1,2,3\}`, R`A\subset B`, R`A\cap B=A`], ''],
  [[R`A=\{1,2\}`, R`x\in A`, R`A\subset B`, R`x\in B`], '1,2'],
  [[R`b>a`, R`b^2>4`], '0', ['a']],
  [[R`c>a`, R`b^2>4`], '', ['a']],
  [[R`a+b=c`, R`c-b=2`], '0', ['a']],
  [[R`b>a`, R`b^2>4`], '', ['a', 'b']],
  [[R`y_i=ax_i+b`, R`c>0`, R`\bar y=a\bar x+b`], ''],
] as [string[], string, string[]?][]) {
  for (const convert of [latexToSetText, latexToText]) {
    const got = halfPremisesFor(rows.map((r) => convert(r)), rows.length - 1, new Set(['', ...(values ?? [])])).join(',')
    if (got !== want) wrong.push(`${rows.join(' ; ')}: ${got} → ${want}`)
  }
}
for (const [latex, want] of [[R`A\subset B`, true], [R`b>a`, true], [R`y=x^2`, false], [R`x^2+y^2=1`, false], [R`r=1+\cos\theta`, false]] as const) {
  if (isHalfPremise(latexToText(latex)) !== want) wrong.push(`条件になりうる行か: ${latex} → ${want}`)
}
if (wrong.length > 0) throw new Error(`${wrong.length} 個:\n${wrong.join('\n')}`)
console.log(`givenRowsTable: ok（${table.length} 行）`)
