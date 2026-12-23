// 文（量化の入った真偽の行）の読み方（文書 31 の LF1）。目標の文の表 core/tests/data/statements.tsv が全部変換できることと、頭の書き方ごとの形
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'

let failures = 0
const R = String.raw
const read = (latex: string) => {
  try {
    return latexToSetText(latex).replace(/\s+/g, ' ').trim()
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
const check = (latex: string, want: string) => {
  const got = read(latex)
  if (got === want) return
  failures++
  console.log(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
}
// 範囲を不等式で
check(R`\forall\varepsilon>0\,\exists\delta>0\left(\delta<\varepsilon\right)`, '@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) {delta} < {varepsilon}')
check(R`\forall\varepsilon>0,\exists\delta>0,\delta<\varepsilon`, '@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) {delta} < {varepsilon}')
check(R`\forall\varepsilon>0\exists\delta>0:\delta<\varepsilon`, '@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) {delta} < {varepsilon}')
check(R`\forall a\le2\left(a<3\right)`, '@forall(a∈(-∞,2]) a<3')
check(R`\forall a<b+1,a<3`, '@forall(a∈(-∞,b+1)) a<3')
check(R`\forall h\ne0\left(h^2>0\right)`, '@forall(h∈ℝ∖⦃0⦄) h^(2)>0')
check(R`\forall a,b>0\left(a+b>0\right)`, '@forall(a∈(0,∞)) @forall(b∈(0,∞)) a+b>0')
// 端に括弧や分数が入っても、文を包む括弧と取り違えない
check(R`\forall a>\frac{1}{2}\left(b+1\right)\left(a>0\right)`, '@forall(a∈(((1)/(2))(b+1),∞)) a>0')
// 番号の文字は整数
check(R`\exists N\ge1\,\forall n>N\left(n>1\right)`, '@exists(N∈ℤ∩[1,∞)) @forall(n∈ℤ∩(N,∞)) n>1')
// ただ 1 つ・無い
check(R`\exists!a\in\mathbb R\left(a^3=8\right)`, '@unique(a) a^(3)=8')
check(R`\exists!a>0,a^2=4`, '@unique(a∈(0,∞)) a^(2)=4')
check(R`\nexists a>0,a^2=-1`, '¬ @exists(a∈(0,∞)) a^(2)=-1')
// 今までの頭はそのまま
check(R`\forall a\in\left[0,1\right],x<a`, '@forall(a,0,1) x<a')
check(R`\exists a\in\left(0,1\right],\forall b\in\mathbb Z:a<b`, '@exists(a∈(0,1]) @forall(b∈ℤ) a<b')

const lines: string[] = readFileSync(new URL('../../../core/tests/data/statements.tsv', import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
// 計算エンジンの答え合わせ（core/tests/statements.rs）が使う、直した行。今の変換と違ったら作り直す
const converted: string[] = readFileSync(new URL('../../../core/tests/data/statements.txt', import.meta.url), 'utf8').split(/\r?\n/).filter(Boolean)
if (lines.length < 140 || lines.length !== converted.length) throw new Error(`表の行が ${lines.length} 個、直した行が ${converted.length} 個`)
for (const [k, l] of lines.entries()) {
  const [n, , rows] = l.split('\t')
  const now = rows.split(';;').map(read).join(' ; ')
  if (now !== converted[k].split(' ; ').map((t) => t.replace(/\s+/g, ' ').trim()).join(' ; ')) {
    failures++
    console.log(`NG  ${n} 番: statements.txt と違う\n    今: ${now}\n    表: ${converted[k]}`)
  }
  const bad = rows.split(';;').map(read).filter((t) => t.startsWith('誤り'))
  if (bad.length === 0) continue
  failures++
  console.log(`NG  ${n} 番: ${bad.join(' / ')}`)
}
if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('latexStatements.test.ts: ok')
