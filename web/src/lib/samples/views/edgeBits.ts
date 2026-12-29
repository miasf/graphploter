// 格子の辺のビットと、出力の情報の量のサンプル（文書 32 の BA11）。欄の題名ごとに書くと、その欄の終わりに足される。⚙ の鍵は core/src/views/edge_bits.rs の頭
import { BLUE, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '閉路の上の排他的論理和（頂点の値の差）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-1, 5, -1, 5] },
      items: [
        knob('a', 1, 0, 3, 1),
        { latex: R`\phi\left(i,j\right)=\operatorname{mod}\left(ij+ai,2\right)`, options: hidden },
        { latex: R`e\left(p,q\right)=\phi\left(p\right)\oplus\phi\left(q\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: '論理関数の出力のエントロピー',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.2, xy: [-0.4, 2, -0.5, 1.4] },
      items: [
        knob('a', 0, 0, 1, 1),
        { latex: R`f\left(x,y\right)=\left(x\lor y\right)\land\lnot\left(a\land x\land y\right)`, options: hidden },
        { latex: R`\operatorname{entropy}\left(f\right)`, options: { color: BLUE } },
      ],
    },
  ],
}
