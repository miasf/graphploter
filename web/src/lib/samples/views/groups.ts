// 有限の群のサンプル（文書 42 の ST5）: 剰余類の色分け・正規でない部分群・第一同型定理・軌道
import { knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  '対称性と群': [
    {
      label: '剰余類とラグランジュの定理（ℤ/12ℤ の部分群）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-3, 13, -0.5, 10.5] },
      items: [
        knob('a', 1, 0, 11, 1),
        knob('d', 4, 1, 12, 1),
        { latex: String.raw`G=\mathbb{Z}/12\mathbb{Z}`, options: hidden },
        { latex: String.raw`H=\left\langle d\right\rangle`, options: hidden },
        { latex: String.raw`a+H` },
        { latex: String.raw`\left[G:H\right]`, options: hidden },
        { latex: String.raw`\left|G\right|=\left[G:H\right]\,\left|H\right|`, options: hidden },
      ],
    },
    {
      label: '左剰余類・右剰余類と正規部分群（3 次対称群）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-3, 14, -0.5, 10.7] },
      items: [
        knob('k', 2, 2, 3, 1),
        { latex: String.raw`G=S_3`, options: hidden },
        { latex: String.raw`H=\left\langle\left(1\ 2\ 3\right)^{4-k}\left(1\ 2\right)^{3-k}\right\rangle`, options: hidden },
        { latex: String.raw`H\trianglelefteq G` },
        { latex: String.raw`\forall g\in G\ \forall h\in H\ ghg^{-1}\in H`, options: hidden },
        { latex: String.raw`G/H`, options: hidden },
      ],
    },
    {
      label: '第一同型定理（ℤ/12ℤ の k 倍写像）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-2.5, 14.5, -0.5, 10.5] },
      items: [
        knob('k', 3, 0, 11, 1),
        { latex: String.raw`G=\mathbb{Z}/12\mathbb{Z}`, options: hidden },
        { latex: String.raw`f\left(x\right)=kx`, options: hidden },
        { latex: String.raw`f:G\to G`, options: hidden },
        { latex: String.raw`G/\ker f\cong\operatorname{im}f` },
        { latex: String.raw`\ker f`, options: hidden },
        { latex: String.raw`\forall a,b\in G\ f\left(a+b\right)=f\left(a\right)+f\left(b\right)`, options: hidden },
      ],
    },
    {
      label: 'バーンサイドの補題（4 個の玉の 2 色の塗り分け）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-2, 12, -0.3, 10.3] },
      items: [
        { latex: String.raw`G=D_4`, options: hidden },
        { latex: String.raw`X=\left\{0,1\right\}^4`, options: { ...hidden, view: { line: true } } },
        { latex: String.raw`G\curvearrowright X` },
        { latex: String.raw`\left|X/G\right|`, options: hidden },
        { latex: String.raw`\left|X/G\right|=\frac{1}{\left|G\right|}\sum_{g\in G}\left|X^g\right|`, options: hidden },
        { latex: String.raw`\left|X^{r}\right|`, options: hidden },
      ],
    },
  ],
}
