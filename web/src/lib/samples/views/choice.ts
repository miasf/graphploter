// 選んだ元（代表点）のサンプル（文書 28 の RL1。まとめて足すのは RL8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: 'どれを選んでも、この幅の中 — 0 から 2 のどこを選んでも、c³ − 3c は縦の帯（−2 から 2）を出ない。曲線の上の太い線は、選べる点の全部',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2.5, xy: [-2.6, 2.9, -2.6, 2.6] },
      items: [
        { latex: String.raw`f\left(x\right)=x^3-3x`, options: { color: BLUE } },
        { latex: String.raw`c\in\left[0,2\right]`, options: { color: GREEN, view: { pick: 'any' } } },
        { latex: String.raw`f\left(c\right)`, options: { color: ORANGE } },
        { latex: String.raw`\left(c,f\left(c\right)\right)`, options: { color: RED } },
        { latex: String.raw`\sup_{c}f\left(c\right)`, options: { color: PURPLE } },
      ],
    },
  ],
  '数値計算と信号': [
    {
      label: '標本点の取り方で、つなぐ曲線が変わる — 5 つの小区間から 1 つずつ選んだ点を通る多項式。点を端へ寄せると大きく波打ち、真ん中なら山の形に近い',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-3.2, 3.2, -1.2, 1.8] },
      items: [
        { latex: String.raw`f\left(x\right)=\frac{1}{1+x^2}`, options: { color: RED } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[-3,3\right],5\right)`, options: { color: BLUE } },
        { latex: String.raw`\zeta_k\in\left[x_{k-1},x_k\right]`, options: { color: GREEN } },
        { latex: String.raw`\left(\zeta_k,f\left(\zeta_k\right)\right)`, options: { color: GREEN } },
        { latex: String.raw`y=\operatorname{interp}\left(\left(\zeta_k,f\left(\zeta_k\right)\right)\right)\left(x\right)`, options: { color: PURPLE } },
      ],
    },
  ],
  '点集合位相': [
    {
      label: '輪から離れられない点 — 点 P をつかんで引っぱっても円の上だけを動き、P での接線と、P の座標の和が一緒に変わる',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2.4 },
      items: [
        { latex: String.raw`P\in\left\{\left(x,y\right)\mid x^2+y^2=4\right\}`, options: { color: RED, view: { px: 1.2, py: 1.6 } } },
        { latex: String.raw`P\cdot\left(x,y\right)=4`, options: { color: BLUE } },
        { latex: String.raw`P\cdot\left(1,1\right)`, options: { color: GREEN } },
      ],
    },
  ],
  '関数・Σ': [
    {
      label: '平らな傾きがどこかにある — 両端を結ぶ直線と同じ傾きになる場所 c を条件から選ぶ。緑の接線は、いつもその直線と平行（右の端 b をスライダーで動かす）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.6, 3.4, -1.6, 3.4] },
      items: [
        { latex: 'b=3', param: 'b', options: { slider: { min: 1, max: 3.2, complex: false, stack: false, step: 0.1, stepExpr: '0.1' } } },
        { latex: String.raw`f\left(x\right)=\frac{x^3}{4}-\frac{x^2}{2}-\frac{x}{2}+1`, options: { color: RED } },
        { latex: String.raw`m=\frac{f\left(b\right)-f\left(0\right)}{b}`, options: {} },
        { latex: String.raw`y=f\left(0\right)+m x,0\le x\le b`, options: { color: BLUE } },
        { latex: String.raw`c\in\left\{x\mid f'\left(x\right)=m,0<x<b\right\}`, options: { color: GREEN } },
        { latex: String.raw`y=f\left(c\right)+f'\left(c\right)\left(x-c\right)`, options: { color: GREEN } },
      ],
    },
  ],
}
