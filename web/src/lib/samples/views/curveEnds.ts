// 曲線の端の ○ のサンプル（文書 26 の SN11）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'

export const SAMPLES: ViewSamples = {
  '数学の記法': [
    {
      label: '両端を含まない円弧（端点が弧に含まれる条件）',
      flat: true,
      view: { dims: 3, half: 1.4, xy: [-1.8, 1.8, -1.4, 1.4] },
      items: [
        { latex: 'a=4', param: 'a', options: slider(0.5, 7.5) },
        { latex: String.raw`\left\{\left(\cos s,\sin s\right)\mid0<s<a\right\}`, options: { color: BLUE, lineWidth: 5 } },
      ],
    },
    {
      label: '自己交差する曲線の端点（リサジュー曲線）',
      flat: true,
      view: { dims: 3, half: 1.3, xy: [-1.6, 1.6, -1.3, 1.3] },
      items: [
        { latex: 'a=2.5', param: 'a', options: slider(0.5, 6.2) },
        { latex: String.raw`\left\{\left(\sin s,\sin2s\right)\mid0<s<a\right\}`, options: { color: RED, lineWidth: 5 } },
      ],
    },
    {
      label: '端点を含まない放物線と 1 点の合併',
      flat: true,
      view: { dims: 3, half: 1, xy: [-1.5, 1.5, -0.4, 1.5] },
      items: [
        { latex: 'a=0.4', param: 'a', options: slider(-1, 1, 0.1) },
        {
          latex: String.raw`\left\{\left(x,y\right)\mid y=x^2,-1<x<1\right\}\cup\left\{\left(a,a^2\right)\right\}`,
          options: { color: GREEN, lineWidth: 5 },
        },
      ],
    },
  ],
}
