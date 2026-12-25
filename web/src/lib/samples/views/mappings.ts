// 写像の宣言 f: X → Y・写像の集まり Y^X・添字の付いた集合の族（文書 42 の ST3・ST2）のサンプル。
// 題と式は自分たちのもの。どれも開いたときに ▶ を押せるスライダーが 1 つある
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
  関係と写像: [
    {
      label: '行き先からはみ出したら、写像ではない — 1 から 6 を n で割った余りへ写す。n = 3 なら 3 に届かず、n = 4 でちょうど全部に届き、n = 5 では 4 が行き先の集合の外へ出る（n を ▶。点を押すと、そこへ来る元が光る）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 4.5, xy: [-5, 5, -3.6, 3.6] },
      items: [
        { latex: 'n=4', param: 'n', options: slider(2, 6, 1) },
        { latex: R`X=\left\{1,2,3,4,5,6\right\}`, options: { visible: false } },
        { latex: R`Y=\left\{0,1,2,3\right\}`, options: { visible: false } },
        { latex: R`f\left(x\right)=x\bmod n`, options: { visible: false } },
        { latex: R`f\colon X\to Y`, options: { color: BLUE } },
      ],
    },
    {
      label: '定義域を切り詰めると、1 対 1 になる — 同じ x² でも、入口を [a, 2] にすると性質が変わる。a < 0 では同じ高さに 2 回届き、a = 0 で 1 対 1 で全部に届き、a > 0 では 0 に届かなくなる（a を ▶。横の線はつかんで動かせる）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-3.5, 4.5, -1, 5] },
      items: [
        { latex: 'a=-1', param: 'a', options: slider(-2, 1, 0.5) },
        { latex: R`f\left(x\right)=x^2`, options: { visible: false } },
        { latex: R`f\colon\left[a,2\right]\to\left[0,4\right]`, options: { color: BLUE, lineWidth: 4 } },
      ],
    },
    {
      label: '続けて写すと、どこへ着くか — 1 から 4 を k だけずらしてから、偶数か奇数かで分ける。1 つずらすだけで、0 に着く元と 1 に着く元がそっくり入れ替わる（k を ▶。右の点を押すと、道をさかのぼる）',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 5, xy: [-6, 6, -3.6, 3.6] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0, 1, 1) },
        { latex: R`X=\left\{1,2,3,4\right\}`, options: { visible: false } },
        { latex: R`Y=\left\{1,2,3,4,5\right\}`, options: { visible: false } },
        { latex: R`Z=\left\{0,1\right\}`, options: { visible: false, view: { line: true } } },
        { latex: R`f\left(x\right)=x+k`, options: { visible: false } },
        { latex: R`g\left(y\right)=y\bmod2`, options: { visible: false } },
        { latex: R`f\colon X\to Y`, options: { visible: false } },
        { latex: R`g\colon Y\to Z`, options: { visible: false } },
        { latex: R`g\circ f`, options: { color: PURPLE } },
      ],
    },
    {
      label: '写像を全部並べて、数える — {1, 2, 3} から 0, …, n−1 への写像は n³ 個。そのうち行き先の全部に届くものは、n = 2 なら 6 個、n = 3 なら 6 個（n を ▶）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 8, xy: [-10, 10, -7, 7] },
      items: [
        { latex: 'n=2', param: 'n', options: slider(1, 3, 1) },
        { latex: R`X=\left\{k\in\mathbb{Z}\mid1\le k\le3\right\}`, options: { visible: false } },
        { latex: R`Y=\left\{k\in\mathbb{Z}\mid0\le k<n\right\}`, options: { visible: false } },
        { latex: R`\left\{f\mid f\colon X\to Y\right\}`, options: { color: BLUE } },
        { latex: R`\#\left\{f\mid f\colon X\to Y,\ \forall y\in Y,\ \exists x\in X,\ f\left(x\right)=y\right\}`, options: { color: RED, visible: false } },
        { latex: R`\left|Y^{X}\right|=\left|Y\right|^{\left|X\right|}`, options: { color: GRAY } },
      ],
    },
    {
      label: '行って戻ると、増えるか減るか — 区間 A = [p, 2] を x² で写して引き戻す（赤）と、もとの A（青）より広がる。p が −2 のときだけ、ちょうど戻る（p を ▶）',
      flat: true,
      openFolder: true,
      play: 'p',
      view: { dims: 3, half: 3.5, xy: [-3.5, 3.5, -1, 4.5] },
      items: [
        { latex: 'p=1', param: 'p', options: slider(-2, 1.5) },
        { latex: R`f\left(x\right)=x^2`, options: { visible: false } },
        { latex: R`A=\left\{x\mid p\le x\le2\right\}`, options: { visible: false } },
        { latex: 'y=x^2', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`\left\{\left(x,x^2\right)\mid x\in A\right\}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`f^{-1}\left(f\left(A\right)\right)`, options: { color: RED, lineWidth: 5 } },
        { latex: R`A\subseteq f^{-1}\left(f\left(A\right)\right)`, options: { color: GRAY } },
        { latex: R`f^{-1}\left(f\left(A\right)\right)=A`, options: { color: GRAY } },
      ],
    },
  ],
  集合の書き方: [
    {
      label: 'どの 2 つも重ならないか — 3 本の区間 A₁, A₂, A₃ は、左の端が 1 ずつ進む。長さ h が 1 を超えると、隣どうしが重なり始めて、「互いに素」が偽になる（h を ▶。下の行に、重なる 2 つの番号が出る）',
      flat: true,
      openFolder: true,
      play: 'h',
      view: { dims: 3, half: 3.5, xy: [-0.5, 6.5, -0.6, 4] },
      items: [
        { latex: 'h=1', param: 'h', options: slider(0.5, 2.5, 0.25) },
        { latex: R`I=\left\{1,2,3\right\}`, options: { visible: false, view: { line: true } } },
        { latex: R`A_i=\left[i,i+h\right)`, options: { visible: false } },
        { latex: R`\left\{\left(x,3\right)\mid x\in A_1\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: R`\left\{\left(x,2\right)\mid x\in A_2\right\}`, options: { color: GREEN, lineWidth: 5 } },
        { latex: R`\left\{\left(x,1\right)\mid x\in A_3\right\}`, options: { color: ORANGE, lineWidth: 5 } },
        { latex: R`\bigcup_{i\in I}A_i`, options: { color: PURPLE, lineWidth: 5 } },
        { latex: R`i\ne j\Rightarrow A_i\cap A_j=\varnothing`, options: { color: GRAY } },
        { latex: R`\left[0,5\right]\setminus\bigcup_{i\in I}A_i=\bigcap_{i\in I}\left(\left[0,5\right]\setminus A_i\right)`, options: { color: GRAY } },
      ],
    },
  ],
}
