// 定義の式をそのまま書いた行（確率と統計・漸化式・離散数学・数論・環と群）の読み方。答えの表 core/tests/data/defined_*.tsv の行が、
// 計算エンジンのテスト（core/tests/defined_rows.rs）が読む defined_*.txt と同じに変換されることと、足した書き方ごとの形
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

let failures = 0
const R = String.raw
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const read = (latex: string) => {
  try {
    return flat(latexToSetText(latex))
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
const check = (name: string, got: unknown, want: unknown) => {
  if (got === want) return
  failures++
  console.log(`NG  ${name}\n    結果: ${got}\n    期待: ${want}`)
}

// 第 2 種スターリング数の波括弧は、どの書き方でも同じ文
const stirling = read(R`\operatorname{stirling}(n,k)=1`)
for (const t of [R`\left\{{n\atop k}\right\}=1`, R`{n\brace k}=1`, R`\begin{Bmatrix}n\\k\end{Bmatrix}=1`]) check(t, read(t), stirling)
// 第 1 種（符号なし）。2×1 の行列は、そのまま
const first = read(R`\operatorname{stirlingFirst}(n,k)=1`)
for (const t of [R`\left[{n\atop k}\right]=1`, R`{n\brack k}=1`, R`\left[n\atop k\right]=1`]) check(t, read(t), first)
// 1 つの元の集合・場合分けの波括弧は、そのまま
check('集合', read(R`\left\{n\right\}`), '⦃n⦄')
// 書き並べた範囲の終わりが式のとき
check('範囲', read(R`\forall k\in\left\{1,\dots,p-1\right\}\left(k<p\right)`), '@forall(k∈(ℤ∩[1,p-1])) k<p')

const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
let total = 0
for (const name of ['probability', 'recurrences', 'counting', 'numbers', 'groups', 'more']) {
  const table = lines(`defined_${name}.tsv`).map((l) => l.split('\t'))
  const converted = lines(`defined_${name}.txt`)
  check(`${name} の行の数`, table.length, converted.length)
  for (const [k, r] of table.entries()) check(`${name} ${r[0]} 番`, r[2].split(';;').map(read).join(' ; '), converted[k])
  total += table.length
}
if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`latexDefined.test.ts: ok（文 ${total} 個）`)
