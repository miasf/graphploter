// 複素数の等式の、対数・偏角の平面での像（core/src/views/amoebas.rs）のサンプル。題と式は自分たちのもの。どれもスライダーで動く
import type { SampleItem } from '../../samples.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
const slider = (name: string, value: number, min: number, max: number, step = 0.05): SampleItem => ({
  latex: `${name}=${value}`,
  param: name,
  options: { slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } },
})
const BLUE = '#2d70b3'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'

export const SAMPLES: ViewSamples = {
  代数曲線と特異点: [
    {
      label: '複素直線のアメーバ（az + w = 1）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4 },
      items: [
        { latex: R`\left(z,w\right)\in\mathbb{C}^{2}` },
        slider('a', 1, 0.2, 5),
        { latex: R`az+w=1`, options: { visible: false } },
        { latex: R`\left(\ln\left|z\right|,\ln\left|w\right|\right)`, options: { color: BLUE, opacity: 0.45 } },
      ],
    },
    {
      label: 'ローラン多項式のアメーバと穴',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 4 },
      items: [
        slider('c', 6, 2, 12, 0.1),
        { latex: R`f\left(z,w\right)=z+\frac{1}{z}+w+\frac{1}{w}-c`, options: { visible: false } },
        { latex: R`\operatorname{amoeba}\left(f\right)`, options: { color: PURPLE, opacity: 0.4 } },
        { latex: R`\operatorname{dominant}\left(f\right)`, options: { color: ORANGE, lineWidth: 3, view: { ampfill: false } } },
      ],
    },
    {
      label: 'コアメーバ（複素数解の偏角の組）',
      flat: true,
      play: 'b',
      view: { dims: 3, half: 3.6 },
      items: [
        { latex: R`\left(z,w\right)\in\mathbb{C}^{2}` },
        slider('b', 3, 0.1, 4),
        { latex: R`1+z+w+bzw=0`, options: { visible: false } },
        { latex: R`\left(\arg z,\arg w\right)`, options: { color: BLUE, opacity: 0.45 } },
      ],
    },
    {
      label: '多項式の値とベクトルの和（閉じる多角形）',
      flat: true,
      play: 's',
      view: { dims: 3, half: 4 },
      items: [
        slider('s', 0.8, -2, 2),
        slider('q', 0.6, -2, 2),
        { latex: R`f\left(z,w\right)=1+z+w+3zw`, options: { visible: false } },
        { latex: R`\operatorname{termpolygon}\left(f,\left(s+iq,-0.5+0.3i\right)\right)`, options: { color: BLUE } },
      ],
    },
  ],
}
