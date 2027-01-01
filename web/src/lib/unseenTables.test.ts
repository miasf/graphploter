// 初めて見る式の表（core/tests/data/unseen.tsv・first_sight_pairs.tsv）の LaTeX が、今の変換で .txt と同じ文になるか
// 表か変換を直したら `node --experimental-strip-types --no-warnings src/lib/unseenTables.test.ts --write` で .txt を作り直す
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { dirname, join } from 'node:path'
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { fileURLToPath } from 'node:url'

declare const process: { argv: string[] }

// 台本は型の検査の外（core/）なので、行き先を式で渡して読む
const { make } = await import(new URL('../../../core/scripts/rows/tables.mjs', import.meta.url).href)
const data = join(dirname(fileURLToPath(import.meta.url)), '../../../core/tests/data')
let wrong = 0
for (const name of ['unseen', 'first_sight_pairs', 'unseen_third', 'unseen_third_pairs']) {
  const { rows } = await make({ only: new RegExp(`^${name}\\.tsv$`) })
  const texts = (rows as { text: string; how: string; source: string }[]).map((r) => {
    if (r.how === '読めない') throw new Error(`変換できない行: ${r.source}（${r.text}）`)
    return r.text
  })
  const path = join(data, `${name}.txt`)
  if (process.argv.includes('--write')) writeFileSync(path, `${texts.join('\n')}\n`)
  const old = existsSync(path) ? (readFileSync(path, 'utf8') as string).replaceAll('\r', '').trimEnd().split('\n') : []
  if (old.length !== texts.length) {
    wrong++
    console.error(`${name}.txt の行の数が違う: ${old.length} → ${texts.length}`)
  }
  texts.forEach((t, k) => {
    if (old[k] === t) return
    wrong++
    console.error(`${name} ${k + 1} 行め\n    表 ${old[k]}\n    今 ${t}`)
  })
}
if (wrong > 0) throw new Error(`${wrong} 個`)
console.log('unseenTables: ok')
