// ブール関数の立方体・ブール微分・影響度・代数標準形・点を選んだ展開のサンプル（文書 32 の BA3）。欄の題名ごとに書くと、その欄の終わりに足される。
// ⚙ の鍵は core/src/views/cube.rs の頭
import { BLUE, ORANGE, PURPLE, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
const BOX: [number, number, number, number] = [-0.4, 1.4, -0.4, 1.4]

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: 'ブール関数の方向微分（立方体の辺と対角線）',
      openFolder: true,
      view: { dims: 3, half: 1, xy: BOX },
      items: [
        knob('a', 0, 0, 1, 1),
        knob('b', 0, 0, 1, 1),
        knob('c', 1, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(x\land\lnot y\right)\lor z`, options: { color: BLUE } },
        { latex: R`D_{\left(a,b,c\right)}f`, options: { color: RED } },
      ],
    },
    {
      label: 'ブール関数の 2 階微分（面の 4 頂点の和）',
      openFolder: true,
      view: { dims: 3, half: 1, xy: BOX },
      items: [
        knob('a', 0, 0, 1, 1),
        knob('b', 1, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(x\land y\land z\right)\oplus\left(a\land x\land y\right)\oplus\left(b\land y\land z\right)`, options: { color: BLUE } },
        { latex: R`D_xD_yf`, options: { color: ORANGE } },
        { latex: R`D_yD_zf`, options: { color: PURPLE } },
      ],
    },
    {
      label: 'ブール関数のテイラー展開',
      openFolder: true,
      view: { dims: 3, half: 1, xy: BOX },
      items: [
        knob('a', 1, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(x\land\lnot y\right)\lor\left(a\land z\right)`, options: { color: BLUE, view: { cubeplay: true, cubeat: 4 } } },
      ],
    },
    {
      label: 'ブール関数の影響度（4 次元の立方体）',
      openFolder: true,
      view: { dims: 3, half: 1, xy: BOX },
      items: [
        knob('a', 0, 0, 1, 1),
        { latex: R`g\left(x,y,z,w\right)=\left(x\land y\right)\oplus\left(a\land z\land w\right)`, options: { color: BLUE, view: { cubelit: 'all' } } },
      ],
    },
  ],
}
