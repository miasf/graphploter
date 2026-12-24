// 数列の値の上限・振動する集合の極限・条件つきの値域・微分方程式の範囲・点の並びの名前のサンプル（文書 33 の残りの組 2）。
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })

export const SAMPLES: ViewSamples = {
  数列: [
    {
      label: '上がる列と下がる列が、e をはさむ — (1 + 1/n)ⁿ の上限（青）と (1 + 1/n)ⁿ⁺¹ の下限は、同じ e。どちらの列にも e そのものは無い（○）。ε を狭めると、e に近い項の番号が大きくなる',
      flat: true,
      openFolder: true,
      play: 'varepsilon',
      view: { dims: 3, half: 1.2, xy: [1.7, 4.2, -0.75, 0.75] },
      items: [
        { latex: R`\varepsilon=0.2`, param: 'varepsilon', options: slider(0.02, 0.6) },
        { latex: R`\sup\left\{\left(1+\frac{1}{n}\right)^n\mid n\in\mathbb{N}\right\}`, options: { color: BLUE, view: { supev: true, supeps: 0.2 }, fieldExprs: { 'view.supeps': R`\varepsilon` } } },
        { latex: R`\inf\left\{\left(1+\frac{1}{n}\right)^{n+1}\mid n\in\mathbb{N}\right\}`, options: { color: RED, visible: false } },
      ],
    },
  ],
  集合の書き方: [
    {
      label: '上下にゆれ続ける端 — 区間 [0, 2 + sin n] の右の端（青が k 番目）は、1 と 3 の間を埋めつくすように動き、同じ所へは戻らない。何度でも届くのは 3 の手前まで（オレンジ。3 は入らない）、いつも入っているのは 1 まで（緑。1 は入る）。k を ▶',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 2.4, xy: [-0.6, 3.8, -1.3, 1.3] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(1, 60, 1) },
        { latex: R`A_n=\left[0,2+\sin n\right]`, options: { visible: false } },
        { latex: R`\left\{\left(x,0.6\right)\mid x\in\limsup_{n\to\infty}A_n\right\}`, options: { color: ORANGE, lineWidth: 6 } },
        { latex: R`\left\{\left(x,0\right)\mid0\le x\le2+\sin k\right\}`, options: { color: BLUE, lineWidth: 6 } },
        { latex: R`\left\{\left(x,-0.6\right)\mid x\in\liminf_{n\to\infty}A_n\right\}`, options: { color: GREEN, lineWidth: 6 } },
        { latex: R`3\in\limsup_{n\to\infty}A_n`, options: { color: ORANGE } },
        { latex: R`1\in\liminf_{n\to\infty}A_n`, options: { color: GREEN } },
      ],
    },
  ],
  '関数・Σ': [
    {
      label: '条件に合ういちばん大きい数が、急に飛ぶ — 灰色は x = t³ − at の曲線。x を決めたとき、t³ − at ≤ x となる t の最大が青。曲線の折り返しの所で、青は下の枝から上の枝へ飛び移る（a を ▶。a ≤ 0 なら飛ばない）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 3.4, xy: [-3.4, 3.4, -2.6, 2.6] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-1, 3, 0.05) },
        { latex: R`x=y^3-ay`, options: { color: GRAY, lineWidth: 2 } },
        { latex: R`y=\max\left\{t\mid t^3-at\le x\right\}`, options: { color: BLUE, lineWidth: 4 } },
      ],
    },
  ],
  常微分方程式: [
    {
      label: '決めた区間だけで解く — y′ = x − y を、0 ≤ x ≤ b の間だけ。b を動かすと、解はその先へ伸びていくが、もう描いた所は変わらない（b を ▶）',
      flat: true,
      play: 'b',
      view: { dims: 3, half: 5, xy: [-1, 7, -1.4, 5] },
      items: [
        { latex: 'b=3', param: 'b', options: slider(0.5, 6, 0.1) },
        { latex: R`y'=x-y,\ y\left(0\right)=3,\ 0\le x\le b`, options: { color: PURPLE, lineWidth: 4 } },
        { latex: R`y=x-1`, options: { color: GRAY, lineWidth: 2 } },
      ],
    },
  ],
}
