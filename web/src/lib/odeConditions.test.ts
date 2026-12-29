// odeConditions.ts のテスト（#168）。実行: npm test
import { givenConditions, initialRow, looseCondition, solutionUses, exactOdeSource, fieldsFromRow, odeConditions, rowWithInit, rowWithStart } from './odeConditions.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const brief = (latex: string) => odeConditions(latex).map((c) => [c.label, c.at, c.value])

// 読み取り
check('1 階', brief("y'=y(1-y),y(0)=0.5"), [['y', '0', '0.5']])
check('\\left( \\right) と空白の命令', brief("y'=y\\left(1-y\\right),\\ y\\left(0\\right)=0.5"), [['y', '0', '0.5']])
check('値のリスト', brief("y'=y(1-y),y(0)=\\{0.2,0.5,0.8\\}"), [['y', '0', '\\{0.2,0.5,0.8\\}']])
check('値のリスト \\left\\{', brief("y'=y,\\ y\\left(0\\right)=\\left\\{0.2,0.5\\right\\}"), [['y', '0', '\\left\\{0.2,0.5\\right\\}']])
check('2 階', brief("y''+y=0,y(0)=1,y'(0)=0"), [['y', '0', '1'], ["y'", '0', '0']])
check('プライムの上付き', brief("y''+y=0,\\ y^{\\prime}\\left(0\\right)=0"), [["y'", '0', '0']])
check('\\dot', brief('\\ddot{x}=-x,\\ \\dot{x}\\left(0\\right)=1'), [["x'", '0', '1']])
check('点が式', brief("y''+y=0,y(0)=1,y\\left(\\frac{\\pi}{2}\\right)=0"), [['y', '0', '1'], ['y', '\\frac{\\pi}{2}', '0']])
check('連立', brief("x'=-y,\\ y'=x,\\ x(0)=0,\\ y(0)=2"), [['x', '0', '0'], ['y', '0', '2']])
// 条件でないもの
check('方程式だけ', brief("y'=y(1-y)"), [])
check('右辺の掛け算', brief("y'=y\\left(1-y\\right)"), [])
check('名前でない', brief("y'=y,2y(0)=1"), [])
check('値が無い', brief("y'=y,y(0)="), [])
check('括弧の後に続く', brief("y'=y,y(0)+1=2"), [])
check('関係が 2 つ', brief("y'=y,y(0)=1=2"), [])
// 括弧の中の , では区切らない（f は条件の形。状態の成分の名前でないので、同期では使わない）
check('括弧の中の ,', brief('f(x)=\\left(x,y\\right)'), [['f', 'x', '\\left(x,y\\right)']])

// 欄 ← 行
const S1 = ['y']
const S2 = ['y', "y'"]
check('欄に写す', fieldsFromRow("y'=y(1-y),y(0)=0.5", S1, undefined), { init: ['0.5'], t0: '0' })
check('同じなら null', fieldsFromRow("y'=y(1-y),y(0)=0.5", S1, { init: ['0.5'], t0: '0' }), null)
check('条件の無い成分の欄は残す', fieldsFromRow("y''+y=0,y(1)=2", S2, { init: ['', '3'] }), { init: ['2', '3'], t0: '1' })
check('条件が無ければ null', fieldsFromRow("y'=y", S1, { init: ['2'] }), null)
check('点が 2 つ（境界値問題）なら null', fieldsFromRow("y''+y=0,y(0)=1,y(\\pi)=0", S2, undefined), null)
check('0 と 0.0 は同じ点', fieldsFromRow("y''+y=0,y(0)=1,y'(0.0)=0", S2, undefined), { init: ['1', '0'], t0: '0' })

