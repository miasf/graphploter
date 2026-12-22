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
      label: 'いちばん近い店の領分 — 8 軒の店があり、住む人はいちばん近い店へ行く。そこへ新しい店 (a, b) を置くと、まわりの店の領分が削られる。境目はどれも、2 軒から同じ遠さの線。どの店もつかんで動かせるので、よい場所を探せる',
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
      label: '三角形の切り方が入れ替わる瞬間 — どの三角形の外接円（うすい線）の中にも、ほかの点が入らないように切る。上下の点を離していくと、s = 2 で 4 つの点が同じ円に並び、そこを越えると真ん中の辺が縦から横に替わる',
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
      label: '点の群を輪ゴムで囲む — 全部の点を囲むいちばん小さい凸な形。点 (a, b) が中にある間は形も面積も変わらず、外へ出た分だけ輪ゴムが伸びる。囲んだ形は集合としても使え、area(hull(P)) で面積を測れる',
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
      label: '全部の町を、いちばん短い電線でつなぐ — 太い線が、合計の長さがいちばん短いつなぎ方。候補は点を結んだ三角形の辺（細い線）の中に必ずあるので、全部の組を比べなくてよい。町を動かすと、つなぎ替えが起きる',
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
