// べき級数の収束円のサンプル（文書 33 の TS4）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'

const whole = (min: number, max: number, step = 1) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
/** 項の数は、図のスライダー N で決める */
const TERMS = { 'view.psn': 'N' }

export const SAMPLES: ViewSamples = {
  '複素数・特殊関数': [
    {
      label: 'べき級数は円の中だけで落ち着く — 係数 1/n の和が収束する点を、定義のとおりに書いた集合。項を増やすと円の外だけが大きくなり、和が 0 の点は円へ集まる。周の上で発散するのは ○ の 1 点だけ',
      flat: true,
      openFolder: true,
      play: 'N',
      view: { dims: 3, half: 2, xy: [-1.9, 1.9, -1.6, 1.6] },
      items: [
        { latex: 'N=6', param: 'N', options: whole(1, 30) },
        { latex: String.raw`a_n=\frac{1}{n}`, options: { visible: false, color: GREEN } },
        {
          latex: String.raw`\left\{z\in\mathbb{C}\mid\sum_{n=1}^{\infty}a_nz^n\text{ が収束}\right\}`,
          options: { color: BLUE, view: { pscircle: true, psn: 6, psx: -0.7, psy: 0.5 }, fieldExprs: TERMS },
        },
      ],
    },
    {
      label: '周の上には、確かめられない点もある — 番号がだんだん大きく飛ぶ和 Σ z^(n²)/n。向きを 15° ずつ回すと、項がくり返すので収束か発散かが言える。欄に √2 のような向きを書くと「確かめられません」になる',
      flat: true,
      openFolder: true,
      play: 'd',
      view: { dims: 3, half: 2.6, xy: [-2.6, 2.6, -2.2, 2.2] },
      items: [
        { latex: 'd=180', param: 'd', options: whole(0, 360, 15) },
        {
          latex: String.raw`\sum_{n=1}^{\infty}\frac{z^{n^2}}{n}`,
          options: { color: RED, view: { pscircle: true, psn: 30, psarc: true, psdeg: 180 }, fieldExprs: { 'view.psdeg': 'd' } },
        },
      ],
    },
  ],
  '極限': [
    {
      label: 'なめらかな曲線なのに、級数は ±1 で止まる — 1/(1 + x²) を 1 − x² + x⁴ − ⋯ で近づける。数直線の上には何も無いのに、±i で値が ∞ になるので、0 からの距離 1 の円より先へは届かない',
      flat: true,
      openFolder: true,
      play: 'N',
      view: { dims: 3, half: 2.4, xy: [-2.4, 2.4, -1.5, 2] },
      items: [
        { latex: 'N=3', param: 'N', options: whole(1, 24) },
        { latex: String.raw`y=\frac{1}{1+x^2}`, options: { color: GREEN } },
        {
          latex: String.raw`y=\sum_{n=0}^{\infty}\left(-1\right)^nx^{2n}`,
          options: { color: BLUE, view: { pscircle: true, psn: 3 }, fieldExprs: TERMS },
        },
        { latex: String.raw`x^2+y^2=1`, options: { color: RED } },
        { latex: String.raw`\left[i,-i\right]`, options: { color: RED } },
      ],
    },
  ],
}
