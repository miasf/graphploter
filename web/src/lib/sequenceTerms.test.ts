// 数列の項の行を、いつ計算し直すか（src/lib/sequenceTerms.ts）
import { latexToText } from './latex.ts'
import { sequenceRules, termOf } from './sequenceTerms.ts'
import { latexName, prettyName } from './params.ts'
import { definedPaths } from './views/quotientRows.ts'

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.error(`NG  ${name}\n  結果: ${JSON.stringify(got)}\n  期待: ${JSON.stringify(want)}`)
}
const names = (...latex: string[]) => Object.keys(sequenceRules(latex.map((l) => latexToText(l))))
check('漸化式', names('a_{n+1}=2a_n'), ['a'])
check('一般項', names('b_n=n^2'), ['b'])
check('数の番号・関数・等式', names('a_1=1', 'f\\left(n\\right)=n', 'y=x_1'), [])
check('項の名前', ['a5', 'a_5', 'a12', 'c_neg1', 'a', 'x'].map(termOf), ['a', 'a', 'a', 'c', '', ''])
check('負の番号の名前', [latexName('c_neg1'), prettyName('c_neg12'), latexName('c1')], ['c_{-1}', 'c₋₁₂', 'c_{1}'])
const paths = (...latex: string[]) => [...definedPaths(latex.map((l) => latexToText(l)))]
check('経路', paths('C\\left(t\\right)=e^{it}', '\\gamma\\left(s\\right)=s', 'S\\left(u,v\\right)=u', 'y=x'), ['C', 'gamma', '\\gamma'])
check('折れ線の経路', paths('C=[0,1,1+i]', 'D=[0,1]', 'A=\\{1,2,3\\}'), ['C'])
// 向きを逆にした経路 −C の印は、名前の経路・折れ線でも落とさない
check('−C', latexToText('\\int_{-C}\\frac{1}{z}dz').includes('{rev}'), true)
check('C', latexToText('\\int_{C}\\frac{1}{z}dz').includes('{rev}'), false)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('sequenceTerms: すべて成功')
