// 読み方が 2 つ以上ある記号の表（core/tests/data/two_meanings.tsv）: LaTeX が今の変換で two_meanings.txt と同じ文になるか、読み方を決める行が画面でも下の行に渡るか
// 表を直したら `node --experimental-strip-types --no-warnings src/lib/twoMeaningsRows.test.ts --write` で .txt を作り直す
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { readFileSync, writeFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'
import { premiseRowsFor } from './views/premiseRows.ts'

declare const process: { argv: string[] }

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const url = (name: string) => new URL(`../../../core/tests/data/${name}`, import.meta.url)
const read = (name: string): string[] => readFileSync(url(name), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
/** 値だけの行 a=2・{hat_p}=0.5（スライダー。名前は画面と同じ） */
const VALUE = /^(?:([a-zA-Z](?:_\d+)?)|\{([a-z_]{2,10})\}|([a-z]{2,7})|\{(Gamma)\})=(-?[\d.]+|\(\(-?\d+\)\/\(\d+\)\))$/
const amount = (t: string) => {
  const q = /^\(\((-?\d+)\)\/\((\d+)\)\)$/.exec(t)
  return q === null ? Number(t) : Number(q[1]) / Number(q[2])
}
const slider = (r: string): string | null => {
  const m = VALUE.exec(r.replace(/\s/g, ''))
  return m === null ? null : `$${(m[1] ?? m[2] ?? m[3] ?? m[4]).replace(/^([a-zA-Z])_/, '$1')}=${amount(m[5])}`
}

const rows = read('two_meanings.tsv').map((l) => l.split('\t'))
const texts = rows.map(([, , latex]) => {
  const lines = latex.split(';;').map((l) => flat(latexToSetText(l)))
  return lines.map((l, k) => (k < lines.length - 1 ? slider(l) ?? l : l)).join(' ; ')
})
if (process.argv.includes('--write')) writeFileSync(url('two_meanings.txt'), `${texts.join('\n')}\n`)
const kept = read('two_meanings.txt')
check('行の数', kept.length, rows.length)
rows.forEach(([n], k) => check(`${n} 番`, texts[k], kept[k]))

// 読み方を決める行は、下の行に渡る。その記号を使わない行・下にある行には渡らない
const none = new Set<string>()
for (const [text, want] of [
  ['e=2 ; e+1=3', [0]],
  ['e=2 ; x+1=3', []],
  ['pi=3 ; 2pi=6', [0]],
  ["a'=3 ; a+a'=5", [0]],
  ["A=(⦃1,2⦄) ; A'=⦃5,6⦄ ; A∩A'=∅", [1]],
  ['conj(A)=U∖A ; 1∈conj(A)', [0]],
  ['f^(2)=f∘f ; f^(2)(3)=5', [0]],
  ['(a,b)=1 ; a∣bc⇒a∣c', [0]],
  ['X,Y は独立 ; E[XY]=E[X]E[Y]', [0]],
  ['{phi}:G→H は準同型 ; phi (ab)= phi (a) phi (b)', [0]],
  ['d は距離 ; d(x,z)<=d(x,y)+d(y,z)', [0]],
  ["A'= ⟦0,1;1,0⟧ ; AA'= ⟦2,1;4,3⟧", [0]],
  ['T:V→W は線型写像 ; T(u+v)=T(u)+T(v)', [0]],
  ['e+1=3 ; e=2', []],
] as [string, number[]][]) {
  const lines = text.split(' ; ')
  check(text, premiseRowsFor(lines, lines.length - 1, none), want)
}

// 波括弧の中に + − のある小数部分と、式の括弧
for (const [latex, want] of [
  [String.raw`\{-1.2\}=0.8`, '@fracpart(-1.2) =0.8'],
  [String.raw`\{x+1\}=\{x\}`, '@fracpart(x+1) = @fracpart(x)'],
  [String.raw`y=\{x+1\}`, 'y=(x+1)'],
  [String.raw`2\{3+4\}=14`, '2(3+4)=14'],
  [String.raw`a-\{b-c\}=a-b+c`, 'a-(b-c)=a-b+c'],
  [String.raw`S=\frac12n\{2a+(n-1)d\}`, 'S=((1)/(2))n(2a+(n-1)d)'],
]) check(latex, flat(latexToSetText(latex)), want)

if (failures > 0) throw new Error(`twoMeaningsRows: ${failures} 個失敗`)
console.log(`twoMeaningsRows: すべて成功（文 ${rows.length} 個）`)
