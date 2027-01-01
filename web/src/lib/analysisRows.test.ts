// 数値解析・最適化・グラフ・情報の行の表 core/tests/data/analysis_rows.tsv が、今の変換で core/tests/data/analysis_rows.txt と同じ文になること。
// 計算エンジンの答え合わせ（core/tests/analysis_rows.rs）が .txt を使う。変換を変えたら、この 1 つの命令で作り直す:
//   node --experimental-strip-types --no-warnings src/lib/analysisRows.test.ts --write
// @ts-ignore node の型を入れていない
import { readFileSync, writeFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

const at = (name: string) => new URL(`../../../core/tests/data/${name}`, import.meta.url)
const lines: string[] = readFileSync(at('analysis_rows.tsv'), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
/** 条件の行 `n=100`・`x_0=1` は、画面ではスライダー（`$n=100`・`$x0=1`） */
const SLIDER = /^(?:[A-Za-z]|\{[a-z]+\})(?:_\d)?\s*=\s*-?[\d.]+$/
const now = lines.map((l) => {
  const rows = l.split('\t')[2].split(';;').map((r) => {
    try {
      return latexToSetText(r).replace(/\s+/g, ' ').trim()
    } catch (e) {
      return `誤り: ${(e as Error).message}`
    }
  })
  return rows.map((r, k) => (k < rows.length - 1 && SLIDER.test(r) ? `$${r.replace(/[{}\s_]/g, '')}` : r)).join(' ; ')
})
declare const process: { argv: string[] }
if (process.argv.includes('--write')) {
  writeFileSync(at('analysis_rows.txt'), now.join('\n') + '\n')
  console.log(`${now.length} 行を書いた`)
} else {
  const kept: string[] = readFileSync(at('analysis_rows.txt'), 'utf8').split(/\r?\n/).filter(Boolean)
  if (kept.length !== lines.length) throw new Error(`表の行が ${lines.length} 個、直した行が ${kept.length} 個`)
  const bad = now.flatMap((t, k) => (t === kept[k] && !t.includes('誤り: ') ? [] : [`${lines[k].split('\t')[0]}\n    今: ${t}\n    表: ${kept[k]}`]))
  if (bad.length > 0) throw new Error(`${bad.length} 行が違う:\n${bad.join('\n')}`)
  console.log('analysisRows.test.ts: ok')
}
