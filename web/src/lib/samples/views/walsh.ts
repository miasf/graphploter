// ブール関数のスペクトル・雑音安定性・多重線形の拡張のサンプル（文書 32 の BA4）。欄の題名ごとに書くと、その欄の終わりに足される
import { BLUE, GRAY, GREEN, ORANGE, PURPLE, RED, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: 'ウォルシュ–フーリエ展開（3 変数の論理関数）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-0.6, 8, -4.4, 2.4] },
      items: [
        knob('a', 1, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(x\land y\right)\lor\left(a\land z\land\left(x\lor y\right)\right)`, options: hidden },
        { latex: R`\operatorname{walsh}\left(f\right)`, options: { color: BLUE, view: { wpick: 1 } } },
      ],
    },
    {
      label: 'ノイズ安定性（多数決とパリティの比較）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.3, xy: [-1.3, 1.3, -1.2, 1.2] },
      items: [
        knob('c', 0.6, -1, 1, 0.02),
        { latex: R`d\left(x,y,z\right)=x\lor\left(x\land y\land z\right)`, options: hidden },
        { latex: R`m\left(x,y,z\right)=\left(x\land y\right)\lor\left(y\land z\right)\lor\left(z\land x\right)`, options: hidden },
        { latex: R`p\left(x,y,z\right)=x\oplus y\oplus z`, options: hidden },
        { latex: R`y=\operatorname{Stab}_x\left(d\right),\ -1\le x\le1`, options: { color: RED } },
        { latex: R`y=\operatorname{Stab}_x\left(m\right),\ -1\le x\le1`, options: { color: BLUE } },
        { latex: R`y=\operatorname{Stab}_x\left(p\right),\ -1\le x\le1`, options: { color: GREEN } },
        { latex: R`\left(c,\operatorname{Stab}_c\left(d\right)\right)`, options: { color: RED } },
        { latex: R`\left(c,\operatorname{Stab}_c\left(m\right)\right)`, options: { color: BLUE } },
        { latex: R`\left(c,\operatorname{Stab}_c\left(p\right)\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '論理関数の多重線形拡張（確率による補間）',
      openFolder: true,
      view: { dims: 3, half: 1.1, xy: [-0.15, 1.15, -0.15, 1.15] },
      items: [
        knob('c', 0.4, 0, 1, 0.02),
        { latex: R`f\left(x,y,z\right)=\left(x\land\lnot y\right)\lor z`, options: hidden },
        { latex: R`g\left(x,y,z\right)=\operatorname{mle}\left(f\right)`, options: hidden },
        { latex: R`z=g\left(x,y,c\right),\ 0\le x\le1,\ 0\le y\le1`, options: { color: PURPLE } },
        { latex: R`\left(0,0,g\left(0,0,c\right)\right)`, options: { color: ORANGE } },
        { latex: R`\left(1,0,g\left(1,0,c\right)\right)`, options: { color: ORANGE } },
        { latex: R`\left(0,1,g\left(0,1,c\right)\right)`, options: { color: ORANGE } },
        { latex: R`\left(1,1,g\left(1,1,c\right)\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: 'ブール微分の期待値と確率の偏微分',
      openFolder: true,
      view: { dims: 3, half: 1.2, xy: [-0.15, 1.15, -0.15, 1.15] },
      items: [
        knob('a', 0, 0, 1, 1),
        { latex: R`f\left(x,y\right)=\left(x\oplus y\right)\lor\left(a\land x\land y\right)`, options: hidden },
        { latex: R`g\left(x,y\right)=\operatorname{mle}\left(f\right)`, options: hidden },
        { latex: R`h\left(x,y\right)=\operatorname{mle}\left(\frac{\partial f}{\partial x}\right)`, options: hidden },
        { latex: R`z=\frac{\partial g}{\partial x},\ 0\le x\le1,\ 0\le y\le1`, options: { color: RED } },
        { latex: R`z=h\left(x,y\right),\ 0\le x\le1,\ 0\le y\le1`, options: { color: BLUE } },
        { latex: R`z=0,\ 0\le x\le1,\ 0\le y\le1`, options: { color: GRAY } },
      ],
    },
  ],
}