// 行 ← 初期値の欄
check('値を書き換える', rowWithInit("y'=y(1-y),\\ y\\left(0\\right)=0.5", S1, 0, '0.3'), "y'=y(1-y),\\ y\\left(0\\right)=0.3")
check('リストにする', rowWithInit("y'=y(1-y),y(0)=0.5", S1, 0, '\\{0.2,0.5\\}'), "y'=y(1-y),y(0)=\\{0.2,0.5\\}")
check('無ければ同じ点で足す', rowWithInit("y''+y=0,y(1)=2", S2, 1, '-1'), "y''+y=0,y(1)=2,\\ y'\\left(1\\right)=-1")
check('空にしたら消す', rowWithInit("y''+y=0,\\ y(0)=1,\\ y'(0)=0", S2, 1, ''), "y''+y=0,\\ y(0)=1")
check('空にしたら消す（途中）', rowWithInit("y''+y=0,\\ y(0)=1,\\ y'(0)=0", S2, 0, ''), "y''+y=0,\\ y'(0)=0")
check('最初の部分を消す', rowWithInit("y(0)=1,\\ y'=y", S1, 0, ''), "y'=y")
check('条件の無い行は変えない', rowWithInit("y'=y", S1, 0, '2'), null)
check('同じ値は null', rowWithInit("y'=y,y(0)=2", S1, 0, '2'), null)
check('境界値問題は変えない', rowWithInit("y''+y=0,y(0)=1,y(\\pi)=0", S2, 1, '2'), null)

// 行 ← 初期時刻の欄
check('点を書き換える', rowWithStart("y''+y=0,y(0)=1,y'\\left(0\\right)=0", '1'), "y''+y=0,y(1)=1,y'\\left(1\\right)=0")
check('空なら 0', rowWithStart("y'=y,y(2)=1", ''), "y'=y,y(0)=1")
check('条件が無ければ null', rowWithStart("y'=y", '1'), null)

// 厳密値の道に送る行（文書 8 の OD0）
check('欄の初期値を条件として足す', exactOdeSource("y'+y=x", "y'+y=x", S1, { init: ['1'] }), "y'+y=x, y(0)=1")
check('初期時刻の欄も', exactOdeSource("y'=y", "y'=y", S1, { init: ['2'], t0: '\\frac{1}{2}' }), "y'=y, y(((1)/(2)))=2")
check('行に条件があれば足さない', exactOdeSource("y'=y,y(0)=1", "y'=y,y(0)=1", S1, { init: ['1'], t0: '0' }), "y'=y,y(0)=1")
check('欄が空なら足さない', exactOdeSource("y'=y", "y'=y", S1, { init: [''] }), "y'=y")
// 2 階以上・連立（文書 8 の OD1）: 全部の成分を同じ点の条件にする（空欄は既定の値: 状態は 1、導関数は 0）
check('2 階は全部の成分を足す', exactOdeSource("y''+y=0", "y''+y=0", S2, { init: ['1', '0'] }), "y''+y=0, y(0)=1, y'(0)=0")
check('2 階の空欄は既定の値', exactOdeSource("y''+y=0", "y''+y=0", S2, { init: ['2', ''] }), "y''+y=0, y(0)=2, y'(0)=0")
check('2 階の欄が全部空なら足さない', exactOdeSource("y''+y=0", "y''+y=0", S2, { init: ['', ''] }), "y''+y=0")
check('行の条件に足りない成分を同じ点で足す', exactOdeSource("y''+y=0,y(1)=2", "y''+y=0,y(1)=2", S2, { init: ['', '3'] }), "y''+y=0,y(1)=2, y'(1)=3")
check('行の条件に足りない成分の空欄は既定の値', exactOdeSource("y''+y=0,y(0)=2", "y''+y=0,y(0)=2", S2, undefined), "y''+y=0,y(0)=2, y'(0)=0")
check('境界値問題はそのまま', exactOdeSource("y''+y=0,y(0)=1,y(pi)=0", "y''+y=0,y(0)=1,y(\\pi)=0", S2, { init: ['1', '0'] }), "y''+y=0,y(0)=1,y(pi)=0")
check('連立', exactOdeSource("x'=-y,y'=x", "x'=-y,\\ y'=x", ['x', 'y'], { init: ['', '2'] }), "x'=-y,y'=x, x(0)=1, y(0)=2")
check('常微分方程式でない行', exactOdeSource('x^2', 'x^2', undefined, undefined), 'x^2')

