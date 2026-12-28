// 集合の書き方の残り（添えた補集合・場合分けの集合の列・平行移動して入る点など）の読み。計算エンジンの側は core/tests/set_writings.rs。
// 答えの表 core/tests/data/set_writings.tsv の行が、計算エンジンのテストの読む set_writings.txt と同じに変換されることも見る。実行: npm test
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'
import { usedAsSet } from './views/setUse.ts'

const R = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.error(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const flat = (t: string) => t.replace(/\s+/g, '')
const read = (f: (s: string) => string, latex: string) => {
  try {
    return flat(f(latex))
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}
const both = (latex: string, want: string) => {
  check(latex, read(latexToSetText, latex), want)
  check(`${latex}（保存した行）`, read(latexToText, latex), want)
}

// 全体を添えた補集合の記号
both(R`\complement_XA`, '∁_(X)A')
both(R`\complement_{X}(A\cup B)`, '∁_(X)(A∪B)')
both(R`\complement_{\mathbb R}\mathbb Q`, '∁_(ℝ)ℚ')
// 添字の無い補集合は、前のまま
both(R`\complement A`, '∁A')

// 条件の後ろに書いた、範囲の無い ∀x（条件の無い ∀x と、範囲のある ∀x は前のまま）
both(R`x^\top Ax\ge0\ \forall x`, 'x^(T)Ax>=0@forall(x)')
both(R`x^\top Ax\ge0\ \forall x\in\mathbb R^n`, 'x^(T)Ax>=0@forall(x∈ℝ^(n))')
check('範囲も中身も無い ∀x', read(latexToText, R`\forall x`).startsWith('誤り: '), true)

// (0, 5) と書いた A を、⊖ と添えた補集合の相手なら開区間と読む
for (const row of [R`A\ominus B`, R`B\ominus A`, R`A^{c_X}`, R`A^{c_{\mathbb R}}`, R`\complement_XA`, R`\complement_{\mathbb R}A`]) check(`${row} の A`, usedAsSet('A', [row]), true)
check('自分で決めた演算の点', usedAsSet('u', [R`u\ominus v`]), false)

const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
let count = 0
for (const name of ['set_writings', 'set_writings_ways']) {
  const table = lines(`${name}.tsv`).map((l) => l.split('\t'))
  const converted = lines(`${name}.txt`)
  count += table.length
  check(`${name} の行の数`, table.length, converted.length)
  for (const [k, r] of table.entries()) check(`${name} の ${r[0]} 番`, r[2].split(';;').map((t) => read(latexToSetText, t)).join(';'), flat(converted[k]))
}

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`latexSetWritings.test.ts: ok（文 ${count} 個）`)
