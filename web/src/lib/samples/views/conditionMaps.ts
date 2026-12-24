// 条件で決める写像のサンプル（文書 36 の RG5。計算エンジンの core/src/implicit_maps.rs）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })

export const SAMPLES: ViewSamples = {
  '関係と写像': [
    {
      label: '式に書けなくても、関数は決まる — 「3 乗と自分を足すと x になる数」。縦線をつかんで動かすと、曲線と交わる点はいつも 1 つ。だから g(10) も、傾き g′ も、ふつうの関数と同じに使える',
      flat: true,
      playFrames: false,
      view: { dims: 3, half: 6, xy: [-12, 12, -4, 4] },
      items: [
        { latex: R`y=g\left(x\right):\Leftrightarrow y^3+y=x`, options: { color: BLUE } },
        { latex: R`g\left(10\right)`, options: { color: RED } },
        { latex: R`y=g'\left(x\right)`, options: { color: GREEN } },
        { latex: R`\int_0^2g\left(x\right)dx`, options: { color: PURPLE } },
      ],
    },
    {
      label: '縦線が 2 回ぶつかったら、関数ではない — 「2 乗すると x になる数」は、x = 4 で −2 と 2 の 2 つ。ボタンで条件を 1 つ足すと、枝が 1 本だけ残って √x になる',
      flat: true,
      playFrames: false,
      view: { dims: 3, half: 6, xy: [-3, 10, -4, 4] },
      items: [
        { latex: R`y=k\left(x\right):\Leftrightarrow y^2=x`, options: { color: BLUE } },
        { latex: R`k\left(4\right)`, options: { color: RED } },
        { latex: R`y=h\left(x\right):\Leftrightarrow y\ge0\land y^2=x`, options: { color: GREEN, visible: false } },
        { latex: R`h\left(4\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '惑星は、いつどこにいるか — 時刻 s から角度 E を出す式は無く、「E − a sin E = s」という条件だけがある。▶ で惑星が回り、太陽に近い所ほど速い。a を 0 にすると、円の上を同じ速さで回る',
      flat: true,
      play: 's',
      view: { dims: 3, half: 2, xy: [-2.2, 1.4, -1.3, 1.3] },
      items: [
        { latex: 'a=0.7', param: 'a', options: slider(0, 0.95, 0.05) },
        { latex: 's=1', param: 's', options: slider(0, 6.28, 0.02) },
        { latex: R`y=k\left(x\right):\Leftrightarrow y-a\sin y=x`, options: { color: PURPLE, visible: false } },
        { latex: R`\left(\cos t-a,\sqrt{1-a^2}\sin t\right)`, options: { color: BLUE } },
        { latex: R`\left(\cos k\left(s\right)-a,\sqrt{1-a^2}\sin k\left(s\right)\right)`, options: { color: RED } },
        { latex: R`\left(0,0\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '3 つの点から同じ距離にある点は、1 つだけ — 「A, B, C までの長さが全部等しい」という条件が、外側の円の中心を決める。黒い点をつかむと、赤い中心と円がついてくる',
      flat: true,
      playFrames: false,
      view: { dims: 3, half: 6, xy: [-5, 7, -4, 6] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-3, 5, 0.1) },
        { latex: 'b=4', param: 'b', options: slider(1, 5, 0.1) },
        { latex: R`A=\left(-2,-1\right)`, options: { visible: false } },
        { latex: R`B=\left(4,-1\right)`, options: { visible: false } },
        { latex: R`C=\left(a,b\right)`, options: { visible: false } },
        { latex: R`P=c\left(A,B,C\right):\Leftrightarrow\left\lVert P-A\right\rVert=\left\lVert P-B\right\rVert\land\left\lVert P-B\right\rVert=\left\lVert P-C\right\rVert`, options: { color: PURPLE } },
        { latex: R`Q=c\left(A,B,C\right)`, options: { visible: false } },
        { latex: R`\left(Q_1,Q_2\right)`, options: { color: RED } },
        { latex: R`\left(x-Q_1\right)^2+\left(y-Q_2\right)^2=\left(4-Q_1\right)^2+\left(1+Q_2\right)^2`, options: { color: RED } },
        { latex: R`\left[\left(-2,-1\right),\left(4,-1\right)\right]`, options: { color: BLUE } },
        { latex: R`\left(a,b\right)`, options: { color: '#000000' } },
      ],
    },
  ],
  '関数や集合を渡す定義': [
    {
      label: '最大公約数を、割り切りの言葉だけで決める — 「両方を割り切り、ほかの公約数より小さくない数」。計算のしかたは 1 つも書いていないのに、短い名前 gcd と同じ値になる。点の高さは、n と q の最大公約数。q を動かすと、割り切れる所だけが高くなる',
      flat: true,
      play: 'q',
      view: { dims: 3, half: 8, xy: [-1, 25, -2, 14] },
      items: [
        { latex: 'q=6', param: 'q', options: slider(1, 24, 1) },
        { latex: R`d=g\left(a,b\right):\Leftrightarrow d\mid a\land d\mid b\land\forall e\in\mathbb N\left(e\mid a\land e\mid b\Rightarrow e\le d\right)`, options: { color: PURPLE } },
        { latex: R`a_n=g\left(n,q\right)`, options: { color: BLUE } },
        { latex: R`g\left(q,18\right)`, options: { color: RED } },
        { latex: R`\gcd\left(q,18\right)`, options: { color: GREEN } },
      ],
    },
  ],
}
