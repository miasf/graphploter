// 3 つの断面のサンプル（文書 30 の DF12）。行の ⚙「3 つの断面」（options.view）で開く。十字の位置の欄をスライダーに結んだ例もある
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。題は自分たちの言葉で
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'

export const SAMPLES: ViewSamples = {
  '連立方程式・不等式': [
    {
      label: 'シュタインメッツの立体の 3 方向の断面',
      view: { dims: 3, half: 1.4 },
      items: [
        { latex: 's=0.4', param: 's', options: slider(-1, 1) },
        {
          latex: R`\left\{\left(x,y,z\right)\mid x^2+y^2\le1,\ y^2+z^2\le1\right\}`,
          options: {
            color: BLUE,
            opacity: 0.5,
            view: { 'panel.slices': true, 'panel.sliceX': 0.3, 'panel.sliceY': 0.4, 'panel.sliceZ': 0.6 },
            fieldExprs: { 'view.panel.sliceY': 's' },
          },
        },
      ],
    },
  ],
  物理: [
    {
      label: '2 つの電子密度の和（中心の間隔と極大点）',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'a=1.2', param: 'a', options: slider(0, 2) },
        {
          latex: R`e^{-\left(\left(x-a\right)^2+y^2+z^2\right)}+e^{-\left(\left(x+a\right)^2+y^2+z^2\right)}`,
          options: { color: RED, view: { 'panel.slices': true, 'panel.sliceX': 0, 'panel.sliceY': 0, 'panel.sliceZ': 0 } },
        },
      ],
    },
  ],
  名前のある曲面: [
    {
      label: 'cos x + cos y + cos z = c の等値面と 3 方向の断面',
      view: { dims: 3, half: 6.3 },
      items: [
        { latex: 'c=0', param: 'c', options: slider(-2.5, 2.5) },
        {
          latex: R`\cos x+\cos y+\cos z=c`,
          options: { color: BLUE, opacity: 0.7, view: { 'panel.slices': true, 'panel.sliceX': 1, 'panel.sliceY': 1, 'panel.sliceZ': 1 } },
        },
      ],
    },
  ],
}
