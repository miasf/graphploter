// 無限の側（文書 42 の ST9）のサンプル: 段で決めた集合の所属・p 進の木・積の位相と箱の位相・順序数の並び。
// 題と式は自分たちのもの。スライダーの無いものは、絵のコマ（▶）が動く
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const PURPLE = '#6042a6'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  集合の書き方: [
    {
      label: 'カントール集合の元と測度',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 5.5, xy: [-1, 10, -6.4, 1] },
      items: [
        { latex: 'c=2.25', param: 'c', options: slider(0, 9, 0.45) },
        { latex: R`C_0=\left\{x\mid0\le x\le9\right\}`, options: { visible: false } },
        { latex: R`C_{n+1}=\frac{C_n}{3}\cup\left(6+\frac{C_n}{3}\right)`, options: { visible: false } },
        { latex: R`\operatorname{table}\left(C,6\right)`, options: { color: BLUE } },
        { latex: 'x=c', options: { color: RED, lineWidth: 2 } },
        { latex: R`K=\bigcap_{n=0}^{\infty}C_n`, options: { visible: false } },
        { latex: R`c\in K`, options: { color: GRAY } },
        { latex: R`\lambda\left(K\right)=0`, options: { color: GRAY } },
        { latex: R`K+K=\left[0,18\right]`, options: { color: GRAY, view: { line: true } } },
      ],
    },
    {
      label: '2 進距離と超距離不等式',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 5, xy: [-6.4, 5.6, -3.6, 3.4] },
      items: [
        { latex: R`d\left(x,y\right)=\left|x-y\right|_{2}`, options: { color: BLUE } },
        { latex: R`d\left(1,5\right)<d\left(1,2\right)`, options: { color: GRAY } },
        { latex: R`\forall x,y,z\in\mathbb{Q},\ d\left(x,z\right)\le\max\left(d\left(x,y\right),d\left(y,z\right)\right)`, options: { color: GRAY } },
        { latex: R`\sum_{n=0}^{\infty}2^n=-1\ \text{in}\ \mathbb{Q}_{2}`, options: { color: GRAY, visible: false } },
      ],
    },
    {
      label: '箱位相と積位相の違い（可算個の区間の直積）',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 5, xy: [-6.2, 6.2, -3.4, 3.4] },
      items: [
        { latex: R`\prod_{n=1}^{\infty}\left(-\frac{1}{n},\frac{1}{n}\right)`, options: { color: BLUE } },
        { latex: R`\prod_{n=1}^{\infty}\left(-\frac{1}{n},\frac{1}{n}\right)\in\mathcal{T}_{\mathrm{box}}`, options: { color: GRAY, visible: false } },
        { latex: R`\prod_{n=1}^{\infty}\left(-\frac{1}{n},\frac{1}{n}\right)\in\mathcal{T}_{\mathrm{prod}}`, options: { color: GRAY, visible: false } },
        { latex: R`f\left(x\right)=\left(x,x,x,\dots\right)`, options: { visible: false } },
        { latex: R`f^{-1}\left(\prod_{n=1}^{\infty}\left(-\frac{1}{n},\frac{1}{n}\right)\right)=\left\{0\right\}`, options: { color: GRAY, view: { line: true } } },
      ],
    },
    {
      label: '順序数の和 1 + ω と ω + 1',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 5, xy: [-5.4, 6.4, -2.9, 2.9] },
      items: [
        { latex: R`1+\omega\ne\omega+1`, options: { color: PURPLE } },
        { latex: R`1+\omega=\omega`, options: { color: GRAY, visible: false } },
        { latex: R`\omega+1=\left\{0,1,2,\dots,\omega\right\}`, options: { color: GRAY, visible: false, view: { line: true } } },
        { latex: R`\omega\cdot2=\omega+\omega`, options: { color: GRAY, visible: false } },
        { latex: R`2\cdot\omega=\omega`, options: { color: GRAY, visible: false } },
      ],
    },
  ],
}
