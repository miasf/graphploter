// 番号・点ごとの集合（文書 26 の SN16）のサンプル。欄「集合の書き方」の終わりに足される。題と式は自分たちのもの。
// スライダーの名前に w・x・y・z・t・r を使わない。定義の行も見せて、値を入れた 1 つが図になることを並べる
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const SAMPLES: ViewSamples = {
  '集合の書き方': [
    {
      label: '1 つの式で、器を何枚も決める — F_a は「深さ a の器」。F_{1/4} の中に F_b がすっぽり入り、b を大きくするほど細くなる（b を ▶）',
      flat: true,
      play: 'b',
      view: { dims: 3, half: 4, xy: [-4.4, 4.4, -0.8, 5] },
      items: [
        { latex: 'b=1', param: 'b', options: slider(0.3, 4) },
        { latex: String.raw`F_a=\left\{\left(x,y\right)\mid y\ge ax^2\right\}`, options: { color: GRAY } },
        { latex: String.raw`F_{\frac14}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: String.raw`F_b`, options: { color: RED } },
        { latex: String.raw`\left(1,1\right)\in F_b`, options: { color: GREEN } },
      ],
    },
    {
      label: '図形を縦に切った、切り口の長さ — S_c（赤）は c での切り口。その長さを高さにした点（オレンジ）は、縁の差のグラフ（緑）の上を動き、いちばん長い所で頂上に来る（c を ▶）',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 4, xy: [-3.2, 3.2, -2.2, 4.4] },
      items: [
        { latex: 'c=0.6', param: 'c', options: slider(-1.5, 1.5) },
        { latex: String.raw`S=\left\{\left(x,y\right)\mid x^2-1\le y\le3-\left|x\right|\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: String.raw`S_x=\left\{y\mid\left(x,y\right)\in S\right\}`, options: { color: GRAY } },
        { latex: String.raw`\left\{\left(c,y\right)\mid y\in S_c\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`y=4-x^2-\left|x\right|\left\{y\ge0\right\}`, options: { color: GREEN } },
        { latex: String.raw`\left(c,\lambda\left(S_c\right)\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '点ごとに区間を決めて、並べると帯になる — F(x) は x の上に立てた区間。赤が c の上の 1 本、青が全部を並べたグラフ（c を ▶、幅は h）',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 4, xy: [-4.2, 4.2, -2.6, 2.6] },
      items: [
        { latex: 'c=1', param: 'c', options: slider(-4, 4) },
        { latex: 'h=0.6', param: 'h', options: slider(0.1, 1.2) },
        { latex: String.raw`F\left(x\right)=\left[\sin x-h,\sin x+h\right]`, options: { color: GRAY, view: { line: true } } },
        { latex: String.raw`\left\{\left(x,y\right)\mid y\in F\left(x\right)\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: String.raw`\left\{\left(c,y\right)\mid y\in F\left(c\right)\right\}`, options: { color: RED, lineWidth: 5 } },
      ],
    },
  ],
}
