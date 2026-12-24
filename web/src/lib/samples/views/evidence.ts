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
      label: '定義の文を、そのまま図に — 「どんな ε にも δ がある」の ε を動かすと、使える最大の δ が付いてくる。文の答え（真）は、ε を動かしても変わらない',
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
      label: 'δ を当てる遊び — 相手が ε を出し、自分が δ を答える。外れると、帯からはみ出す x が 1 つ赤く出る（1/x では、ε = 0.5 に効く δ は 1/3 まで）',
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
      label: '自分で名付けた「連続」— Cont(f, a) を定義の文で書き、段のある関数の a を動かす。段の上でだけ「成り立たない」に変わり、どんな δ でも残る点が出る',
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
      label: 'いつから先は帯の中か — 行ったり来たりしながら 4 へ寄る列。ε を狭めるほど、答えの N は右へ逃げる',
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
      label: '1 点足すと、開集合でなくなる — 区間 (0, 2) に点 c を足す。c が中にあれば何も変わらず、外に出た瞬間に「まわりが入らない点」c が反例になる',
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
      label: '直線がいつ放物線を追い越すか — x² + 1 ≥ kx が全部の x で成り立つのは k が 2 まで。超えると、反例の x が 2 つの曲線の間に出る',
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
      label: '円板は、どの半平面に入るか — 「円の中なら x + y ≤ k」が真になるのは k が √2 を超えてから。それまでは、円の中に反例の点が残る',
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
