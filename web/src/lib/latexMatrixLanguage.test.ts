// 行列の式の書き方（文書 37 の LN1）の読み方。答えの表 core/tests/data/matrix_language.tsv の行が、計算エンジンのテスト（core/tests/matrix_language.rs）が
// 読む matrix_language.txt と同じに変換されることと、書き方ごとの形
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'

let failures = 0
const R = String.raw
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const read = (latex: string, of = latexToSetText) => {
  try {
    return flat(of(latex))
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
// 新しく打った行の文と、保存した行の文の両方で
const row = (latex: string, want: string) => {
  check(`${latex}（新しい行）`, read(latex), want)
  check(`${latex}（保存した行）`, read(latex, latexToText), want)
}

// 式の後ろの添字: コンマで分けたもの・全部（:）・選んだ番号
row(R`(AB)_{1,2}`, '@submat(AB,1,2)')
row(R`\left(A^{-1}B\right)_{i,j}`, '@submat(A^(-1)B,i,j)')
row(R`(A)_{:,2}`, '@submat(A,0,2)')
row(R`A_{2,:}`, '@submat(A,2,0)')
row(R`2A_{:,1}+B_{:,2}`, '2 @submat(A,0,1) + @submat(B,0,2)')
row(R`C_{\{1,3\},\{1,2\}}`, '@submat(C,[1,3],[1,2])')
row(R`C_{\left\{1,3\right\},:}`, '@submat(C,[1,3],0)')
row(R`(A)_{:,2}^{\mathsf T}`, '@submat(A,0,2) ^(T)')
row(R`A_{2,:}^{\mathsf T}`, '@submat(A,2,0) ^(T)')
// コンマの無いものは、計算エンジンが値を見て決める
row(R`(A^3)_{12}`, '@falling(A^(3),12)')
row(R`(n)_{r}`, '@falling(n,r)')
// ほかの添字は、今までのまま
row(R`A_{1,2}`, 'A_(1,2)')
row(R`(x_i^{j-1})_{1\le i,j\le n}`, '@matrixof(i,1,n;j,1,n)(x_(i)^(j-1))')
row(R`a_{n}`, 'a_(n)')

// 成分が全部 1 のベクトル
row(R`A\mathbf 1`, 'A {ones}')
row(R`A\mathbf{1}=\mathbf{1}`, 'A {ones} = {ones}')
row(R`A^{2}\mathbf 1`, 'A^(2) {ones}')
row(R`\mathbf 1^{\mathsf T}u`, '{ones} ^(T)u')
row(R`\mathbf 1^\top\mathbf 1`, '{ones} ^(T) {ones}')
row(R`I-\frac{\mathbf 1\mathbf 1^{T}}{n}`, 'I-(({ones} {ones} ^(T))/(n))')
// 数の 1・指示関数のまま
row(R`\mathbf 1+x`, '1 +x')
row(R`2\mathbf{1}`, '2 1')
row(R`\mathbf{1}_A`, '{one_A}')

// 逆の転置・成分ごとのべき
for (const t of [R`A^{-\mathsf T}`, R`A^{-\top}`, 'A^{-T}']) row(t, 'A^(-T)')
row(R`A^{\circ2}`, 'A^(∘2)')
row(R`\operatorname{vec}(A)`, '{vec} (A)')

const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const table = lines('matrix_language.tsv').map((l) => l.split('\t'))
const converted = lines('matrix_language.txt')
check('行の数', table.length, converted.length)
for (const [k, r] of table.entries()) check(`${r[0]} 番`, r[2].split(';;').map((t) => read(t)).join(' ; '), converted[k].split(' ; ').map(flat).join(' ; '))
const count = (t: string) => table.filter((r) => r[3] === t).length
check('真と偽の数がほぼ同じ', Math.abs(count('真') - count('偽')) <= table.length * 0.1, true)

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`latexMatrixLanguage.test.ts: ok（文 ${table.length} 個）`)
