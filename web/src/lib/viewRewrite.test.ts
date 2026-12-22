// つかんだ点の書き戻し（文書 25 の FV0b。views/rewrite.ts）のテスト。実行: npm test
import { latexToText } from './latex.ts'
import { engineNumbers, latexNumbers, rewriteNumber } from './views/rewrite.ts'

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
}

const r = String.raw
check('点の 1 つ目', rewriteNumber(r`\operatorname{viewprobe}\left(\left(1,2\right),5\right)`, 0, 3.25), r`\operatorname{viewprobe}\left(\left(3.25,2\right),5\right)`)
check('点の 2 つ目を負に', rewriteNumber(r`\operatorname{viewprobe}\left(\left(1,2\right),5\right)`, 1, -0.5), r`\operatorname{viewprobe}\left(\left(1,-0.5\right),5\right)`)
check('負の数を正に', rewriteNumber(r`\operatorname{viewprobe}\left(\left(1,-2\right),5\right)`, 1, 4), r`\operatorname{viewprobe}\left(\left(1,4\right),5\right)`)
check('負の数を負に', rewriteNumber(r`\operatorname{viewprobe}\left(\left(-1,-2\right),5\right)`, 0, -7), r`\operatorname{viewprobe}\left(\left(-7,-2\right),5\right)`)
check('0 に符号を付けない', rewriteNumber(r`\left(-1,2\right)`, 0, -0), r`\left(0,2\right)`)
check('並びの 3 つ目の点', rewriteNumber(r`P=\left[\left(0,1\right),\left(1,2\right),\left(3,2\right)\right]`, 4, 3.5), r`P=\left[\left(0,1\right),\left(1,2\right),\left(3.5,2\right)\right]`)
check('添字は数えない', rewriteNumber(r`P_1=\left(2,3\right)`, 0, 5), r`P_1=\left(5,3\right)`)
check('順の違う式（根の次数は後ろ）', rewriteNumber(r`\left(\sqrt[3]{8},4\right)`, 0, 9), r`\left(\sqrt[3]{9},4\right)`)
check('べき', rewriteNumber(r`\left(x^2,4\right)`, 0, 12), r`\left(x^{12},4\right)`)
check('べきを負に', rewriteNumber(r`x^2`, 0, -1), r`x^{-1}`)
check('波括弧の無い分数', rewriteNumber(r`\left(\frac12,4\right)`, 1, 7), r`\left(\frac17,4\right)`)
check('波括弧の無い分数を 2 桁に', rewriteNumber(r`\left(\frac12,4\right)`, 0, 10), r`\left(\frac{10}2,4\right)`)
check('引き算の後ろを負に', rewriteNumber(r`y=x-3`, 0, -2), r`y=x-\left(-2\right)`)
check('小さい数は指数で書かない', rewriteNumber(r`\left(1,2\right)`, 0, 1e-7), r`\left(0.0000001,2\right)`)
check('無い番号', rewriteNumber(r`\left(1,2\right)`, 5, 3), null)
check('有限でない値', rewriteNumber(r`\left(1,2\right)`, 0, NaN), null)
check('読めない式', rewriteNumber(r`\left(1,`, 0, 3), null)
check('行列', rewriteNumber(r`\begin{pmatrix}1&-2\\3&4\end{pmatrix}`, 1, 5), r`\begin{pmatrix}1&5\\3&4\end{pmatrix}`)

check('LaTeX の数', latexNumbers(r`\frac12+x^{34}+\text{a1}5.5`).map((l) => [l.from, l.to, l.braces]), [[5, 6, true], [6, 7, true], [11, 13, false], [24, 27, false]])
check('文の数（名前の中・添字は除く）', engineNumbers('hyp2F1 (1,2;3.5;x_1)+"F1"+a_(2)'), [1, 2, 3.5, 2])
// 書き換えた式を変換すると、その数だけが変わる
for (const [latex, k] of [[r`\operatorname{descent}\left(f,\left(4,1\right),0.1,20\right)`, 2], [r`\left\{\left(1,2\right),\left(3,4\right)\right\}`, 3]] as const) {
  const before = engineNumbers(latexToText(latex))
  const after = engineNumbers(latexToText(rewriteNumber(latex, k, 77)!))
  check(`${latex} の ${k} 番目だけ`, after, before.map((v, j) => (j === k ? 77 : v)))
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('viewRewrite: すべて成功')
