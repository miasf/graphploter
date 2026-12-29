// 不定積分の条件の行の受け渡し（views/primitiveRows.ts）: F(0)=1 は名前の付かない行なので、F を使う行にだけ渡す
import { latexToText } from './latex.ts'
import { isConditionRow, primitiveName, primitiveRowsFor, sliderConditions, valueRowsOf } from './views/primitiveRows.ts'

function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → ${JSON.stringify(expected)}`)
}
const raw = String.raw
const text = (l: string) => latexToText(l)

for (const [latex, want] of [
  [raw`F\left(x\right)=\int x\,dx`, { name: 'F', slope: false }],
  [raw`F=\int x\,dx`, { name: 'F', slope: false }],
  [raw`F\in\int x\,dx`, { name: 'F', slope: false }],
  [raw`h\left(t\right)=\int\cos t`, { name: 'h', slope: false }],
  [raw`F\left(x\right)=\int_{0}^{x}t\,dt+C`, { name: 'F', slope: false }],
  [raw`F\in\left\{G\mid G'=x\right\}`, { name: 'F', slope: false }],
  [raw`F'\left(x\right)=x`, { name: 'F', slope: true }],
  [raw`\frac{d}{dx}F\left(x\right)=x`, { name: 'F', slope: true }],
  [raw`F'=x`, { name: 'F', slope: true }],
  // 微分方程式・ふつうの定義・定積分
  [raw`q'=p`, null],
  [raw`y'=x`, null],
  [raw`F\left(x\right)=x^2`, null],
  [raw`F\left(x\right)=\int_{0}^{1}t\,dt`, null],
  [raw`y=\int x\,dx`, null],
] as const) check(`名前 ${latex}`, primitiveName(text(latex)), want)

check('条件', ['F(0)=1', '1=F(0)', 'F(3)-F(1)=4', 'F(x)=x^(2)', 'F(0)<1', 'G(0)=1', 'a=F(0)'].map((s) => isConditionRow(s, 'F')), [true, true, true, false, false, false, false])

check('スライダーの点', ['F(a)=b', 'F(x)=b'].map((s) => isConditionRow(s, 'F', new Set(['a', 'b']))), [true, false])
check('スライダーの条件の行', sliderConditions(['F(x)=@int(x)(x)', 'F(a)=b', 'F(0)=1', 'g(a)=b'], new Set(['a', 'b'])), [1])

const rows = [raw`F\left(x\right)=\int x\,dx`, raw`F\left(0\right)=1`, raw`F\left(2\right)=3`, raw`F\left(2\right)`, raw`G\left(x\right)=F\left(x\right)+x`, raw`G\left(1\right)`, raw`y=x`].map(text)
// 定義の行には条件の全部、条件の形の行には上の条件だけ、関係の無い行には渡さない
check('渡す行', rows.map((_, k) => primitiveRowsFor(rows, k)), [[1, 2], [], [1], [1, 2], [1, 2], [1, 2], []])
// 導関数で決めた行も渡す（その行自身は、微分方程式の図のまま）
const slopes = [raw`F'\left(x\right)=x`, raw`F\left(0\right)=1`, raw`F\left(2\right)=3`].map(text)
check('導関数', slopes.map((_, k) => primitiveRowsFor(slopes, k)), [[], [0], [0, 1]])
check('dF=2x dx の行にも条件', primitiveRowsFor(['dF=2x dx', 'F(0)=1'], 0), [1])
check('微分方程式の行には渡さない', primitiveRowsFor(["F'(x)=2x", 'F(0)=1'], 0), [])
check('真偽だけの行（非表示でも計算する）', valueRowsOf(['a=1', 'F(x)= @int(x)(x)', 'F(a)=2', 'F(2)-F(1)=1', 'F(2)', 'y=F(x)+1', 'G(x)=2'], new Set(['a'])), [2, 3])
check('式で決めた f の導関数は、確かめる等式', ['f(x)=x^(2)', "f'(x)=2x", 'f(0)=0'].map((_, k, l) => primitiveRowsFor(l, k)), [[], [], []])
check('スライダーの点での値は、f を決めない', primitiveRowsFor(["f'(x)=2x", 'f(a)=3', 'f(2)'], 2, new Set(['a'])), [0, 1])
check('不定積分の無い一覧', primitiveRowsFor(['f(x)=x^(2)', 'f(0)=1'], 1), [])
console.log('primitiveRows.test.ts: ok')
