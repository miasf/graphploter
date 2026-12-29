// abbrevRows.ts のテスト（略した書き方の行。2026-12-08 の AB2b）。実行: npm test
import { conditionRanges, derivativeOfCoordinateMessage, latexNameOf, rangeLabel, rangeSlider, splitDefinitions, usesCommonLog } from './abbrevRows.ts'
import { paramConditions } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// ---- Q1: 1 行に 2 つ以上の定義を、1 行に 1 つの行に分ける ----
const lines = (s: string) => splitDefinitions(s)?.lines ?? null
check('a, b = 1', lines('a,b=1'), ['a=1', 'b=1'])
check('a, b, c = 0', lines('a,\\ b,\\ c=0'), ['a=0', 'b=0', 'c=0'])
check('a = b = 1', lines('a=b=1'), ['a=1', 'b=1'])
check('(a, b) = (1, 2)', lines('\\left(a,b\\right)=\\left(1,2\\right)'), ['a=1', 'b=2'])
check('(a, b) = (1, 2) の裸の括弧', lines('(a,b)=(1,2)'), ['a=1', 'b=2'])
check('a = 1, b = 2', lines('a=1,b=2'), ['a=1', 'b=2'])
check('f(x) = x^2, g(x) = x^3', lines('f\\left(x\\right)=x^2,g\\left(x\\right)=x^3'), ['f\\left(x\\right)=x^2', 'g\\left(x\\right)=x^3'])
check('f(x) = g(x) = x^2', lines('f\\left(x\\right)=g\\left(x\\right)=x^2'), ['f\\left(x\\right)=x^2', 'g\\left(x\\right)=x^2'])
check('漸化式と初項', lines('a_{n+1}=2a_n+1,a_1=1'), ['a_{n+1}=2a_n+1', 'a_1=1'])
check('漸化式と初項（間の空白）', lines('a_{n+1}=2a_n+1,\\ a_1=1'), ['a_{n+1}=2a_n+1', 'a_1=1'])
check('ギリシャ文字・添字の名前', lines('\\alpha,c_1=\\frac{1}{2}'), ['\\alpha=\\frac{1}{2}', 'c_1=\\frac{1}{2}'])
check('右辺の括弧の中のカンマで分けない', lines('a,b=\\max\\left(1,2\\right)'), ['a=\\max\\left(1,2\\right)', 'b=\\max\\left(1,2\\right)'])
check('文（パラメータ）', splitDefinitions('a,b=1')?.message, 'パラメータの定義は、1 行に 1 つだけ書いてください（「a = 1」と「b = 1」の 2 行に分けられます）')
check('文（関数）', splitDefinitions('f\\left(x\\right)=x^2,g\\left(x\\right)=x^3')?.message, '関数の定義は、1 行に 1 つだけ書いてください（「f(x) = x^2」と「g(x) = x^3」の 2 行に分けられます）')
check('分ける（初項をまとめた漸化式）', splitDefinitions('a_{n+2}=a_{n+1}+a_n,a_1=a_2=1')?.lines, ['a_{n+2}=a_{n+1}+a_n', 'a_1=1', 'a_2=1'])
check('分ける（連立の括弧の漸化式）', splitDefinitions('\\begin{cases}a_1=2\\\\a_{n+1}=3a_n\\end{cases}')?.lines, ['a_1=2', 'a_{n+1}=3a_n'])
check('分けない（連立の方程式）', splitDefinitions('\\begin{cases}x+y=2\\\\x-y=0\\end{cases}'), null)
check('文（漸化式）', splitDefinitions('a_{n+1}=2a_n+1,a_1=1')?.message?.startsWith('漸化式と初項（数列の定義）は、1 行に 1 つだけ'), true)
// 分けないもの: 座標の連立・点・ふつうの式・関係の並び
check('x, y = 1 は連立の式', lines('x,y=1'), null)
check('x = y = 1 は点', lines('x=y=1'), null)
check('y = x, x > 0 は条件つきの曲線', lines('y=x,x>0'), null)
check('y = x^2, a = 1 は分けない（座標の式が混じる）', lines('y=x^2,a=1'), null)
check('a = 1 は 1 つ', lines('a=1'), null)
check('f(x) = x^2 は 1 つ', lines('f\\left(x\\right)=x^2'), null)
check('(x, y) = (1, 2) は点', lines('\\left(x,y\\right)=\\left(1,2\\right)'), null)
check('数の組の長さ違い', lines('\\left(a,b\\right)=\\left(1,2,3\\right)'), null)
check('右辺の無い並び', lines('a,b='), null)

