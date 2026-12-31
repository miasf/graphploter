// 後ろに書いた番号の範囲（trailingRange.ts）: 前に ∀ を書いた文と同じ計算エンジンの文になるか・図の範囲と定義は変えないか
import { latexToSetText } from './latex.ts'

let failures = 0
const same = (written: string, want: string) => {
  const [a, b] = [written, want].map((t) => latexToSetText(t).replace(/\s+/g, ''))
  if (a === b) return
  failures++
  console.log(`NG  ${written}\n    結果: ${a}\n    期待: ${b}`)
}
const R = String.raw
const SUM = R`\sum_{k=1}^nk^2=\frac{n(n+1)(2n+1)}6`
for (const range of [R`(n\in\mathbb N)`, R`(n\in\mathbb{N})`, R`(\forall n\in\mathbb N)`, R`\left(n\in\mathbb N\right)`]) {
  same(R`${SUM}\ ${range}`, R`\forall n\in\mathbb N,\ ${SUM}`)
  same(R`${SUM}\quad${range}`, R`\forall n\in\mathbb N,\ ${SUM}`)
}
for (const range of [R`(n=1,2,\dots)`, R`(n=1,2,3,\ldots)`, R`(n=1,2,3,\cdots)`]) same(R`${SUM}\quad${range}`, R`\forall n\in\mathbb Z_{\ge1},\ ${SUM}`)
same(R`2^n>n\quad(n=0,1,2,\dots)`, R`\forall n\in\mathbb Z_{\ge0},\ 2^n>n`)
same(R`(1+x)^n\ge1+nx\ (x\ge-1,\ n\in\mathbb N)`, R`\forall x\ge-1,\ \forall n\in\mathbb N,\ (1+x)^n\ge1+nx`)
same(R`(1+x)^n\ge1+nx\quad(\forall x\ge-1,\ \forall n\in\mathbb N)`, R`\forall x\ge-1,\ \forall n\in\mathbb N,\ (1+x)^n\ge1+nx`)
same(R`\binom{m+n}n=\binom{m+n}m\ (m,n\in\mathbb N)`, R`\forall m,n\in\mathbb N,\ \binom{m+n}n=\binom{m+n}m`)
same(R`n^2\ge n\ (n\in\mathbb Z)`, R`\forall n\in\mathbb Z,\ n^2\ge n`)
same(R`a_n<a_{n+1}\quad(n=1,2,3,\dots)`, R`\forall n\in\mathbb Z_{\ge1},\ a_n<a_{n+1}`)
same(R`a_n\longrightarrow1\quad\text{as }n\to\infty`, R`a_n\to1\ (n\to\infty)`)

// 変えない行: 図の範囲・定義・漸化式・引数の括弧
const kept = (written: string) => {
  const out = latexToSetText(written)
  if (!out.includes('@forall(')) return
  failures++
  console.log(`NG  ${written} を ∀ の文にした: ${out}`)
}
for (const row of [
  R`x+\frac1x\ge2\ (x>0)`,
  R`x^2\ge0\ (x\in\mathbb R)`,
  R`f(x)=x^2\ (x\in\mathbb R)`,
  R`a_n=\frac1n\ (n\in\mathbb N)`,
  R`a_n=\frac1n\quad(n=1,2,\dots)`,
  R`a_{n+1}=2a_n+1\ (n\in\mathbb N)`,
]) kept(row)

if (failures > 0) throw new Error(`${failures} 件が違う`)
console.log('trailingRange: OK')
