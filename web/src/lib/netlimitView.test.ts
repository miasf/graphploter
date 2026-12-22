// 量が近づく極限（文書 28 の RL3）の画面の側: 届く文・広がりの帯の図形
import { latexToText } from './latex.ts'
import { bandPath, graphShapes } from './views/graphShapes.ts'

const raw = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  const [a, b] = [JSON.stringify(got), JSON.stringify(want)]
  if (a === b) return
  failures++
  console.error(`✗ ${name}\n  答え ${a}\n  期待 ${b}`)
}
const text = (s: string) => latexToText(s).replace(/ /g, '')

// 計算エンジンに届く文（core/tests/view_netlimit.rs の行と同じ形）
check('数列の項', text(raw`\lim_{a_n\to0}\left(1+a_n\right)^{\frac{1}{a_n}}`), '@mlim((a_(n)),(0))(1+a_(n))^(((1)/(a_(n))))')
check('2 変数の量', text(raw`\lim_{x^2+y^2\to0}\frac{x^2y}{x^4+y^2}`), '@mlim((x^(2)+y^(2)),(0))((x^(2)y)/(x^(4)+y^(2)))')
check('大きさが無限に', text(raw`\lim_{\left\|\left(x,y\right)\right\|\to\infty}\frac{xy}{x^2+y^2}`), '@mlim((@norm((x,y))),(∞))((xy)/(x^(2)+y^(2)))')

// 帯: 2 本の線の間。横は対数（1/2, 1/4, 1/8）で、右から左へ等しい間隔
const xs = [0.5, 0.25, 0.125]
const [hi, lo] = [[4, 2, 1], [0, 0, 0]]
const shapes = graphShapes(xs, [hi, lo], [true, false], 206, 72)
check('帯', bandPath(shapes, xs, hi, lo), 'M203,6L103,36L3,51L3,66L103,66L203,66Z')
// 値の無い段で切る。1 点だけの所は塗らない
const xs5 = [32, 16, 8, 4, 2]
const top = [1, 1, NaN, 1, 1]
const cut = bandPath(graphShapes(xs5, [top, [0, 0, 0, 0, 0]], [true, false], 206, 72), xs5, top, [0, 0, 0, 0, 0])
check('切れ目', cut.split('Z').length - 1, 2)
check('値が無い', bandPath(shapes, [0.5], [1], [0]), '')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('netlimitView: すべて成功')
