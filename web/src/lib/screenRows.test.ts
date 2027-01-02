// 画面が行ごとに渡すもの（sentRows.ts）が、計算エンジンのテスト（core/tests/screen_rows.rs）の読む表 screen_rows.txt と同じこと、
// 途中まで打った一覧・条件の順番を変えた一覧でも、同じ条件が届くこと
// @ts-ignore node の型を入れていない
import { readFileSync, writeFileSync } from 'node:fs'
import { sentRows } from './sentRows.ts'

const at = (name: string) => new URL(`../../../core/tests/data/${name}`, import.meta.url)
const read = (name: string): string[] => readFileSync(at(name), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const rows = read('screen_rows.tsv').map((l) => l.split('\t')[2].split(';;').map((r) => r.trim()))
const flat = (s: string) => s.replace(/\s+/g, ' ').trim()

/** 一覧 `latexes` の `k` 行目に渡すもの */
const sent = (latexes: string[], k = latexes.length - 1) => {
  const { rows, sliders } = sentRows(latexes)
  const r = rows[k]
  return `${r.line ? 'line' : ''}\t${[...sliders.map(([n, v]) => `$${n}=${v}`), ...r.given, r.text ?? ''].map(flat).join(' ; ')}`
}
const texts = rows.map((r) => sent(r))
// @ts-ignore 変換・渡し方を変えたときに、表を作り直す: WRITE=1 node --experimental-strip-types src/lib/screenRows.test.ts
if (globalThis.process?.env?.WRITE) writeFileSync(at('screen_rows.txt'), texts.join('\n') + '\n')

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const want = readFileSync(at('screen_rows.txt'), 'utf8').split(/\r?\n/).filter((l: string) => l)
check('行の数', want.length, rows.length)
texts.forEach((t, k) => check(`${k + 1} 番`, t, want[k]))

const R = String.raw
// 下の行の主張は、上の行の条件にしない
const given = (latexes: string[], k: number) => sentRows(latexes).rows[k].given.map((g) => g.replace(/\s/g, '')).join()
check('像が交わらない', given([R`A\cap B=\emptyset`, R`f(A)\cap f(B)=\emptyset`], 0), '')
check('元に宣言した文字の a=b', given([R`a,b\in G`, R`a^2=b^2`, R`a=b`], 1), 'a,b∈G')
check('m を決める行は、下にあっても渡す', given([R`(a-m)^2+(b-m)^2=\frac{(a-b)^2}2`, R`m=\frac{a+b}2`], 0), 'm=((a+b)/(2))')
check('値の表の像 f(X)=Y', given([R`X=\{a,b\}`, R`Y=\{1,2\}`, 'f(a)=1', 'f(b)=2', R`f\colon X\to Y`, 'f(X)=Y'], 4).includes('f(X)=Y'), false)

const parts = (t: string) => t.split('\t')[1].split(' ; ')
rows.forEach((r, k) => {
  if (r.length < 2) return
  // 下の行をまだ打っていないとき: 上の行に、まだ無い行は届かない
  r.slice(0, -1).forEach((_, j) => {
    const [whole, half] = [sentRows(r).rows[j], sentRows(r.slice(0, j + 1)).rows[j]]
    const below = new Set(sentRows(r).rows.slice(j + 1).map((x) => x.text))
    check(`${k + 1} 番の ${j + 1} 行目（下の行が無いとき）`, half.given, whole.given.filter((g) => !below.has(g)))
  })
  // 上の 2 行を入れ替えても、終わりの行に届く文の集まりは同じ
  if (r.length > 2) check(`${k + 1} 番の上の 2 行を入れ替えたとき`, parts(sent([r[1], r[0], ...r.slice(2)])).sort(), parts(texts[k]).sort())
})

// つながらない行・並べて描いた図形は、条件として渡さない（図の行の説明だけに使う @given(…) は別）
for (const r of [[R`x+y=3`, R`x^2+y^2=5`], [R`p>1`, R`q^2+1\ge2q`], [R`y=x^2`, R`y=2x+1`], [R`|z|=1`, R`x^2+y^2=4`]]) check(r.join(' ;; '), sentRows(r).rows[1].given.filter((g) => !g.startsWith('@given(')), [])

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`screenRows: ok（${rows.length} 組）`)
