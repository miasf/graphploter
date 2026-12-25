// 教科書の短い書き方（文書 42 の ST1・ST10）のサンプル: 文字の元の写像の表・上半平面から円板への写像と Log の切れ目・直交する部分空間。
// 題と式は自分たちのもの。どれも開いたときに ▶ を押せるスライダーが 1 つある
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  関係と写像: [
    {
      label: '名前だけの 3 人に番号札を配る — a, b, c は数ではなく、互いに違う 3 つの元。a の札 k が 2 や 3 になると、ほかの人と同じ札になって 1 対 1 でなくなり、1 の札が余る（k を ▶）',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 3.5, xy: [-4.5, 4.5, -2.6, 2.6] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(1, 3, 1) },
        { latex: R`X=\left\{a,b,c\right\}`, options: { visible: false } },
        { latex: R`Y=\left\{1,2,3\right\}`, options: { visible: false, view: { line: true } } },
        { latex: R`f\left(a\right)=k`, options: { visible: false } },
        { latex: R`f\left(b\right)=2`, options: { visible: false } },
        { latex: R`f\left(c\right)=3`, options: { visible: false } },
        { latex: R`f\colon X\to Y`, options: { color: BLUE } },
        { latex: R`f\left(a\right)=f\left(b\right)`, options: { color: GRAY } },
        { latex: R`f\left(X\right)=Y`, options: { color: GRAY } },
      ],
    },
  ],
  等角写像: [
    {
      label: '上半平面を、円板に押し込める — 高さ c より上の点（虚部が c より大きい複素数）は、c = 0 なら単位円板の全部に、c を上げると 1 に触れたまま縮む円板に写る（c を ▶）。下の 2 行は Log の話: 負の実数が切れ目なので、積の Log は Log の和とは限らない',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2, xy: [-2.4, 2.4, -1.5, 2.1] },
      items: [
        { latex: 'c=0', param: 'c', options: slider(0, 2, 0.25) },
        { latex: R`f\left(z\right)=\frac{z-i}{z+i}`, options: { visible: false } },
        { latex: R`H=\left\{z\in\mathbb{C}\mid\operatorname{Im}z>c\right\}`, options: { visible: false } },
        { latex: R`f\left(H\right)`, options: { color: BLUE } },
        { latex: 'x^2+y^2=1', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`y=c`, options: { color: GREEN, lineWidth: 2 } },
        { latex: R`\operatorname{Log}\left(-1\right)=i\pi`, options: { color: GRAY } },
        { latex: R`\operatorname{Log}\left(zw\right)=\operatorname{Log}z+\operatorname{Log}w`, options: { color: GRAY } },
      ],
    },
  ],
  'ベクトル・行列': [
    {
      label: '床に垂直なのは、まっすぐ立てた線だけ — 床 A と直線 B の内積がいつも 0 になるのは、傾き k が 0 のときだけ。傾けると、下の行に 0 でない組が反例として出る（k を ▶）',
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'k=0.5', param: 'k', options: slider(-1, 1, 0.25) },
        { latex: R`A=\left\{x\in\mathbb{R}^3\mid x_3=0\right\}`, options: { color: BLUE } },
        { latex: R`B=\left\{\left(kt,0,t\right)\mid t\in\mathbb{R}\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: R`A\perp B`, options: { visible: false } },
        { latex: R`B=A^{\perp}`, options: { visible: false } },
        { latex: R`\forall a\in A\ \forall b\in B\ a\cdot b=0`, options: { color: PURPLE } },
      ],
    },
  ],
}
