// 対数の軸のサンプル（文書 25 の FV23b）。view の範囲は本当の値で書き、log で横・縦を対数にする
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  '陽関数のグラフと特異点': [
    {
      label: 'ケプラーの第 3 法則（両対数グラフの直線）',
      flat: true,
      log: [true, true],
      view: { dims: 3, half: 10, xy: [0.2, 60, 0.1, 400] },
      items: [
        { latex: 'k=1.2', param: 'k', options: slider(1, 2, 0.05) },
        {
          latex: String.raw`\left[\left(0.387,0.241\right),\left(0.723,0.615\right),\left(1,1\right),\left(1.524,1.881\right),\left(5.203,11.86\right),\left(9.537,29.45\right),\left(19.19,84.02\right),\left(30.07,164.8\right)\right]`,
          options: { color: RED },
        },
        { latex: String.raw`y=x^{k}`, options: { color: BLUE } },
      ],
    },
    {
      label: '2 つの指数関数の和（片対数グラフ）',
      flat: true,
      log: [false, true],
      aspect: 5,
      view: { dims: 3, half: 10, xy: [0, 30, 0.3, 3000] },
      items: [
        { latex: 'a=900', param: 'a', options: slider(20, 2000, 10) },
        { latex: String.raw`y=a\cdot2^{-x}`, options: { color: GRAY } },
        { latex: String.raw`y=40\cdot2^{-\frac{x}{6}}`, options: { color: GREEN } },
        { latex: String.raw`y=a\cdot2^{-x}+40\cdot2^{-\frac{x}{6}}`, options: { color: RED } },
      ],
    },
  ],
  '数値計算と信号': [
    {
      label: 'バターワースフィルタの両対数グラフ',
      flat: true,
      log: [true, true],
      view: { dims: 3, half: 10, xy: [10, 100000, 0.0001, 5] },
      items: [
        { latex: 'c=500', param: 'c', options: slider(50, 5000, 50) },
        { latex: 'n=2', param: 'n', options: slider(1, 5, 1) },
        { latex: String.raw`y=\frac{1}{\sqrt{1+\left(\frac{x}{c}\right)^{2n}}}`, options: { color: BLUE } },
        { latex: String.raw`y=\left(\frac{c}{x}\right)^{n}`, options: { color: GRAY } },
        { latex: String.raw`x=c`, options: { color: RED } },
      ],
    },
  ],
}
