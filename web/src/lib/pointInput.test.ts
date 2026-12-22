// 点の並びの入れ方（文書 25 の FV2）: 貼った表 → 点の並び・点を足す。実行: npm test -- pointInput
import { latexToText } from './latex.ts'
import { pointsFromTable, withPoint } from './pointInput.ts'

const check = (what: string, got: unknown, want: unknown) => {
  if (got !== want) throw new Error(`${what}: ${got}（正しくは ${want}）`)
}
/** 計算エンジンの文にして比べる（表でなければ null） */
const read = (table: string) => {
  const latex = pointsFromTable(table)
  return latex && latexToText(latex).replace(/ /g, '')
}

check('タブ（Excel）', read('0\t1\n1\t2\n3\t2.5\n'), '[(0,1),(1,2),(3,2.5)]')
check('カンマ（CSV）', read('0,1\r\n1,2\r\n-3,2'), '[(0,1),(1,2),(-3,2)]')
check('全角', read('０，１\n１，２\n－３，４．５'), '[(0,1),(1,2),(-3,4.5)]')
check('全角の数字とタブ・負号', read('１\t２\n３\t−４'), '[(1,2),(3,-4)]')
check('空白', read('0  1\n 10  2 '), '[(0,1),(10,2)]')
check('見出し', read('年,人口\n2000,1.5\n2010,2'), '[(2000,1.5),(2010,2)]')
check('見出し（空白）', read('x y z\n1 2 3\n4 5 6'), '[(1,2,3),(4,5,6)]')
check('位取りのカンマ', read('1\t1,234\n2\t12,345.5'), '[(1,1234),(2,12345.5)]')
check('小数点のカンマ', read('0,5;1,25\n1;2'), '[(0.5,1.25),(1,2)]')
check('引用符', read('"1","2"\n"3","4"'), '[(1,2),(3,4)]')
// 1e-3 の e を定数 e と読ませない
check('指数', read('1e-3\t2E3\n1.5e2\t-2.5e-1'), '[(0.001,2000),(150,-0.25)]')
check('大きい指数', pointsFromTable('1.5e-30\t1\n2\t2'), String.raw`\left[\left(1.5\times10^{-30},1\right),\left(2,2\right)\right]`)
check('末尾のタブ・空の行', read('1\t2\t\n\n3\t4\t\n'), '[(1,2),(3,4)]')
// 表でないもの（ふつうの貼り付け）
for (const text of ['y=x^2', '1,2', '1\n2\n3', '1,2\n3', '1,2\n3,x', '1\t2\n3\t', '1 2 3 4\n5 6 7 8', 'a,b\nc,d', '', 'x = 1, 2\ny = 3, 4']) check(`表でない ${JSON.stringify(text)}`, pointsFromTable(text), null)

const S = String.raw
check('点を足す', withPoint('P=[(0,1),(1,2)]', [3, 4.5]), S`P=[(0,1),(1,2),\left(3,4.5\right)]`)
check('left・right', withPoint(S`P_{1}=\left[\left(0,1\right),\left(a,\frac{1}{2}\right)\right]`, [0.1 + 0.2, -1e-7, 9]), S`P_{1}=\left[\left(0,1\right),\left(a,\frac{1}{2}\right),\left(0.3,-0.0000001\right)\right]`)
check('3 成分', withPoint('[(0,1,2)]', [3, 4, 5]), S`[(0,1,2),\left(3,4,5\right)]`)
check('空の並び', withPoint('P=[]', [3, 4]), S`P=[\left(3,4\right)]`)
check('波括弧', withPoint(S`P=\left\{(0,1),(1,2)\right\}`, [3, 4]), S`P=\left\{(0,1),(1,2),\left(3,4\right)\right\}`)
for (const latex of ['y=x^2', 'L=[1,2,4]', 'P=(1,2)', 'P=[(0,1),(1,2,3)]', S`f(x)=\operatorname{fit}([(0,1)],ax+b)`]) check(`点の並びでない ${latex}`, withPoint(latex, [1, 2]), null)
check('成分が足りない', withPoint('P=[(0,1,2)]', [1, 2]), null)
console.log('pointInput: OK')
