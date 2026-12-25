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
      label: '最後まで抜かれずに残る数はどれか — 長さ 9 の棒の真ん中 1/3 を抜くことを、終わりなくくり返す（青。上から 1 段ずつ）。赤い線の a は、4.5 ならすぐ抜かれるのに、2.25・2.7・6.3・6.75 はどの段でも残る。残ったもの K の長さは 0、それでも K の数を 2 つ足すと [0, 18] が全部できる（a を ▶）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 5.5, xy: [-1, 10, -6.4, 1] },
      items: [
        { latex: 'a=2.25', param: 'a', options: slider(0, 9, 0.45) },
        { latex: R`C_0=\left[0,9\right]`, options: { visible: false, view: { line: true } } },
        { latex: R`C_{n+1}=\frac{C_n}{3}\cup\left(6+\frac{C_n}{3}\right)`, options: { visible: false } },
        { latex: R`\operatorname{table}\left(C,6\right)`, options: { color: BLUE } },
        { latex: 'x=a', options: { color: RED, lineWidth: 2 } },
        { latex: R`K=\bigcap_{n=0}^{\infty}C_n`, options: { visible: false } },
        { latex: R`a\in K`, options: { color: GRAY } },
        { latex: R`\lambda\left(K\right)=0`, options: { color: GRAY } },
        { latex: R`K+K=\left[0,18\right]`, options: { color: GRAY, view: { line: true } } },
      ],
    },
    {
      label: '近いとは、長く同じ枝を通ること — 整数を 2 で割った余り、4 で割った余り、…で枝分かれさせた木。1 と 5 は途中まで同じ枝なので近く、1 と 2 はすぐ分かれるので遠い（▶ で上から順にたどる。葉の 2 つの点はつかんで動かせる）',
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
      label: 'どの座標も少しずつ狭める — 左は 1 つ目と k 番目の座標の影、右は座標ごとの幅の棒。どの棒も開いた区間なので「箱の位相」では開いた集合、でも狭めた棒が限りなくあるので「積の位相」では開いていない。x ↦ (x, x, x, …) で引き戻すと、残るのは 0 だけ（▶ で k を進める）',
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
      label: '限りない列の、前に 1 つ足すか、後ろに 1 つ足すか — 前に足した 1 + ω（上）は、番号を付け直せば元の列と同じ。後ろに足した ω + 1（下）には、手前が限りなくある「最後の 1 本」ができるので、別の並びになる（▶ で 1 本ずつ）',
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
