// 別々の行の等式を 1 つの連立の行に（rowSystem.ts）。
//   cd web && npm test -- rowSystem
import { plainEquation, rowSystem } from './rowSystem.ts'
import { latexToSetText } from './latex.ts'

let failures = 0
const check = (what: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${what}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

const five = ['(x,y,z,u,v)\\in\\mathbb{R}^5', 'u^2=x', 'v^2=y', 'z=u+v']
const joined = '\\begin{cases}u^2=x\\\\ v^2=y\\\\ z=u+v\\end{cases}'
check('3 つの行', rowSystem(five, [1, 2, 3]), { label: '3 つの等式の共通部分を描く', latex: joined, of: [1, 2, 3], at: -1 })
check('もうあれば、その番号（まとめた行は数えない）', rowSystem([...five, joined], [1, 2, 3, 4])?.at, 4)
check('空白の違いは同じ行', rowSystem([...five, joined.replace(/ /g, '')], [1, 2, 3, 4])?.at, 4)
check('1 つだけ', rowSystem(five, [1]), null)
check('計算エンジンの文になる', latexToSetText(joined), 'u^(2)=x,v^(2)=y,z=u+v')
check('等式 1 本の行', ['w^2=z^3-z', '\\left|z\\right|^2+\\left|w\\right|^2=1', 'P(z,w)=0', 'f(x)+y=1', 'z_1+z_2=1'].map(plainEquation), Array(5).fill(true))
check('ほかの行', ['x<1', 'x=1,y=2', '0\\le t\\le1', 'f(x)=x^2', 'f\\left(z,w\\right)=zw', 'z=w=1', 'f:A\\to B', 'x\\in A', joined].map(plainEquation), Array(9).fill(false))

if (failures > 0) throw new Error('rowSystem')
console.log('rowSystem: ok')
