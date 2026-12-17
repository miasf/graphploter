// complexEval.ts のテスト（#135）。実行: npm test
import { complexEvalSource, hasNonReal } from './complexEval.ts'
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const r = String.raw
const of = (latex: string) => complexEvalSource(latexToText(latex))

// 値の式は +0i を足す（i を書いた式と同じ道）
check('√−1', of(r`\sqrt{-1}`), '(sqrt(-1))+0i')
check('ln(−1)', of(r`\ln\left(-1\right)`), '(ln (-1))+0i')
check('∛−8', of(r`\sqrt[3]{-8}`), '(surd(-8,3))+0i')
check('リスト', of(r`\left[1,2\right]`), '([1,2])+0i')
check('変数のある式（+0i の式と同じ道）', of(r`\sqrt{x}`), '(sqrt(x))+0i')
// 足せない形
check('等式', of(r`y=\sqrt{x}`), null)
check('不等式', of(r`x<1`), null)
check('組', of(r`\left(1,2\right)`), null)
check('連立', of(r`x,y`), null)
check('命令の行', of(r`\operatorname{crit}f`), null)
check('積分の行', of(r`\int_0^1t^2dt`), null)
check('空', complexEvalSource('  '), null)

// 実数でない値
const v = (items: { re: number; im: number }[][]) => ({ shape: 'scalar' as const, items, total: items.length, numeric: false })
check('i は実数でない', hasNonReal(v([[{ re: 0, im: 1 }]])), true)
check('2 は実数', hasNonReal(v([[{ re: 2, im: 0 }]])), false)
check('丸めの虚部は実数', hasNonReal(v([[{ re: 1, im: 1e-17 }]])), false)
check('値なし', hasNonReal(undefined), false)
// 実数の式で途中の値が実数でない（√−1 · √−1。エンジンの (NaN, NaN)。文書 22 の D11）は ⚙ を案内する。0/0 の (NaN, 0) はしない
check('途中の値が実数でない', hasNonReal(v([[{ re: NaN, im: NaN }]])), true)
check('定義されない', hasNonReal(v([[{ re: NaN, im: 0 }]])), false)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('complexEval: すべて成功')
