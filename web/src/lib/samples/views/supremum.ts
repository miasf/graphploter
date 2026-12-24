// 上限・下限の証拠のサンプル（文書 33 の TS1）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })
/** 幅 ε は、図のスライダー ε で決める */
const EPS = { 'view.supeps': String.raw`\varepsilon` }

export const SAMPLES: ViewSamples = {
  '数列': [
    {
      label: 'どんなに 1 へ寄せても、まだ超える項がある — 1 − 1/n の上限 1 は、どの項とも等しくない（○）。ε を狭めると、1 − ε を超える初めの番号 n が大きくなる',
      flat: true,
      openFolder: true,
      play: 'varepsilon',
      view: { dims: 3, half: 1, xy: [-0.3, 1.7, -0.6, 0.6] },
      items: [
        { latex: String.raw`\varepsilon=0.3`, param: 'varepsilon', options: slider(0.02, 0.8) },
        { latex: String.raw`\sup\left\{1-\frac{1}{n}\mid n\in\mathbb{N}\right\}`, options: { color: BLUE, view: { supev: true, supeps: 0.3 }, fieldExprs: EPS } },
      ],
    },
    {
      label: 'ゆっくりでも、壁は無い — √n の伸びはだんだん遅くなるが、どこに b を置いても、それを超える項が見つかる（上界が 1 つも無い）',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 6, xy: [-1, 11, -3.6, 3.6] },
      items: [
        { latex: 'b=4.5', param: 'b', options: slider(0, 10, 0.1) },
        { latex: String.raw`\sup\left\{\sqrt{n}\mid n\in\mathbb{N}\right\}`, options: { color: PURPLE, view: { supev: true, supb: 4.5 }, fieldExprs: { 'view.supb': 'b' } } },
      ],
    },
  ],
  '点集合位相': [
    {
      label: '上限を、言葉の定義だけで書く — 2 行目が命令、3 行目が「上界の中の最小」、4 行目が「上界で、しかも少しでも下げると超えられる」。b を 1 から外すと、4 行目のどちらが崩れたかが見える',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 1.6, xy: [-0.8, 2.4, -0.96, 0.96] },
      items: [
        { latex: String.raw`S=\left\{s\mid0\le s<1\right\}`, options: { visible: false } },
        { latex: String.raw`\sup S`, options: { color: BLUE, visible: false, view: { supev: true, supeps: 0.25 }, fieldExprs: EPS } },
        { latex: String.raw`\min\left\{u\mid\forall s\in S,\ s\le u\right\}`, options: { color: PURPLE, visible: false, view: { supev: true, supeps: 0.25 }, fieldExprs: EPS } },
        {
          latex: String.raw`\left(\forall s\in S,\ s\le b\right)\land\left(\forall\varepsilon>0,\ \exists s\in S,\ s>b-\varepsilon\right)`,
          options: { color: RED, view: { supev: true, supeps: 0.25 }, fieldExprs: EPS },
        },
        { latex: 'b=1', param: 'b', options: slider(0.5, 1.5, 0.05) },
        { latex: String.raw`\varepsilon=0.25`, param: 'varepsilon', options: slider(0.05, 0.8) },
      ],
    },
  ],
}
