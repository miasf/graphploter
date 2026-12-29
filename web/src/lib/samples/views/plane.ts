// 平面の点の図形（文書 25 の FV12。凸包・三角形分割・いちばん近い点の領分）のサンプル。欄の題名（samples.ts の SAMPLE_GROUPS の title）
// ごとに書くと、その欄の終わりに足される。どれもスライダーか、点をつかんで動かせる。題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.02) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})
const R = String.raw

const BLUE = '#2d70b3'
const GREEN = '#388c46'
const RED = '#c74440'
const PURPLE = '#6042a6'
const DARK = '#222222'

/** 点の並び。最後に (a, b) を足す */
const list = (points: [number, number][]) => R`P=\left[${[...points.map((p) => p.join(',')), 'a,b'].map((p) => R`\left(${p}\right)`).join(',')}\right]`

export const SAMPLES: ViewSamples = {
  離散数学: [
    {
      label: 'ボロノイ図（8 つの店と新しい店の領域）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 5, xy: [-6, 6, -4, 4] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-5, 5) },
        { latex: 'b=0.6', param: 'b', options: slider(-3.5, 3.5) },
        {
          latex: list([[-4, 2.4], [-0.8, 2.9], [3, 2.3], [4.6, -0.7], [-4.4, -1.6], [-1.7, -0.4], [1.2, -2.6], [-1.9, -3.1]]),
          options: { color: DARK },
        },
        { latex: R`\operatorname{voronoi}\left(P\right)`, options: { color: DARK } },
      ],
    },
    {
      label: 'ドロネー三角形分割（4 点の外接円と辺の入れ替え）',
      flat: true,
      play: 's',
      view: { dims: 3, half: 3.5, xy: [-5, 5, -3.6, 3.6] },
      items: [
        { latex: 's=1.2', param: 's', options: slider(0.8, 3.2) },
        { latex: R`P=\left[\left(-2,0\right),\left(0,-s\right),\left(2,0\right),\left(0,s\right)\right]`, options: { color: RED } },
        { latex: R`\operatorname{delaunay}\left(P\right)`, options: { color: BLUE, view: { circles: true } } },
      ],
    },
  ],
  凸と不等式: [
    {
      label: '凸包（11 個の点を含む最小の凸集合）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 5, xy: [-6, 6, -4, 4] },
      items: [
        { latex: 'a=-0.5', param: 'a', options: slider(-5, 5) },
        { latex: 'b=1', param: 'b', options: slider(-3.5, 3.5) },
        {
          latex: list([[-2.4, -0.6], [-1.9, 1.7], [-1.1, -1.9], [-0.7, 0.4], [0.2, 2.3], [0.5, -0.9], [0.9, 1.1], [1.4, -2.1], [1.8, 0.2], [2.3, 1.6]]),
          options: { color: DARK },
        },
        { latex: R`\operatorname{hull}\left(P\right)`, options: { color: GREEN } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '最小全域木とドロネー三角形分割',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 5, xy: [-6, 6, -4, 4] },
      items: [
        { latex: 'a=0.4', param: 'a', options: slider(-5, 5) },
        { latex: 'b=0.2', param: 'b', options: slider(-3.5, 3.5) },
        {
          latex: list([[-4.7, 2.6], [-4.1, -0.4], [-3.4, -2.9], [-2.3, 1.2], [-1.6, 3.1], [-1.2, -1.7], [0.7, -3.2], [1.3, 2.2], [2.2, -1.1], [3.1, 3.2], [3.7, 0.7], [4.8, -2.3]]),
          options: { color: DARK },
        },
        { latex: R`\operatorname{delaunay}\left(P\right)`, options: { color: PURPLE, view: { tree: true } } },
      ],
    },
  ],
}
