// 両端の決まった積分方程式と積分核のサンプル（計算エンジンは core/src/textbook/fredholm.rs、図は core/src/views/kernel.rs）。
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GRAY = '#8a8f98'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })

export const SAMPLES: ViewSamples = {
  '積分方程式・作用素・不動点反復': [
    {
      label: 'フレドホルム積分方程式（分離核 1 + xy と直線の解）',
      flat: true,
      play: 'lambda',
      view: { dims: 3, half: 4, xy: [-1.6, 2.6, -5, 5] },
      items: [
        { latex: R`\lambda=1`, param: 'lambda', options: slider(0, 2, 0.05) },
        { latex: R`u\left(x\right)=x+\lambda\int_0^1\left(1+xy\right)u\left(y\right)\,dy`, options: { color: RED, lineWidth: 4 } },
        { latex: 'y=x', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`\int_0^1u\left(x\right)\,dx` },
      ],
    },
    {
      label: 'フレドホルム積分方程式の数値解（核 min(x, y)）',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 1.5, xy: [-0.4, 1.4, -0.5, 4.5] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0.1, 1.3, 0.05) },
        { latex: R`u\left(x\right)=1+k^2\int_0^1\min\left(x,y\right)u\left(y\right)\,dy`, options: { color: BLUE, lineWidth: 6 } },
        { latex: R`y=\cos\left(kx\right)+\tan\left(k\right)\sin\left(kx\right)`, options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      label: 'フレドホルム積分方程式の離散化（核と重みの積和）',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.3, 3.5, -2.2, 2.6] },
      items: [
        {
          latex: R`u\left(x\right)=1+\frac{1}{\pi}\int_0^{\pi}\cos\left(x-y\right)u\left(y\right)\,dy`,
          options: { color: BLUE, view: { ikShow: 'row', ikBars: true, ikN: 8, ikX: 0.6 } },
        },
      ],
    },
    {
      label: '積分核の特異値展開（e^(−2|x − y|) の低階数近似）',
      play: 'n',
      view: { dims: 3, half: 1.1 },
      items: [
        { latex: 'n=2', param: 'n', options: slider(1, 12, 1) },
        {
          latex: R`u\left(x\right)=1+\int_{-1}^1e^{-2\left|x-y\right|}u\left(y\right)\,dy`,
          options: { color: BLUE, view: { ikShow: 'svd', ikPart: 'sum' }, fieldExprs: { 'view.ikR': 'n' } },
        },
      ],
    },
  ],
}
