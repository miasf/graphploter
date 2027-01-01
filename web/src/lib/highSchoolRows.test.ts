// 高校・大学初年の式の表（core/tests/data/high_school.tsv）: LaTeX が今の変換で同じ文になるか、条件の行が画面でも下の行に渡るか
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { readFileSync } from 'node:fs'
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { dirname, join } from 'node:path'
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { fileURLToPath } from 'node:url'
import { latexToText } from './latex.ts'
import { functionDefinitionName, sequenceDefinitionName } from './params.ts'
import { premiseRowsFor } from './views/premiseRows.ts'

const file = join(dirname(fileURLToPath(import.meta.url)), '../../../core/tests/data/high_school.tsv')
/** 値だけの行 a=2（スライダー） */
const VALUE = /^(?:[a-zA-Z](?:_\d+)?|\{[a-z]{2,6}\}|theta|phi)=-?[0-9.]+$/
const tight = (s: string) => s.replace(/\s/g, '')
/** 定義として渡る行（数列・集合・点・名前を付けた文も） */
const defines = (s: string) => sequenceDefinitionName(s) !== null || functionDefinitionName(s) !== null || /^(?:[A-Za-z]|\{\w+\})(?:\([^()]*\))?(?:=|⇔)/.test(tight(s))

const wrong: string[] = []
let count = 0
for (const line of (readFileSync(file, 'utf8') as string).replaceAll('\r', '').split('\n')) {
  if (line === '' || line.startsWith('#')) continue
  count++
  const [, latex, text] = line.split('\t')
  const rows = latex.split(' ;; ').map((l) => latexToText(l).replace(/\n/g, ' '))
  const last = rows.length - 1
  const now = rows.map((r, k) => (k < last && VALUE.test(tight(r)) ? `$${r.replace(/[ {}_]/g, '')}` : r)).join(' ; ')
  if (now !== text) wrong.push(`変換: ${latex}\n    表 ${text}\n    今 ${now}`)
  const values = new Set(rows.slice(0, last).filter((r) => VALUE.test(tight(r))).map((r) => tight(r).split('=')[0].replace(/[{}_]/g, '')))
  const given = premiseRowsFor(rows, last, values)
  const lost = rows.slice(0, last).filter((r, k) => !given.includes(k) && !VALUE.test(tight(r)) && !defines(r))
  // 座標だけの条件 x≠1 は、図の行なので渡さない
  const drawn = (r: string) => !/[a-wA-Z{]/.test(tight(r).replace(/abs|sqrt|sin|cos|tan|ln|pi|ℝ/g, ''))
  if (lost.some((r) => !drawn(r))) wrong.push(`渡らない条件: ${latex}\n    ${lost.join(' ;; ')}`)
}
if (wrong.length > 0) throw new Error(`${wrong.length} 個:\n${wrong.join('\n')}`)

// 値・宣言のある文字、ほかの分野の行には渡さない
const R = String.raw
for (const [rows, want, values] of [
  [[R`\sin\theta=\frac35`, R`\frac\pi2<\theta<\pi`, R`\cos\theta=-\frac45`], '0,1'],
  [[R`\sin\theta=\frac35`, R`\frac\pi2<\theta<\pi`, R`\cos\theta=-\frac45`], '', ['theta']],
  [[R`2^a=5^b=10`, R`\frac1a+\frac1b=1`], '0'],
  // 片方だけ値を決めた文字も、上の行を条件にする（halfKnown.ts）。両方決まれば、値の計算
  [[R`2^a=5^b=10`, R`\frac1a+\frac1b=1`], '0', ['a']],
  [[R`2^a=5^b=10`, R`\frac1a+\frac1b=1`], '', ['a', 'b']],
  [[R`f(x+y)=f(x)+f(y)`, R`f(0)=0`], '0'],
  [[R`f(x)=x^2`, R`f(0)=0`], ''],
  [[R`ax^2+bx+c=a(x-\alpha)(x-\beta)`, R`\alpha+\beta=-\frac ba`], '0'],
  [[R`a>0`, R`b^2-4ac<0`, R`ax^2+bx+c>0`], '0,1'],
  [[R`a+b=3`, R`y=ax+b`], ''],
  [[R`T_{ij}=u_iv_j`, R`T_{ij}=T_{ji}`], '0'],
] as [string[], string, string[]?][]) {
  const got = premiseRowsFor(rows.map((r) => latexToText(r)), rows.length - 1, new Set(values)).join(',')
  if (got !== want) throw new Error(`${rows.join(' ; ')}: ${got} → ${want}`)
}
console.log(`highSchoolRows: ok（${count} 行）`)
