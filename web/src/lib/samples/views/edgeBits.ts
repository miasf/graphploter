// 格子の辺のビットと、出力の情報の量のサンプル（文書 32 の BA11）。欄の題名ごとに書くと、その欄の終わりに足される。⚙ の鍵は core/src/views/edge_bits.rs の頭
import { BLUE, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '1 周して戻ると、必ず 0 — 頂点に 0（○）か 1（●）を置き、両端が違う辺だけを太くする。どの四角でも、どんな道でも、1 周する間に太い辺は偶数本。頂点をたたいても四角は変わらないが、辺を 1 本だけたたくと、両側の四角が塗られる。▶ で周りを 1 周、つまみで道を変える。a で頂点の模様が変わる',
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
      label: '答えを聞いて、どれだけ分かるか — 棒は、入力を全部同じ割合で試したときの、出力ごとの割合。半々に出る式（a = 1 の「どちらか一方だけ」）は 1 ビット。いつも 1 に近い式ほど、聞く前から分かっているので少ない。a = 0 は「どちらか」で 0.81 ビット。▶ で入力を 1 組ずつ入れる',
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
