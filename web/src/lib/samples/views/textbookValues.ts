// 教科書の文と値のサンプル（文書 33 の「残りの組 1（文と値）」）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const GRAY = '#888888'
const BLACK = '#000000'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })

export const SAMPLES: ViewSamples = {
  '数列': [
    {
      label: '級数の部分和と上界（望遠鏡和 Σ1/(k(k + 1))）',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 10, xy: [-0.25, 2.25, -0.35, 1.45] },
      items: [
        { latex: 'c=0.9', param: 'c', options: slider(0.5, 1.1, 0.05) },
        { latex: R`\left\{\left(\frac{n}{10},\sum_{k=1}^{n}\frac{1}{k\left(k+1\right)}\right)\mid n\in\left\{1,\dots,20\right\}\right\}`, options: { color: BLUE } },
        { latex: 'y=c', options: { color: RED, lineWidth: 3 } },
        { latex: R`\forall n\in\mathbb N,\ \sum_{k=1}^{n}\frac{1}{k\left(k+1\right)}<c`, options: { color: BLACK } },
      ],
    },
  ],
  '数学の記法': [
    {
      label: '複素数の絶対値と共役（z z̄ = |z|²）',
      flat: true,
      play: 'b',
      view: { dims: 3, half: 6, xy: [-6.5, 6.5, -5, 5] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-2.2, 2.2) },
        { latex: 'b=1', param: 'b', options: slider(-2.2, 2.2) },
        { latex: 'z=a+bi', options: { color: RED } },
        { latex: R`\bar z`, options: { color: GREEN } },
        { latex: 'z^2', options: { color: BLUE } },
        { latex: R`\left|z\right|\left(\cos t,\sin t\right)`, options: { color: GRAY, lineWidth: 2 } },
        { latex: R`\left|z\right|`, options: { color: BLACK, visible: true } },
        { latex: R`z\bar z`, options: { color: GRAY } },
      ],
    },
    {
      label: '放物線と直線が囲む面積と、三角形の垂心',
      flat: true,
      playFrames: false,
      view: { dims: 3, half: 6, xy: [-3, 9, -1.5, 6.5] },
      items: [
        { latex: 'c=2', param: 'c', options: slider(0, 3, 1) },
        { latex: R`D=\left\{\left(x,y\right)\mid x^2\le y\le x+c\right\}`, options: { color: BLUE } },
        { latex: R`S=\iint_{D}1\,dA`, options: { color: BLACK } },
        { latex: 'a=5', param: 'a', options: slider(3, 8.5) },
        { latex: 'b=4', param: 'b', options: slider(1, 6) },
        { latex: R`A=\left(4,0\right)`, options: { visible: false } },
        { latex: R`B=\left(8,0\right)`, options: { visible: false } },
        { latex: R`C=\left(a,b\right)`, options: { visible: false } },
        { latex: R`\operatorname{orthocenter}\left(A,B,C\right)`, options: { color: RED, view: { build: true } } },
        { latex: R`\left(a,b\right)`, options: { color: BLACK } },
      ],
    },
  ],
}
