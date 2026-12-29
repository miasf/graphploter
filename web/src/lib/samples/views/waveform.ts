// 0・1 の波形と決定図のサンプル（文書 32 の BA9）。欄の題名ごとに書くと、その欄の終わりに足される。⚙ の鍵は core/src/views/waveform.rs の頭
import { BLUE, PURPLE, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
const TREE: [number, number, number, number] = [-3.4, 3.4, -3.2, 3.2]

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '静的ハザードと冗長項',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-3, 7, -1, 6.4] },
      items: [
        knob('d', 2, 0, 4, 0.1),
        knob('c', 0, 0, 1, 1),
        { latex: R`x\left(t\right)=\begin{cases}1&t<0\\0&t\ge0\end{cases}`, options: hidden },
        { latex: R`h\left(t\right)=x\left(t\right)\lor\lnot x\left(t-d\right)\lor c`, options: { color: BLUE } },
      ],
    },
    {
      label: '二分決定図（BDD）と変数の順序',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5.6, xy: [-6.6, 6, -4.6, 4.6] },
      items: [
        { latex: R`f\left(x,p,y,q,z,r\right)=\left(x\land p\right)\lor\left(y\land q\right)\lor\left(z\land r\right)`, options: hidden },
        { latex: R`\operatorname{bdd}\left(f;x,y,z,p,q,r\right)`, options: { color: BLUE, view: { bddat: 48 } } },
      ],
    },
    {
      label: '二分決定図による論理式の同値判定',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: TREE },
      items: [
        knob('a', 0, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(x\land y\right)\lor\left(y\land z\right)\lor\left(z\land x\right)`, options: hidden },
        { latex: R`g\left(x,y,z\right)=\left(x\land\left(y\lor z\right)\right)\lor\left(\lnot x\land\left(\left(y\land z\right)\lor a\right)\right)`, options: hidden },
        { latex: R`\operatorname{bdd}\left(f;x,y,z\right)`, options: { color: BLUE, view: { bddat: 5 } } },
        { latex: R`\operatorname{bdd}\left(g;x,y,z\right)`, options: { color: PURPLE, view: { bddat: 5 } } },
      ],
    },
  ],
}
