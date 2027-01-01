// 宣言の行を条件にした主張の表（core/tests/data/declaration_rows.tsv）: LaTeX が今の変換で declaration_rows.txt と同じ文になるか、宣言の行が画面でも下の行に渡るか
// 表を直したら `node --experimental-strip-types --no-warnings src/lib/declarationRowsTable.test.ts --write` で .txt を作り直す
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { readFileSync, writeFileSync } from 'node:fs'
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { dirname, join } from 'node:path'
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { fileURLToPath } from 'node:url'
import { latexToSetText, latexToText } from './latex.ts'
import { isPremiseRow, premiseRowsFor } from './views/premiseRows.ts'

declare const process: { argv: string[] }

const data = join(dirname(fileURLToPath(import.meta.url)), '../../../core/tests/data')
const read = (name: string) => (readFileSync(join(data, name), 'utf8') as string).replaceAll('\r', '').split('\n').filter((l) => l !== '' && !l.startsWith('#'))
const tight = (s: string) => s.replace(/\s/g, '')
/** 値だけの行 a=2（スライダー） */
const VALUE = /^(?:[a-zA-Z]|\{?[a-z]{2,7}\}?)=-?[0-9.]+$/
/** 前提でなく、名前を決める行として渡る行（n∈ℕ の元・円 C・行列）と、無くても答えの同じ f:X→Y */
const defines = (s: string) => /^f\(x\)=|^[a-z]∈[ℝℤℕ]$|^[A-Z]=⦃|^[A-Z](?:,[A-Z])*∈M_|^[a-z]:[A-Z]→[A-Z]$|^[a-z](?:,[a-z])+∈[ℤℕ]$/.test(tight(s))

const wrong: string[] = []
const texts: string[] = []
const table = read('declaration_rows.tsv')
for (const line of table) {
  const [number, , latex, want] = line.split('\t')
  for (const convert of [latexToSetText, latexToText]) {
    const rows = latex.split(' ;; ').map((l) => convert(l).replace(/\s+/g, ' ').trim())
    const last = rows.length - 1
    const slider = (r: string, k: number) => k < last && VALUE.test(tight(r))
    if (convert === latexToSetText) texts.push(rows.map((r, k) => (slider(r, k) ? `$${tight(r).replace(/[{}_]/g, '')}` : r)).join(' ; '))
    const values = new Set(['', ...rows.filter(slider).map((r) => tight(r).split('=')[0].replace(/[{}_]/g, ''))])
    const given = premiseRowsFor(rows, last, values)
    // 28・115 番は、宣言を使わない主張
    const lost = rows.slice(0, last).filter((r, k) => !given.includes(k) && !slider(r, k) && !defines(r))
    if (lost.length > 0 && !['28', '115'].includes(number)) wrong.push(`${number}（${want}） 渡らない宣言: ${latex}\n    ${lost.join(' ;; ')}`)
    for (const k of given) if (!isPremiseRow(rows[k])) wrong.push(`${number} 条件になりうる行と見ていない: ${rows[k]}`)
  }
}
if (process.argv.includes('--write')) writeFileSync(join(data, 'declaration_rows.txt'), `${texts.join('\n')}\n`)
const kept = read('declaration_rows.txt')
kept.forEach((t, k) => t !== texts[k] && wrong.push(`変換: ${table[k]}\n    表 ${t}\n    今 ${texts[k]}`))
if (kept.length !== texts.length) wrong.push('declaration_rows.txt の行の数が違う')
if (wrong.length > 0) throw new Error(`${wrong.length} 個:\n${wrong.join('\n')}`)
console.log(`declarationRowsTable: ok（${table.length} 行）`)
