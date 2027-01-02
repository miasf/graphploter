// 数行のまま書いた問題の表（core/tests/data/unseen_sets.tsv ほか）を画面に打ったときに渡す文が、計算エンジンのテスト
// （core/tests/unseen_sets.rs）の読む .txt と同じになるか。作り直す: WRITE=1 node --experimental-strip-types src/lib/unseenSets.test.ts
// @ts-ignore node の型を入れていない
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { sentRows } from './sentRows.ts'
import { groupRowsFor } from './views/groupRows.ts'

const at = (name: string) => new URL(`../../../core/tests/data/${name}`, import.meta.url)
const flat = (s: string) => s.replace(/\s+/g, ' ').trim()
let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
for (const name of ['unseen_sets', 'unseen_sets_second', 'sets_own_pairs']) {
  if (!existsSync(at(`${name}.tsv`))) continue
  const rows: string[][] = readFileSync(at(`${name}.tsv`), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#')).map((l: string) => l.split('\t'))
  const texts = rows.map(([, , latex]) => {
    const { rows, sliders } = sentRows(latex.split(';;').map((l) => l.trim()))
    const r = rows[rows.length - 1]
    return `${r.line ? 'line' : ''}\t${[...sliders.map(([n, v]) => `$${n}=${v}`), ...r.given, r.text ?? r.slider ?? ''].map(flat).join(' ; ')}`
  })
  // @ts-ignore 変換・渡し方を変えたとき
  if (globalThis.process?.env?.WRITE) writeFileSync(at(`${name}.txt`), texts.join('\n') + '\n')
  const want = readFileSync(at(`${name}.txt`), 'utf8').split('\n').filter((l: string) => l)
  check(`${name}: 行の数`, want.length, rows.length)
  texts.forEach((t, k) => check(`${name} ${rows[k][0]} 番`, t, want[k]))
}

// 包んで渡す行（views/groupRows.ts）。スライダーの行は「$」で始めて書く
const given = (...rows: string[]) => groupRowsFor(rows.map((r) => r.replace(/^\$/, '')), rows.map((r) => r.startsWith('$')), rows.length - 1).join(' ')
for (const [rows, want] of [
  // 値の結論
  [['a+b=3', 'a-b=1', '$a=2'], '@given(a+b=3) @given(a-b=1)'],
  [['p(x)=x^(2)+ax', 'p(1)=0', '$a=-1'], '@given(p(1)=0)'],
  [['$d=2', 'a+2d=9', '$a=5'], '@given(d=2) @given(a+2d=9)'],
  // 条件の無いスライダー・つながらない条件・グラフの行だけ
  [['y=ax^(2)', '$a=2'], ''],
  [['b+c=3', '$a=2'], ''],
  [['$a=1', '$b=2'], ''],
  [['a+b=3', '$a=2', '$b=1'], '@given(a+b=3) @given(a=2)'],
  // 解の式
  [["y'=2xy", 'y(0)=3', 'y=3e^(x^(2))'], "@given(y'=2xy) @given(y(0)=3)"],
  [["m x''=-kx", '{omega}=sqrt(k/m)', 'x(t)=A cos ({omega}t)'], "@given(m x''=-kx) @given({omega}=sqrt(k/m))"],
  [['y=x^(2)', 'y=2x+1'], ''],
  [["y'=2x", 'z=x+y'], ''],
  // 座標
  [['x=sqrt(2)+1', 'y=sqrt(2)-1', 'x^(2)+y^(2)=6'], '@given(x=sqrt(2)+1) @given(y=sqrt(2)-1)'],
  [['x=1', 'x^(2)+y^(2)=6'], ''],
  [['y=x^(2)', 'x^(2)+y^(2)=6'], ''],
  [['abs(z)=1', 'z conj(z)=1'], ''],
  // 三角形
  [['△ABC', '$a=5', '$b=6', '$c=7', 'cos C=((1)/(5))'], '@given(△ABC) @given(a=5) @given(b=6) @given(c=7)'],
  // 連鎖律
  [['z=f(x,y)', 'x=u+v', 'y=u-v', '@diff(u) z = @diff(x) f'], '@given(x=u+v) @given(y=u-v)'],
] as [string[], string][]) check(rows.join(' ; '), given(...rows), want)

if (failures > 0) throw new Error(`unseenSets: ${failures} 個の失敗`)
console.log('unseenSets: ok')
