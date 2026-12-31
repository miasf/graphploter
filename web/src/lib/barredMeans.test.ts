// 標本平均の名前 \bar x と、共役 \bar z・閉包 \bar A の見分け
import { barredMeans } from './barredMeans.ts'
import { latexToText, setNamedSubscripts } from './latex.ts'
import { nameLatex, nameText } from './names.ts'

const raw = String.raw
let failures = 0
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) === JSON.stringify(expected)) return
  failures++
  console.error(`NG  ${name}\n    結果: ${JSON.stringify(actual)}\n    期待: ${JSON.stringify(expected)}`)
}
const texts = (rows: string[]) => {
  setNamedSubscripts(barredMeans(rows))
  const out = rows.map((r) => latexToText(r).replace(/\s+/g, ''))
  setNamedSubscripts([])
  return out
}

check('平均の行', barredMeans([raw`\bar x=\frac14\sum_{i=1}^4x_i`]), ['bar x'])
check('大文字・波括弧・上線', barredMeans([raw`\overline{X}=\frac1n\sum_{i=1}^nX_i`, raw`\bar{y}=\frac{y_1+y_2+y_3}3`]), ['bar X', 'bar y'])
check('mean', barredMeans([raw`\bar x=\operatorname{mean}(x)`]), ['bar x'])
check('ほかの行の \\bar x も同じ名前', texts([raw`\bar x=\frac14\sum_{i=1}^4x_i`, raw`\bar x=\frac52`, raw`\sum_{i=1}^4(x_i-\overline{x})^2=5`, raw`\bar{x}^2`]), ['{bar_x}=((1)/(4))@sum(i,1,4)x_(i)', '{bar_x}=((5)/(2))', '@sum(i,1,4)(x_(i)-{bar_x})^(2)=5', '{bar_x}^(2)'])
check('ほかの文字は共役のまま', texts([raw`\bar x=\frac14\sum_{i=1}^4x_i`, raw`z\bar z=1`]), ['{bar_x}=((1)/(4))@sum(i,1,4)x_(i)', 'zconj(z)=1'])
for (const row of [raw`\bar z=x-iy`, raw`\bar z=\frac14\sum_{i=1}^4z_i`, raw`\bar A=\{1,2\}`, raw`\bar x=3`, raw`\bar x=x`, raw`\bar x+x_1=2`, raw`\bar x=\bar y+x_1`, raw`y=\bar x`, raw`\bar x=\max(1,2)`, raw`\bar u=\sum_{k=1}^3k`]) check(`名前にしない ${row}`, barredMeans([row]), [])
check('名前の表示', [nameLatex('bar_x'), nameText('bar_x')], [raw`\bar{x}`, 'x̄'])

if (failures > 0) throw new Error(`失敗 ${failures} 件`)
console.log('barredMeans.ts: すべて成功')
