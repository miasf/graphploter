// ε と δ のサンプル（文書 30 の DF3）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
/** 帯の幅 ε は、図のスライダー ε で決める */
const EPS = { 'view.nbeps': String.raw`\varepsilon` }

export const SAMPLES: ViewSamples = {
  '極限': [
    {
      label: 'ε を決めると δ が決まる — x² を 4 ± ε の帯に入れる x は 2 か所にあるが、x → 2 で使えるのは 2 のまわりだけ（ε を動かすと δ = √(4 + ε) − 2）',
      flat: true,
      openFolder: true,
      play: 'varepsilon',
      view: { dims: 3, half: 4, xy: [-3.5, 3.5, -1, 7.5] },
      items: [
        { latex: String.raw`\varepsilon=1.5`, param: 'varepsilon', options: slider(0.1, 3) },
        { latex: String.raw`\lim_{x\to2}x^2`, options: { color: BLUE, view: { nbhd: true, nbeps: 1.5 }, fieldExprs: EPS } },
      ],
    },
    {
      label: '連続なのに、点によらない δ が無い — 1/x は 0 に近い点ほど δ が小さくなる（下のグラフが 0 へ落ちる。点 a もつかんで動かせる）',
      flat: true,
      openFolder: true,
      play: 'varepsilon',
      view: { dims: 3, half: 3, xy: [-0.3, 2.5, -0.6, 6] },
      items: [
        { latex: String.raw`\varepsilon=0.8`, param: 'varepsilon', options: slider(0.2, 2) },
        {
          latex: String.raw`y=\frac{1}{x}`,
          options: { color: RED, view: { nbhd: true, nbeps: 0.8, nbat: 0.5, nbuni: true, nbends: 'oc', nblo: 0, nbhi: 2 }, fieldExprs: EPS },
        },
      ],
    },
  ],
  '数値計算と信号': [
    {
      label: '揺れが収まるまでの時間 — 減っていく振動が、目標 ± ε の帯に入ったきり出なくなる所（ε を狭めると遅く、減り方 k を強めると早い）',
      flat: true,
      openFolder: true,
      play: 'varepsilon',
      view: { dims: 3, half: 8, xy: [-0.8, 13, -1, 8.5] },
      items: [
        { latex: String.raw`\varepsilon=1`, param: 'varepsilon', options: slider(0.2, 3) },
        { latex: 'k=0.4', param: 'k', options: slider(0.3, 1) },
        { latex: String.raw`\lim_{x\to\infty}4\left(1-e^{-kx}\cos\left(4x\right)\right)`, options: { color: BLUE, view: { nbhd: true, nbeps: 1 }, fieldExprs: EPS } },
      ],
    },
  ],
}
