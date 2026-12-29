// 点だけの行 A(1,2) を A=(1,2) と読む変換のテスト（A に定義があれば、関数の値のまま）。実行: npm test
import { latexToSetText, ownCapitals, setOwnCapitals } from './latex.ts'

let failures = 0
function same(what: string, got: unknown, want: unknown) {
  if (got === want) return
  failures++
  console.error(`NG  ${what}\n    結果: ${String(got)}\n    期待: ${String(want)}`)
}
const R = String.raw
const text = (l: string) => latexToSetText(l).replace(/\s+/g, '')

// 一覧の名前を知らされていなければ、そのまま
same('知らせる前', text('A(1,2)'), 'A(1,2)')
setOwnCapitals('')

for (const [row, want] of [
  ['A(1,2)', 'A=(1,2)'],
  [R`A\left(1,-2\right)`, 'A=(1,-2)'],
  ['P(1,2,3)', 'P=(1,2,3)'],
  ['A_1(0,3)', 'A_1=(0,3)'],
  [R`B(\frac12,\sqrt3)`, 'B=(((1)/(2)),sqrt(3))'],
  ['P(a,0)', 'P=(a,0)'],
  // 点の書き方でないもの
  ['A(1)', 'A(1)'],
  ['A(1,2)=3', 'A(1,2)=3'],
  ['f(1,2)', 'f(1,2)'],
  ['B(p,q)', 'B(p,q)'],
  ['F(x,1)', 'F(x,1)'],
  ['M((1,3),(2,5))', 'M((1,3),(2,5))'],
] as const) same(row, text(row), want)

// A の定義・宣言があれば値
for (const def of ['A(x,y)=x+y', R`A:\mathbb R^2\to\mathbb R`, 'A=(3,4)']) {
  setOwnCapitals(ownCapitals(['y=x', def]))
  same(`${def} の下の A(1,2)`, text('A(1,2)'), 'A(1,2)')
  same(`${def} の下の B(1,2)`, text('B(1,2)'), 'B=(1,2)')
}
setOwnCapitals(null)
same('点の行どうしは、互いに定義にならない', ownCapitals(['A(1,2)', 'B(3,4)']), '')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexPoints: すべて成功')
