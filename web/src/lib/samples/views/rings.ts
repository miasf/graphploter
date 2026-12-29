// 環・体・加群のサンプル（文書 42 の ST8。core/src/rings.rs・core/src/views/rings.rs）
import { BLUE, GRAY, GREEN, ORANGE, PURPLE, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  対称性と群: [
    {
      label: '有限体 F₉ と乗法群の生成元',
      flat: true,
      view: { dims: 3, half: 9, xy: [-13, 13, -9, 9] },
      items: [
        { latex: R`K=\mathbb{F}_{3}\left[t\right]/\left(t^2+1\right)`, options: { color: BLUE } },
        { latex: R`a=\left[t\right]`, options: { visible: false } },
        { latex: R`a^2=-1`, options: { color: GRAY } },
        { latex: R`\forall x\in K\ \left(x\ne0\Rightarrow\exists y\in K\ xy=1\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: '剰余環のイデアルのハッセ図（n の約数との対応）',
      flat: true,
      view: { dims: 3, half: 9, xy: [-13, 13, -9, 9] },
      items: [
        knob('n', 12, 2, 36, 1),
        { latex: R`R=\mathbb{Z}/n\mathbb{Z}`, options: { visible: false } },
        { latex: R`\left\{I\mid I\trianglelefteq R\right\}`, options: { color: PURPLE } },
        { latex: R`R\text{ は整域}`, options: { color: GRAY } },
      ],
    },
    {
      label: '整数行列の剰余群と行列式（ℤ²/Aℤ²）',
      flat: true,
      view: { dims: 3, half: 7, xy: [-6, 10, -4, 8] },
      items: [
        knob('a', 3, 1, 6, 1),
        knob('b', 1, 0, 4, 1),
        { latex: R`A=\begin{pmatrix}a&b\\1&2\end{pmatrix}`, options: { visible: false } },
        { latex: R`\mathbb{Z}^{2}/A\mathbb{Z}^{2}`, options: { color: BLUE } },
      ],
    },
  ],
  数論と保型形式: [
    {
      label: '有限体の上の 3 次曲線（F₁₃ の解の集合）',
      flat: true,
      view: { dims: 3, half: 8, xy: [-4, 16, -1, 13] },
      items: [
        knob('a', 2, 0, 12, 1),
        knob('b', 3, 0, 12, 1),
        { latex: R`C=\left\{\left(x,y\right)\in\mathbb{F}_{13}^{2}\mid y^2=x^3+ax+b\right\}`, options: { color: RED } },
        { latex: R`\left|C\right|`, options: { visible: false } },
        { latex: R`\forall\left(x,y\right)\in C,\ \left(x,-y\right)\in C`, options: { color: GRAY } },
      ],
    },
    {
      label: '方程式 x² + c = 0 の解と数の範囲',
      flat: true,
      view: { dims: 3, half: 10, xy: [-14, 14, -10, 10] },
      items: [
        knob('c', 1, -6, 6, 1),
        { latex: R`V_{\mathbb{F}_{29}}\left(x^2+c\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '2 次体 ℚ(√2) の共役とノルム',
      flat: true,
      view: { dims: 3, half: 6, xy: [-9, 9, -6, 6] },
      items: [
        knob('a', 3, -5, 5, 1),
        knob('b', 1, -4, 4, 1),
        { latex: R`K=\mathbb{Q}\left(\sqrt{2}\right)`, options: { visible: false } },
        { latex: R`a+b\sqrt{2}\text{ in }K`, options: { color: GREEN } },
        { latex: R`N_{K/\mathbb{Q}}\left(a+b\sqrt{2}\right)`, options: { visible: false } },
      ],
    },
  ],
}
