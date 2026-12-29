// 0・1 の関数の 4 つの展開を並べて見るサンプル。欄の題名ごとに書くと、その欄の終わりに足される。⚙ の鍵は core/src/views/truth_forms.rs の頭
import { BLUE, PURPLE, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
const BOX: [number, number, number, number] = [-0.4, 6.1, -1.6, 2.9]

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '論理関数の 4 種類の展開（係数の比較）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: BOX },
      items: [
        knob('a', 0, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(\left(1-a\right)\land\operatorname{maj}\left(x,y,z\right)\right)\lor\left(a\land\left(x\oplus y\oplus z\right)\right)`, options: { color: BLUE, view: { tf: true, tfpick: 26 } } },
      ],
    },
    {
      label: '部分関数と未定義の値（値を決めていない行）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: BOX },
      items: [
        knob('a', 0, 0, 1, 1),
        knob('b', 1, 0, 1, 1),
        { latex: R`f\left(x,y\right)=\begin{cases}y&x=1\\b&x<a\end{cases}`, options: { color: PURPLE, view: { tf: true, tfpick: 13, tfshow: 'whole' } } },
      ],
    },
  ],
}
