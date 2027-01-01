// 極限・級数・微積分の公式の表（core/tests/data/analysis_formulas.tsv）: 3 列目の LaTeX を打つと、2 列目の計算エンジンの文が届くか。
// 前の行のうち、定義でない条件の行（a_n→α・a>0・x=a(t−sin t)）は、views/premiseRows.ts が渡すものだけが 2 列目にある
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { readFileSync } from 'node:fs'
import { premiseRowsFor } from './views/premiseRows.ts'
import { rowText, withLineMark } from './views/lineMark.ts'

const table: string = readFileSync(new URL('../../../core/tests/data/analysis_formulas.tsv', import.meta.url), 'utf8')
const tight = (s: string) => s.replace(/\s+/g, ' ').trim()
let bad = 0
let count = 0
for (const line of table.split('\n')) {
  if (line === '' || line.startsWith('#')) continue
  const [, engine, latex] = line.split('\t')
  count++
  const rows = latex.split(';;').map((t: string) => rowText(t.trim(), withLineMark(undefined, '', t.trim())))
  const want = engine.split(' ; ').filter((r: string) => !r.startsWith('$'))
  // 最後の行の文
  if (tight(rows.at(-1)!) !== tight(want.at(-1)!)) {
    bad++
    console.log(`NG  ${latex}\n    結果: ${tight(rows.at(-1)!)}\n    表:   ${tight(want.at(-1)!)}`)
    continue
  }
  // 表にある条件の行が、渡る行か、名前を決める行か
  const given = premiseRowsFor(rows, rows.length - 1, new Set()).map((k) => tight(rows[k]))
  for (const r of want.slice(0, -1).map(tight)) {
    if (given.includes(r) || /^(?:[a-zA-Z]|[a-zA-Z]_\([^)]*\)|[a-zA-Z]_\([^)]*\)\(x\)|[a-zA-Z]\(x\)|[a-zA-Z]_\d+=.*[a-zA-Z]_\(n\+1\)|[A-Z]'\(x\)) ?=/.test(r) || /^[a-z]_1=/.test(r)) continue
    bad++
    console.log(`NG  ${latex}: 条件の行が渡らない: ${r}`)
  }
}
if (bad > 0) throw new Error(`${bad} 件失敗`)
console.log(`analysisFormulas: ${count} 行 ok`)
