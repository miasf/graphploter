// 確率の不等式を定義の式のまま書いた行のサンプル。欄の題名ごとに書くと、その欄の終わりに足される
import { BLUE, GRAY, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: 'チェビシェフの不等式（標準正規分布の裾の確率と c/a²）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-0.3, 4.2, -0.3, 1.8] },
      items: [
        { latex: R`X\sim N\left(0,1\right)`, options: { color: GRAY, ...hidden } },
        knob('c', 1, 0.1, 2, 0.1),
        { latex: R`\forall a>0\left(P\left(\left|X\right|\ge a\right)\le\frac{c}{a^2}\right)`, options: { color: BLUE, view: { line: true } } },
      ],
    },
  ],
}
