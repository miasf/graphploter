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
      label: '4 次元の直線を、大きさだけで見る — 複素数の等式 az + w = 1 の解の全部を、(ln|z|, ln|w|) の平面に写した領域。3 本の脚は、z・w・1 のうち 2 つが釣り合う向き。赤い点をつかんで動かすと、その大きさの解が 2 個・1 個・0 個のどれかを言う',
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
      label: '真ん中の穴が開く瞬間 — z + 1/z + w + 1/w = c の像。c が 4 を超えると、真ん中に解の無い穴が開く。橙の折れ線は、いちばん大きい項が 2 つ並ぶ所（像とは別の、骨組みの線）',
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
      label: '向きだけを見る — 1 + z + w + bzw = 0 の解の偏角の組。左右・上下の端はつながっていて、図はトーラスの上にある。b を 1 に近づけると、式が (1 + z)(1 + w) に分かれて、面が線につぶれる',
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
      label: '足し算が 0 になるとは、多角形が閉じること — 1 + z + w + 3zw の 4 つの項を、頭と尾でつないだ矢印。残った隙間の矢印が f の値で、s と p を動かして閉じた所が f = 0 の解',
      flat: true,
      play: 's',
      view: { dims: 3, half: 4 },
      items: [
        slider('s', 0.8, -2, 2),
        slider('p', 0.6, -2, 2),
        { latex: R`f\left(z,w\right)=1+z+w+3zw`, options: { visible: false } },
        { latex: R`\operatorname{termpolygon}\left(f,\left(s+pi,-0.5+0.3i\right)\right)`, options: { color: BLUE } },
      ],
    },
  ],
}