// 別の行に書いた条件（文書 33 の TI7）
const given = (rows: [string, string[]?][]) => [...givenConditions(rows.map(([latex, states], id) => ({ id, latex, states })))].map(([id, g]) => [id, g.latex, g.rows.join()])
check('下の 2 行の条件', given([["y''+y=0", S2], ['y(0)=2'], ["y'(0)=1"]]), [[0, "y(0)=2,\\ y'(0)=1", '1,2']])
check('1 行に 2 つ', given([["y''+y=0", S2], ["y\\left(0\\right)=2,\\ y'\\left(0\\right)=1"]]), [[0, "y\\left(0\\right)=2,\\ y'\\left(0\\right)=1", '1']])
check('上に書いた条件', given([['y(0)=2'], ["y'=y", S1]]), [[1, 'y(0)=2', '0']])
check('近い上の方程式に付く', given([["y'=y", S1], ['y(0)=2'], ["y''+y=0", S2], ['y(0)=3'], ["y'(0)=1"]]), [[0, 'y(0)=2', '1'], [2, "y(0)=3,\\ y'(0)=1", '3,4']])
check('導関数の条件は 1 階の式に付かない', given([["y''+y=0", S2], ["y'=y", S1], ["y'(0)=1"]]), [[0, "y'(0)=1", '2']])
check('境界の条件', given([["y''+y=0", S2], ['y(0)=0'], ['y(\\pi)=1']]), [[0, 'y(0)=0,\\ y(\\pi)=1', '1,2']])
check('連立', given([["x'=-y,\\ y'=x", ['x', 'y']], ['x(0)=1'], ['y(0)=0']]), [[0, 'x(0)=1,\\ y(0)=0', '1,2']])
check('方程式の行の条件が先', given([["y'=y,y(0)=1", S1], ['y(0)=5']]), [])
check('ほかの文字・方程式なし', [given([["y'=y", S1], ['f(0)=1'], ['y=2'], ['y(0)=2+x,z=1']]), given([['y(0)=2']])], [[], []])

check('そろった後の行は、条件でなく主張', given([["x'=1,\\ y'=t,\\ x(0)=0,\\ y(0)=0", ['x', 'y']], ['y(2)=2']]), [])
check('別の行でそろった後も', given([["y'=y", S1], ['y(0)=1'], ['y(1)=e']]), [[0, 'y(0)=1', '1']])
const uses = (rows: [string, string[]?][]) => {
  const list = rows.map(([latex, states], id) => ({ id, latex, states }))
  return [...solutionUses(list, givenConditions(list))]
}
check('解の値を使う行', uses([["y'=y", S1], ['y(0)=1'], ['y(1)=e'], ["y'\\left(1\\right)>0"], ['y=2x']]), [[2, "y'=y,\\ y(0)=1"], [3, "y'=y,\\ y(0)=1"]])
check('条件が足りなければ使わない', uses([["y''+y=0", S2], ['y(0)=1'], ['y=y(2)']]), [])
check('方程式が下でも', uses([['y(1)<3'], ["y'=y,y(0)=1", S1]]), [[0, "y'=y,y(0)=1"]])

check('方程式の無い条件', ["y(0)=2", "y'(1)=3", 'y(2)=4', 'f(0)=1', "x(0)=1,\\ y(0)=2", 'y=2'].map(looseCondition), [['y'], ['y'], null, null, ['x', 'y'], null])

// 関数の定義 h(s)=(1+3s)e^{3s} は、初期条件ではない（検算 q10）
check('関数の定義と条件', [String.raw`h(s)=(1+3s)e^{3s}`, 'h(0)=1', 'h(a)=2'].map((l) => initialRow(l) !== null), [false, true, true])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('odeConditions.ts: すべて成功')
