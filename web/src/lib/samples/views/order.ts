// 束のハッセ図・補元・含意・演算の組から作れる関数のサンプル（文書 32 の BA5）。欄の題名ごとに書くと、その欄の終わりに足される。
// ⚙ の鍵は core/src/views/order.rs の頭
import { BLUE, PURPLE, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '約数の束のハッセ図（最大公約数と最小公倍数）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-2.6, 2.9, -0.7, 4.8] },
      items: [
        knob('n', 36, 2, 60, 1),
        { latex: R`D=\left\{d\in\mathbb{N}\mid d\mid n\right\}`, options: { visible: false } },
        { latex: R`K=\left(D,\mid\right)`, options: { visible: false } },
        { latex: R`\operatorname{hasse}\left(K\right)`, options: { color: BLUE, view: { ordershow: 'path' } } },
      ],
    },
    {
      label: '相対擬補元（ハイティング代数の含意）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-2.6, 2.9, -0.7, 4.8] },
      items: [
        knob('a', 6, 1, 36, 1),
        knob('b', 2, 1, 36, 1),
        { latex: R`D=\left\{1,2,3,4,6,9,12,18,36\right\}`, options: { visible: false } },
        { latex: R`K=\left(D,\gcd,\operatorname{lcm},x\mapsto\frac{36}{x},1,36\right)`, options: { visible: false } },
        { latex: R`\operatorname{hasse}\left(K,\left\{z\in D\mid\gcd\left(a,z\right)\mid b\right\}\right)`, options: { color: BLUE } },
        { latex: R`6\Rightarrow_{K}2` },
      ],
    },
    {
      label: '分配法則を満たさない束（M₃ と N₅）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2.4, xy: [-2.2, 2.6, -0.8, 3.6] },
      items: [
        knob('k', 5, 4, 5, 1),
        { latex: R`K=\left(\left\{1,2,3,k,60\right\},\mid\right)`, options: { visible: false } },
        { latex: R`\operatorname{hasse}\left(K\right)`, options: { color: PURPLE, view: { ordershow: 'dist' } } },
        { latex: R`K\models x\land\left(y\lor z\right)=\left(x\land y\right)\lor\left(x\land z\right)` },
      ],
    },
    {
      label: '論理関数の完備性（NAND と AND で作れる関数）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4.4, xy: [-4.4, 5, -2, 6] },
      items: [
        knob('a', 1, 0, 1, 1),
        { latex: R`f\left(x,y\right)=a\oplus\left(x\land y\right)`, options: { visible: false } },
        { latex: R`\operatorname{gen}\left(f\right)`, options: { color: RED } },
      ],
    },
  ],
}
