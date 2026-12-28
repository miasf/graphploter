// 特異点・ほどき・絡み目のサンプル。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'

export const SAMPLES: ViewSamples = {
  '代数曲線と特異点': [
    {
      label: '円錐の先をほどく — ε を 0 から動かすと、先のとがった所が首の輪になるか、2 枚に離れる。消える輪の長さと、つながり方の変化を式の下に書く',
      openFolder: true,
      play: 'q',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: 'q=0.4', param: 'q', options: { slider: { min: -1, max: 1, complex: false, stack: false, step: 0.05, stepExpr: '0.05' } } },
        { latex: 'x^2+y^2-z^2=0', options: { color: BLUE, visible: false } },
        { latex: 'x^2+y^2-z^2=q', options: { color: RED } },
      ],
    },
    {
      label: '尖った点のまわりの三つ葉 — 複素数の曲線 z² + w³ = 0 を、原点を囲む球面で切った輪。立体射影で見ると結ばれている。指数を 2 と 2 にすると、1 回絡んだ 2 本になる',
      openFolder: true,
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: 'R=1', param: 'R', options: { slider: { min: 0.5, max: 1.5, complex: false, stack: false, step: 0.05, stepExpr: '0.05' } } },
        { latex: String.raw`\left\{(z,w)\in\mathbb{C}^2\mid z^2+w^3=0,\ \lvert z\rvert^2+\lvert w\rvert^2=R^2\right\}`, options: { color: RED } },
      ],
    },
  ],
}
