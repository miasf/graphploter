// リーマン和のサンプル（文書 28 の RL4。まとめて足すのは RL8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'

export const SAMPLES: ViewSamples = {
  '測度とルベーグ積分': [
    {
      label: '代表点をつまんで短冊の高さを変える — 5 つの小区間のどこで高さを測るかは自由。● を横へ引くと短冊が伸び縮みし、分割の点を動かすと幅も変わる',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.5, 5.5, -1.4, 2.6] },
      items: [
        { latex: String.raw`f\left(x\right)=1+\sin\left(x\right)-\frac{x}{4}`, options: { color: RED } },
        { latex: String.raw`\Delta=\left[0,0.8,2,3,4.2,5\right]`, options: { color: BLUE } },
        { latex: String.raw`\zeta_k\in\left[x_{k-1},x_k\right]`, options: { color: GREEN, view: { 'at.1': 0.8, 'at.2': 0.3, 'at.3': 0.5, 'at.4': 0.2, 'at.5': 0.6 } } },
        { latex: String.raw`R\left(f,\Delta,\zeta\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '上の和と下の和ではさむ — 小区間ごとの一番高い所と一番低い所で作った 2 つの和。n を増やすと、間のすき間がつぶれて面積だけが残る',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2.4, xy: [-0.4, 3.4, -0.5, 2.6] },
      items: [
        { latex: 'n=6', param: 'n', options: { slider: { min: 1, max: 40, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x\right)=\frac{x^3}{3}-\frac{3x^2}{2}+\frac{3x}{2}+1`, options: { color: RED } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,3\right],n\right)`, options: { color: BLUE } },
        { latex: String.raw`U\left(f,\Delta\right)`, options: { color: ORANGE, view: { graph: false } } },
        { latex: String.raw`L\left(f,\Delta\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: 'どんな数から選ぶかで答えが変わる — 有理数の所だけ 1 の関数。代表点を有理数から選ぶと和は 1、無理数から選ぶと 0 で、分割をいくら細かくしても近づかない',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1, xy: [-0.15, 1.15, -0.25, 1.25] },
      items: [
        { latex: 'n=12', param: 'n', options: { slider: { min: 1, max: 40, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,1\right],n\right)`, options: { color: BLUE } },
        { latex: String.raw`p_k\in\mathbb{Q}\cap\left[x_{k-1},x_k\right]`, options: { color: GREEN } },
        { latex: String.raw`q_k\in\left[x_{k-1},x_k\right]\setminus\mathbb{Q}`, options: { color: PURPLE } },
        { latex: String.raw`R\left(\mathbf{1}_{\mathbb{Q}},\Delta,p\right)`, options: { color: GREEN } },
        { latex: String.raw`R\left(\mathbf{1}_{\mathbb{Q}},\Delta,q\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: 'Σ で書いても同じ短冊 — 区間 [a, b] を n 等分した右端の和を、そのまま Σ で書いた行。式の形から短冊と、もとの積分との差が出る',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.5, 4.5, -0.6, 2.6] },
      items: [
        { latex: 'a=0.5', param: 'a', options: { slider: { min: 0, max: 2, complex: false, stack: false, step: 0.1, stepExpr: '0.1' } } },
        { latex: 'b=4', param: 'b', options: { slider: { min: 2.5, max: 4.4, complex: false, stack: false, step: 0.1, stepExpr: '0.1' } } },
        { latex: 'n=7', param: 'n', options: { slider: { min: 1, max: 60, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x\right)=\frac{4x}{1+x^2}`, options: { color: RED } },
        { latex: String.raw`\sum_{k=1}^{n}f\left(a+\frac{k\left(b-a\right)}{n}\right)\frac{b-a}{n}`, options: { color: BLUE } },
      ],
    },
    {
      label: '選び方の全部を一度に — 代表点を決めないままのリーマン和は、1 つの数でなく幅のある値になる。緑の点を動かしても、和は縦の帯の外へは出ない',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2.4, xy: [-0.4, 3.4, -0.4, 3.2] },
      items: [
        { latex: 'n=4', param: 'n', options: { slider: { min: 1, max: 40, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x\right)=\frac{e^{x-1}}{3}`, options: { color: RED } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,3\right],n\right)`, options: { color: BLUE } },
        { latex: String.raw`\zeta_k\in\left[x_{k-1},x_k\right]`, options: { color: GREEN, view: { pick: 'any' } } },
        { latex: String.raw`R\left(f,\Delta,\zeta\right)`, options: { color: ORANGE } },
      ],
    },
  ],
}
