// 文書 37 の LN9 の書き方の読み方。答えの表 core/tests/data/linear_rest.tsv の行が、計算エンジンのテスト（core/tests/linear_rest.rs）が読む
// linear_rest.txt と同じに変換されることと、もう決めた行列の名前が左の等式に、新しい行の印（views/lineMark.ts）が付くこと
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'
import { withLineMark } from './views/lineMark.ts'

let failures = 0
const R = String.raw
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

const marked = (latex: string) => withLineMark(undefined, '', latex)?.line === true
for (const t of ['A=LU', 'A=PDP^{-1}', R`A=Q\Lambda Q^{\mathsf T}`, R`\Lambda=P^{-1}AP`, 'A=A^{T}', 'b=Ax', R`A_1=2I+\begin{pmatrix}0&1\\1&0\end{pmatrix}`, 'M_{14}=1', 'A=B']) check(`${t} の印`, marked(t), true)
// ふつうの定義・スライダー・曲線の行には付けない（保存する中身を増やさない）
for (const t of [R`A=\begin{pmatrix}2&1\\1&2\end{pmatrix}`, R`A=\begin{pmatrix}a&b\\c&d\end{pmatrix}`, 'a=2', 'y=x^2', R`r=1+\cos\theta`, 'a=2b', 'f(x)=Ax', 'A=3', 'M_1=2']) check(`${t} の印`, marked(t), false)
// 前に保存した行は、開いただけでは印が付かない
check('保存した行', withLineMark(undefined, 'A=LU', 'A=LU'), undefined)

const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const table = lines('linear_rest.tsv').map((l) => l.split('\t'))
const converted = lines('linear_rest.txt')
check('行の数', table.length, converted.length)
for (const [k, r] of table.entries()) check(`${r[0]} 番`, r[2].split(';;').map((t) => flat(latexToSetText(t))).join(' ; '), converted[k].split(' ; ').map(flat).join(' ; '))
const count = (t: string) => table.filter((r) => r[3] === t).length
check('真と偽の数がほぼ同じ', Math.abs(count('真') - count('偽')) <= table.length * 0.15, true)

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`latexLinearRest.test.ts: ok（文 ${table.length} 個）`)