// ---- Q2: 範囲の条件の行の、名前ごとの範囲 ----
check('名前: a', latexNameOf('a'), 'a')
check('名前: c_1', latexNameOf('c_1'), 'c1')
check('名前: c_{12}', latexNameOf('c_{12}'), 'c12')
check('名前: \\theta', latexNameOf('\\theta '), 'theta')
check('名前: \\alpha', latexNameOf('\\alpha'), 'alpha')
check('名前でない: 2a', latexNameOf('2a'), null)
const ranges = (s: string) => conditionRanges(paramConditions(s) ?? [])
check('a ∈ [0, 2]', ranges('a\\in\\left[0,2\\right]'), [{ name: 'a', lo: '0', loOpen: false, hi: '2', hiOpen: false }])
check('0 ≤ a ≤ 2 も同じ', ranges('0\\le a\\le2'), [{ name: 'a', lo: '0', loOpen: false, hi: '2', hiOpen: false }])
check('a, b ∈ (0, 1]', ranges('a,b\\in\\left(0,1\\right]').map((r) => [r.name, r.loOpen, r.hiOpen]), [['a', true, false], ['b', true, false]])
check('n ∈ ℕ', ranges('n\\in\\mathbb{N}'), [{ name: 'n', lo: '1', loOpen: false, integer: true }])
check('2 > a（向きが逆）', ranges('2>a'), [{ name: 'a', hi: '2', hiOpen: true }])
check('a, b > 0', ranges('a,b>0').map((r) => [r.name, r.lo]), [['a', '0'], ['b', '0']])
check('ab > 1 には名前の範囲が無い', ranges('ab>1'), [])
check('座標は範囲にしない', ranges('x>a'), [{ name: 'a', hi: 'x', hiOpen: true }])

check('[0, 2] のスライダー', rangeSlider('a', 0, 2), { name: 'a', min: 0, max: 2, value: 1 })
check('(1, 3) は 1 を含まない', rangeSlider('a', 1, 3, true, true), { name: 'a', min: 1, max: 3, value: 2 })
check('ℕ のスライダー', rangeSlider('n', 1, undefined, false, false, true), { name: 'n', min: 1, max: 10, step: 1, value: 1 })
check('a > 0 のスライダー', rangeSlider('a', 0, undefined, true), { name: 'a', min: 0, max: 10, value: 1 })
check('a < -2 のスライダー', rangeSlider('a', undefined, -2, false, true), { name: 'a', min: -10, max: -2, value: -6 })
check('範囲の書き方', rangeLabel([rangeSlider('a', 0, 2), rangeSlider('b', 0, 2)], false), '0 〜 2')
check('ℕ の書き方', rangeLabel([rangeSlider('n', 1, undefined, false, false, true)], true), '1, 2, 3, …')
check('違う範囲は書かない', rangeLabel([rangeSlider('a', 0, 2), rangeSlider('b', 0, 3)], false), '')

// ---- Q6: 底を書かない log ----
check('\\log x', usesCommonLog('y=\\log x'), true)
check('\\log\\left(x\\right)', usesCommonLog('y=\\log\\left(x\\right)'), true)
check('\\log_2 x は底を書いている', usesCommonLog('y=\\log_2x'), false)
check('\\log_{10}', usesCommonLog('y=\\log_{10}x'), false)
check('\\ln x', usesCommonLog('y=\\ln x'), false)
check('\\log と \\log_2 の両方', usesCommonLog('\\log_2x+\\log x'), true)

// ---- Q8: y を x の関数とみなす dy/dx ----
const ode = '常微分方程式は = で書いてください'
check('dy/dx', derivativeOfCoordinateMessage('\\frac{dy}{dx}', ode)?.startsWith('y は座標で、x の関数ではありません'), true)
check('x = 1 での dy/dx', derivativeOfCoordinateMessage('\\left.\\frac{dy}{dx}\\right|_{x=1}', ode)?.includes("f'(x)"), true)
check('\\mathrm{d}', derivativeOfCoordinateMessage('\\frac{\\mathrm{d}y}{\\mathrm{d}x}', ode) !== null, true)
check('ほかの誤りはそのまま', derivativeOfCoordinateMessage('\\frac{dy}{dx}', '括弧が閉じていません'), null)
check('dy/dx の無い式', derivativeOfCoordinateMessage("y'", ode), null)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('abbrevRows.ts: すべて成功')
