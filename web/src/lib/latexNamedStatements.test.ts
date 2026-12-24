// 文に名前を付ける定義（文書 31 の LF4）: 教科書のどの書き方でも、同じ行になる
import { latexToSetText, latexToText } from './latex.ts'
import { autoCoord } from './coords.ts'
import { statementName } from './params.ts'

let bad = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  bad++
  console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
}
const both = (latex: string, want: string) => {
  check(latex, latexToSetText(latex), want)
  check(`${latex}（保存した行）`, latexToText(latex), want)
}

for (const sign of [
  ':\\Leftrightarrow ', ':\\iff ', ':\\Longleftrightarrow ', ':\\;\\Leftrightarrow ', '\\overset{\\mathrm{def}}{\\Longleftrightarrow}', '\\overset{def}{\\iff}',
  '\\stackrel{\\mathrm{def}}{\\Leftrightarrow}', '\\iff_{\\mathrm{def}}', ':', ':=', '\\coloneqq ',
])
  both(`P\\left(x\\right)${sign}x>1`, 'P(x):⇔x>1')
both('P:\\Leftrightarrow x>1', 'P:⇔x>1')
both('P\\left(x\\right):=\\left(x>1\\right)', 'P(x):⇔(x>1)')
both('\\operatorname{Inj}\\left(f\\right):\\Leftrightarrow f\\left(1\\right)=1', '{Inj} (f):⇔f(1)=1')
both('\\text{連続}\\left(f,\\alpha\\right):\\Leftrightarrow f\\left(1\\right)=1', '{連続} (f,{alpha}):⇔f(1)=1')

// 値・集合・写像の定義は、今までの読み方のまま
const same = (a: string, b: string) => {
  check(`${a} と ${b}`, latexToSetText(a), latexToSetText(b))
  check(`${a} と ${b}（保存した行）`, latexToText(a), latexToText(b))
}
same('f\\left(x\\right):=x^2', 'f\\left(x\\right)=x^2')
same('f\\left(x\\right):=\\sum_{k=1}^{3}x^k', 'f\\left(x\\right)=\\sum_{k=1}^{3}x^k')
same('F\\left(x\\right):=P\\left(X\\le x\\right)', 'F\\left(x\\right)=P\\left(X\\le x\\right)')
same('f\\left(x\\right):=\\begin{cases}1&x>0\\\\0&x\\le0\\end{cases}', 'f\\left(x\\right)=\\begin{cases}1&x>0\\\\0&x\\le0\\end{cases}')
same('A:=\\left\\{x\\mid x>0\\right\\}', 'A=\\left\\{x\\mid x>0\\right\\}')
same('A\\coloneqq\\left\\{1,2\\right\\}', 'A=\\left\\{1,2\\right\\}')
same('A\\left(r\\right):=\\left\\{x\\mid x>r\\right\\}', 'A\\left(r\\right)=\\left\\{x\\mid x>r\\right\\}')
check('写像', latexToSetText('f:\\mathbb R\\to\\mathbb R,\\ x\\mapsto x^2').startsWith('@arrow'), true)
check('集合の中のコロン', latexToSetText('\\left\\{x:x>0\\right\\}'), '⦃x∣x>0⦄')

// 名前を付けた文の引数の波括弧は集合
check('集合の引数', latexToSetText('\\operatorname{Max}\\left(\\left\\{1,2,5\\right\\},5\\right)'), '{Max} (⦃1,2,5⦄,5)')
check('1 要素の集合の引数', latexToSetText('\\operatorname{Max}\\left(\\left\\{1\\right\\},1\\right)'), '{Max} (⦃1⦄,1)')
check('立体の名前', latexToSetText('\\mathrm{Max}\\left(1,\\left\\{1,2\\right\\}\\right)'), 'Max (1,⦃1,2⦄)')
check('max は今までどおり', latexToSetText('\\max\\left\\{1,2\\right\\}'), 'max (1,2)')

// 範囲のすぐ後ろに続けた名前（数式欄は \, を入れない）
for (const gap of ['', '\\,', ',', ' '])
  check(`∀ の範囲の後ろ「${gap}」`, latexToSetText(`\\forall a\\in\\mathbb R${gap}\\operatorname{Cont}\\left(f,a\\right)`).replace(/\s+/g, ' ').trim(), '@forall(a) {Cont} (f,a)')
check('区間の後ろ', latexToSetText('\\exists a\\in\\left[0,1\\right)\\operatorname{Cont}\\left(f,a\\right)').replace(/\s+/g, ' ').trim(), '@exists(a∈[0,1)) {Cont} (f,a)')
check('否定', latexToSetText('\\forall a\\in\\mathbb R\\lnot\\mathrm{Cont}\\left(f,a\\right)').replace(/\s+/g, ' ').trim(), '@forall(a) ¬ Cont (f,a)')

const names: [string, string | null][] = [
  ['P(x):⇔x>1', 'P'], ['{Cont} (f,a):⇔x>1', 'Cont'], ['P:⇔x>1', 'P'], ['P_1(x):⇔x>1', 'P1'], ['{連続} (f,{alpha}):⇔x>1', '連続'],
  ['Q(n)⇔n>3', 'Q'], ['P⇔Q', null], ['¬P⇔Q', null], ['x>1⇔x>2', null], ['f(x)=x', null],
]
for (const [text, want] of names) check(`名前 ${text}`, statementName(text), want)
check('文の定義の r は座標ではない', autoCoord('P(r):⇔r>0', false, new Set()), null)

if (bad > 0) throw new Error(`${bad} 個が違う`)
console.log('latexNamedStatements.test.ts: ok')
