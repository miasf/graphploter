// 文の証拠と反例のサンプル（文書 33 の TS2・文書 31 の LF5）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })
/** 文の中の「どんな ε でも」のうち、図に見せる ε を、図のスライダーで決める */
const EPS = { 'view.eveps': String.raw`\varepsilon` }

export const SAMPLES: ViewSamples = {
  '極限': [
    {
      label: 'ε–δ 論法（論理式の真偽と δ の存在）',
      flat: true,
      openFolder: true,
      play: 'varepsilon',
      view: { dims: 3, half: 4, xy: [-1, 5, -1, 8.5] },
      items: [
        { latex: String.raw`\varepsilon=1.5`, param: 'varepsilon', options: slider(0.1, 3) },
        {
          latex: String.raw`\forall\varepsilon>0,\ \exists\delta>0,\ \forall x,\ 0<\left|x-2\right|<\delta\Rightarrow\left|x^2-4\right|<\varepsilon`,
          options: { color: BLUE, view: { evon: true, eveps: 1.5 }, fieldExprs: EPS },
        },
      ],
    },
    {
      label: 'ε–δ 論法（言葉で書いた sin x/x の極限の定義）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-8, 8, -1, 2] },
      items: [
        { latex: String.raw`f\left(x\right)=\frac{\sin x}x`, options: { color: BLUE } },
        { latex: String.raw`\text{任意の }\varepsilon>0\text{ に対して、ある }\delta>0\text{ が存在して、}0<\left|x\right|<\delta\text{ ならば }\left|f\left(x\right)-1\right|<\varepsilon` },
        { latex: String.raw`\forall\varepsilon>0,\ \exists\delta>0,\ \forall x\in\mathbb R,\ 0<\left|x\right|<\delta\Rightarrow\left|f\left(x\right)-0.9\right|<\varepsilon` },
      ],
    },
    {
      label: 'ε–δ 論法（1/x の極限と選んだ δ の判定）',
      flat: true,
      openFolder: true,
      play: 'delta',
      view: { dims: 3, half: 2, xy: [-0.3, 3, -0.4, 3] },
      items: [
        { latex: String.raw`\varepsilon=0.5`, param: 'varepsilon', options: slider(0.1, 1.2) },
        { latex: String.raw`\delta=0.45`, param: 'delta', options: slider(0.02, 0.8) },
        {
          latex: String.raw`\forall x,\ 0<\left|x-1\right|<\delta\Rightarrow\left|\frac{1}{x}-1\right|<\varepsilon`,
          options: { color: PURPLE, view: { evon: true } },
        },
      ],
    },
    {
      label: '床関数の不連続点（連続の定義による判定）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-2.6, 3.6, -2.5, 4] },
      items: [
        { latex: String.raw`f\left(x\right)=\lfloor x\rfloor`, options: { visible: false } },
        {
          latex: String.raw`\operatorname{Cont}\left(f,a\right):\Leftrightarrow\forall\varepsilon>0,\ \exists\delta>0,\ \forall x,\ \left|x-a\right|<\delta\Rightarrow\left|f\left(x\right)-f\left(a\right)\right|<\varepsilon`,
          options: { visible: false },
        },
        { latex: 'a=1', param: 'a', options: slider(-1.5, 2.5, 0.25) },
        { latex: String.raw`\operatorname{Cont}\left(f,a\right)`, options: { color: RED, view: { evon: true, eveps: 0.5 } } },
      ],
    },
  ],
  '数列': [
    {
      label: 'ε–N 論法（振動しながら 4 に収束する数列）',
      flat: true,
      openFolder: true,
      play: 'varepsilon',
      view: { dims: 3, half: 6, xy: [-1, 14, -0.8, 8] },
      items: [
        { latex: String.raw`\varepsilon=0.7`, param: 'varepsilon', options: slider(0.3, 3) },
        {
          latex: String.raw`\forall\varepsilon>0,\ \exists N\in\mathbb{N},\ \forall n\ge N,\ \left|\left(4+\frac{4\left(-1\right)^n}{n}\right)-4\right|<\varepsilon`,
          options: { color: GREEN, view: { evon: true, eveps: 0.7 }, fieldExprs: EPS },
        },
      ],
    },
  ],
  '点集合位相': [
    {
      label: '開集合の判定と反例（開区間に 1 点を加える）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2, xy: [-1, 4, -1.2, 1.2] },
      items: [
        { latex: String.raw`\operatorname{Open}\left(S\right):\Leftrightarrow\forall p\in S,\ \exists r>0,\ \forall x,\ \left|x-p\right|<r\Rightarrow x\in S`, options: { visible: false } },
        { latex: 'c=3', param: 'c', options: slider(0.5, 3.5, 0.25) },
        { latex: String.raw`\operatorname{Open}\left(\left(0,2\right)\cup\left\{c\right\}\right)`, options: { color: BLUE, view: { evon: true } } },
      ],
    },
  ],
  '連立方程式・不等式': [
    {
      label: '全称命題と反例（x² + 1 ≥ kx）',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 4, xy: [-2, 5, -1.5, 9] },
      items: [
        { latex: 'k=2.5', param: 'k', options: slider(-1, 3.5, 0.1) },
        { latex: String.raw`\forall x,\ x^2+1\ge kx`, options: { color: RED, view: { evon: true } } },
      ],
    },
    {
      label: '円板と半平面の包含（全称と含意）',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 2, xy: [-2, 2.4, -1.7, 2] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0, 2, 0.1) },
        { latex: String.raw`\forall v\in\mathbb{R}^2,\ \lVert v\rVert\le1\Rightarrow v_1+v_2\le k`, options: { color: PURPLE, view: { evon: true } } },
      ],
    },
  ],
}
