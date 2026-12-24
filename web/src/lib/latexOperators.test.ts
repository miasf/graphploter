// 数列・多項式の作用素の書き方（文書 37 の LN7）の読み方。答えの表 core/tests/data/operators.tsv の行が、計算エンジンのテスト
// （core/tests/operators.rs）が読む operators.txt と同じに変換されることと、作用素の行列の左上 [D]_4 の読み分け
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

const table: string[] = readFileSync(new URL('../../../core/tests/data/operators.tsv', import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const texts: string[] = readFileSync(new URL('../../../core/tests/data/operators.txt', import.meta.url), 'utf8').split(/\r?\n/).filter(Boolean)
check('表の行の数', texts.length, table.length)
table.forEach((l, k) => check(`表の ${k + 1} 行目`, l.split('\t')[2].split(';;').map((t) => read(t)).join(' ; '), texts[k]))

// 作用素の行列の左上
row(R`[D]_4`, '{repr} (D,4)')
row(R`\left[D\right]_{4}`, '{repr} (D,4)')
row(R`[DM-MD]_{4}`, '{repr} (DM-MD,4)')
row(R`[S\circ T]_3`, '{repr} (S∘T,3)')
row(R`A=[D]_4`, 'A= {repr} (D,4)')
// 評価の角括弧・同値類・基底の添字は、今までのまま
check('上の端のある角括弧は評価', /repr/.test(read(R`[F]_0^1`)), false)
check('式の角括弧の、上の端が無い案内', /下端と上端/.test(read(R`[x^2]_0`)), true)
row(R`[T]_{\mathcal B}`, '{repr} (T, {cal_B} )')
row(R`[a]_R`, '@class(a,R)')

console.log(failures === 0 ? '全部通過' : `${failures} 個の失敗`)
if (failures > 0) throw new Error('テストに失敗しました')
