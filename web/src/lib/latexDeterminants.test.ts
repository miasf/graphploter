// 行列を動く文（文書 35 の DT2）の読み方。答えの表 core/tests/data/determinants.tsv の行が、計算エンジンのテスト（core/tests/determinant_theorems.rs）が
// 読む determinants.txt と同じに変換されることと、範囲の書き方ごとの形
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

let failures = 0
const R = String.raw
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const read = (latex: string) => {
  try {
    return flat(latexToSetText(latex))
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
const row = (latex: string, want: string) => check(latex, read(latex), want)

// 範囲の 3 つの書き方（大きさは文字でも）
row(R`\forall A\in\mathbb R^{2\times2}\left(\det A=1\right)`, '@forall(A∈ℝ^(2×2)) @det A=1')
row(R`\forall A,B\in\mathbb{R}^{m\times n},A=B`, '@forall(A∈ℝ^(m×n)) @forall(B∈ℝ^(m×n)) A=B')
row(R`\forall A\in M_2(\mathbb R)\ \det A=1`, '@forall(A∈M_2(ℝ)) @det A=1')
row(R`\forall A\in M_{2,3}(\mathbb{R}),A=O`, '@forall(A∈M_(2,3)(ℝ)) A=O')
row(R`\exists P\in M_n\left(\mathbb R\right)\left(\det P=1\right)`, '@exists(P∈M_(n)(ℝ)) @det P=1')
row(R`\forall A\in M_{10}(\mathbb R)\ \det A=1`, '@forall(A∈M_10(ℝ)) @det A=1')
// 行列を動く文の中の大文字は、実数と書いてあれば、そう届く。ほかの文は今までのまま
row(R`\forall A\in\mathbb R^{2\times2}\left(\exists C\in\mathbb R\left(A=CI\right)\right)`, '@forall(A∈ℝ^(2×2)) @exists(C∈ℝ) A=CI')
row(R`\forall A\in\mathbb R^{2\times2}\left(\exists C\left(A=CI\right)\right)`, '@forall(A∈ℝ^(2×2)) @exists(C) A=CI')
row(R`\exists C\in\mathbb R\left(C>0\right)`, '@exists(C) C>0')
row(R`\forall v\in\mathbb R^2\left(v=v\right)`, '@forall(v∈[-∞,∞]×[-∞,∞]) v=v')
// 集合の名前 M は今までどおり
row(R`\forall a\in M\left(a>0\right)`, '@forall(a∈M) a>0')
row(R`\forall a\in M_2\left(a>0\right)`, '@forall(a∈M_2) a>0')
// 並べた名前のギリシャ文字
row(R`\forall r,\theta\in\mathbb R\left(r=\theta\right)`, '@forall(r) @forall(theta) r= theta')
row(R`\forall\theta,r\in\mathbb R,r=\theta`, '@forall(theta) @forall(r) r= theta')

const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const table = lines('determinants.tsv').map((l) => l.split('\t'))
const converted = lines('determinants.txt')
check('行の数', table.length, converted.length)
for (const [k, r] of table.entries()) check(`${r[0]} 番`, r[2].split(';;').map(read).join(' ; '), converted[k].split(' ; ').map(flat).join(' ; '))
const count = (t: string) => table.filter((r) => r[3] === t).length
check('真と偽の数がほぼ同じ', Math.abs(count('真') - count('偽')) <= table.length * 0.1, true)

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`latexDeterminants.test.ts: ok（文 ${table.length} 個）`)
