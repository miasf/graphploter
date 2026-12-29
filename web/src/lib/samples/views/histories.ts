// 順序と履歴を忘れない展開のサンプル（core/src/views/histories.rs）。1 題につき 1 個
import { BLUE, GREEN, ORANGE, PURPLE, RED, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '経路のシグネチャ（2 次の反復積分）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-0.8, 1.8, -0.6, 1.6] },
      items: [
        knob('a', 1, -0.5, 1.5, 0.05),
        knob('b', 0, -0.5, 1.5, 0.05),
        { latex: R`X=\left[\left(0,0\right),\left(a,b\right),\left(\frac{2}{5},\frac{3}{5}\right),\left(1,1\right)\right]`, options: hidden },
        { latex: R`\int_{s<t}dX^1_s\,dX^2_t`, options: { color: BLUE } },
      ],
    },
    {
      label: '時間順序指数とダイソン級数',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2.5, xy: [-2.6, 2.6, -1.6, 2.2] },
      items: [
        knob('c', 1, 0, 2, 0.05),
        { latex: R`A\left(s\right)=\begin{pmatrix}cs&-1\\1&-cs\end{pmatrix}`, options: hidden },
        { latex: R`\mathcal{T}\exp\left(\int_0^{\frac{3}{2}}A\left(s\right)\,ds\right)`, options: { color: PURPLE, lineWidth: 3, view: { exopen: true, exshow: 'sum', exn: 3 } } },
      ],
    },
    {
      label: 'ノイマン級数と逆行列 (I − λK)⁻¹',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-2.6, 3.4, -1.6, 2.8] },
      items: [
        knob('l', 0.8, -2.5, 2.5, 0.05),
        { latex: R`K=\begin{pmatrix}0&1\\\frac{1}{2}&0\end{pmatrix}`, options: hidden },
        { latex: R`\left(I-lK\right)^{-1}`, options: { color: RED, lineWidth: 3, view: { exopen: true, exshow: 'sum', exn: 8 } } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: 'ボルテラ級数による非線形系の応答（2 次まで）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-0.6, 4.6, -0.6, 3.6] },
      items: [
        knob('h', 3, -4, 4, 0.5),
        { latex: R`U=\left[1,2,-1,3,1,2,-2,1\right]`, options: hidden },
        { latex: R`H=\begin{pmatrix}1&h&0\\1&2&-1\\0&-1&\frac{1}{2}\end{pmatrix}`, options: hidden },
        { latex: R`y_t=\sum_{i=1}^{3}\frac{1}{i}U_{t-i}+\sum_{i=1}^{3}\sum_{j=1}^{3}H_{ij}U_{t-i}U_{t-j}`, options: { color: GREEN, view: { exopen: true, exshow: 'term', exn: 2, exat: 7 } } },
      ],
    },
  ],
  物理: [
    {
      label: '電荷の多重極展開（単極子・双極子・四重極子）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-2.2, 2.2, -1.8, 1.8] },
      items: [
        knob('q', 1, -2, 2, 0.1),
        { latex: R`z=\frac{1}{\sqrt{\left(x-\frac{1}{2}\right)^2+y^2}}+\frac{q}{\sqrt{\left(x+\frac{1}{2}\right)^2+y^2}}`, options: { color: ORANGE, view: { exopen: true, exshow: 'sum', exn: 2 } } },
      ],
    },
  ],
}
