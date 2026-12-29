// 集合と関数の量（文書 36 の RG4: 像の等式・直径・有限集合の商・関数の内積・符号つき測度の全変動）のサンプル。欄の題名ごとに書くと、
// その欄の終わりに足される。題と式は自分たちのもの。どれも開いたときに ▶ を押せるスライダーが 1 つある
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const PURPLE = '#6042a6'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  集合の書き方: [
    {
      label: '共通部分の像と像の共通部分',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 2.6, xy: [-3, 3, -0.7, 3] },
      items: [
        { latex: 'b=-0.6', param: 'b', options: slider(-1.5, 0, 0.05) },
        { latex: R`f\left(x\right)=x^2`, options: { color: GRAY } },
        { latex: R`A=\left\{x\mid-1.5\le x\le0\right\}`, options: { visible: false } },
        { latex: R`B=\left\{x\mid b\le x\le1.5\right\}`, options: { visible: false } },
        { latex: R`\left\{\left(x,-0.15\right)\mid x\in A\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: R`\left\{\left(x,-0.35\right)\mid x\in B\right\}`, options: { color: GREEN, lineWidth: 5 } },
        { latex: R`\left\{\left(-2.2,y\right)\mid y\in f\left(A\cap B\right)\right\}`, options: { color: ORANGE, lineWidth: 6 } },
        { latex: R`\left\{\left(2.2,y\right)\mid y\in f\left(A\right)\cap f\left(B\right)\right\}`, options: { color: RED, lineWidth: 6 } },
        { latex: R`f\left(A\cap B\right)\subseteq f\left(A\right)\cap f\left(B\right)`, options: { color: GRAY } },
        { latex: R`f\left(A\cap B\right)=f\left(A\right)\cap f\left(B\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: 'n を法とする合同と商集合',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 6, xy: [-1, 12, -4.2, 4.2] },
      items: [
        { latex: 'n=3', param: 'n', options: slider(1, 6, 1) },
        { latex: R`A=\left\{0,1,2,3,4,5,6,7,8,9,10,11\right\}`, options: { visible: false } },
        { latex: R`x\sim y\Leftrightarrow n\mid x-y`, options: { visible: false } },
        { latex: R`A/{\sim}`, options: { color: BLUE } },
        { latex: R`\left|A/{\sim}\right|`, options: { color: GRAY, visible: false } },
      ],
    },
  ],
  凸と不等式: [
    {
      label: '集合の直径（楕円板の最も離れた 2 点）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 2.2, xy: [-3.2, 3.2, -1.9, 1.9] },
      items: [
        { latex: 'a=1.6', param: 'a', options: slider(0.3, 2.8, 0.05) },
        { latex: R`A=\left\{\left(x,y\right)\mid\frac{x^2}{a^2}+y^2\le1\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`\operatorname{diam}\left(A\right)`, options: { color: RED, lineWidth: 5 } },
      ],
    },
  ],
  '測度とルベーグ積分': [
    {
      label: '符号付き測度と全変動（ジョルダン分解）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2.6, xy: [-0.6, 3.6, -2.3, 2.7] },
      items: [
        { latex: 'c=1.2', param: 'c', options: slider(0, 3, 0.05) },
        { latex: R`d\nu=\left(x-c\right)\,dx-\frac12\delta_2,0\le x\le3`, options: { color: BLUE } },
        { latex: R`\mu=\left|\nu\right|`, options: { color: ORANGE } },
        { latex: R`\nu^+\left(\left[0,3\right]\right)+\nu^-\left(\left[0,3\right]\right)`, options: { color: GRAY } },
        { latex: R`\nu^+\left(\left[0,3\right]\right)-\nu^-\left(\left[0,3\right]\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: 'L² 内積と直交性（sin kx と sin 2x）',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 3.5, xy: [-0.4, 6.8, -1.8, 3.6] },
      items: [
        { latex: 'k=1.5', param: 'k', options: slider(0.5, 5, 0.05) },
        { latex: R`f\left(x\right)=\sin\left(kx\right)`, options: { color: BLUE, visible: false } },
        { latex: R`g\left(x\right)=\sin\left(2x\right)`, options: { color: PURPLE, visible: false } },
        { latex: R`y=f\left(x\right)g\left(x\right)`, options: { color: GRAY } },
        { latex: R`\left\{\left(x,y\right)\mid0\le x\le2\pi,\ 0\le y\le f\left(x\right)g\left(x\right)\right\}`, options: { color: BLUE, opacity: 0.3 } },
        { latex: R`\left\{\left(x,y\right)\mid0\le x\le2\pi,\ f\left(x\right)g\left(x\right)\le y\le0\right\}`, options: { color: ORANGE, opacity: 0.3 } },
        { latex: R`y=\left\langle f,g\right\rangle_{L^2\left(\left[0,2\pi\right]\right)}`, options: { color: RED, lineWidth: 5 } },
      ],
    },
  ],
}
