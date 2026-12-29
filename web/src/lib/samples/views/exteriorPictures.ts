// 外積の図のサンプル（文書 40 の EA5。計算エンジンの core/src/views/exterior.rs）: つまんで裏返す平行四辺形・壁に落ちる 3 つの影・4 つの升・間隔で割る差。
// どれも外積の行そのものの図（⚙「見せ方」）で、絵のために書いた式の行は無い。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: 'ベクトルの外積 u ∧ v と符号付き面積（反対称性）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-2.5, 6, -2.4, 4.4] },
      items: [
        { latex: R`u=\left(3,1\right)`, options: hidden },
        { latex: R`v=\left(1,2\right)`, options: hidden },
        { latex: R`W=u\wedge v`, options: { color: BLUE } },
        { latex: R`v\wedge u`, options: { color: PURPLE, visible: false } },
      ],
    },
    {
      label: '3次元のベクトルの外積と座標平面への射影',
      openFolder: true,
      view: { dims: 3, half: 4.5 },
      items: [
        { latex: R`u=\left(2,0.5,1\right)`, options: hidden },
        { latex: R`v=\left(-0.5,2,1.5\right)`, options: hidden },
        { latex: R`W=u\wedge v`, options: { color: BLUE } },
      ],
    },
    {
      label: '外積の展開と 2 次の行列式（ad − bc）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [0.4, 10.4, 0.3, 8.3] },
      items: [
        { latex: 'a=3', param: 'a', options: slider(-4, 4, 0.5) },
        { latex: 'b=1', param: 'b', options: slider(-4, 4, 0.5) },
        { latex: 'c=1', param: 'c', options: slider(-4, 4, 0.5) },
        { latex: 'd=2', param: 'd', options: slider(-4, 4, 0.5) },
        { latex: R`\left(ae_1+be_2\right)\wedge\left(ce_1+de_2\right)`, options: { color: BLUE, view: { extpic: 'table' } } },
      ],
    },
    {
      label: '差分商の外積の極限（放物線の接ベクトル）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-2.2, 3.8, -1.4, 3.4] },
      items: [
        { latex: 'h=0.5', param: 'h', options: slider(-1, 1, 0.05) },
        { latex: 'c=0.5', param: 'c', options: slider(-1, 1.5, 0.1) },
        { latex: R`g\left(s\right)=\left(s,s^2\right)`, options: hidden },
        { latex: R`\left(s,s^2\right)\left\{-2\le s\le2\right\}`, options: { color: BLUE } },
        { latex: R`v=\left(-1.5,0\right)`, options: hidden },
        { latex: R`\left(g\left(c+h\right)-g\left(c\right)\right)\wedge v`, options: { color: RED } },
        { latex: R`g\left(c\right)`, options: { color: GREEN } },
        { latex: R`g\left(c+h\right)`, options: { color: GREEN } },
      ],
    },
    // 断っていた所（文書 40 の EX7）: 条件つきの ∃・いくつかの外積の和・4 次元の 3 次の元・組を動かす和・文字の大きさ
    {
      label: '2 次の外積の元の分解（3次元と4次元の違い）',
      openFolder: true,
      view: { dims: 3, half: 4.5 },
      items: [
        { latex: 's=1', param: 's', options: slider(-3, 3, 0.5) },
        { latex: R`\xi=2e_1\wedge e_2+s\,e_1\wedge e_3+e_2\wedge e_3`, options: { color: BLUE } },
        { latex: R`\exists u,v\in\mathbb{R}^3,\ \xi=u\wedge v\land u\cdot v=0`, options: { color: GREEN } },
        { latex: R`\eta=e_1\wedge e_2+e_3\wedge e_4`, options: { visible: false, view: { extpic: 'none' } } },
        { latex: R`\exists u,v\in\mathbb{R}^4,\ \eta=u\wedge v`, options: { color: RED } },
        { latex: R`\exists a,b,c,d\in\mathbb{R}^4,\ \eta=a\wedge b+c\wedge d`, options: { color: PURPLE } },
      ],
    },
    {
      label: '4次元の 3 本のベクトルの外積（座標空間への射影）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -4, 4] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-3, 3, 0.5) },
        { latex: 'b=2', param: 'b', options: slider(-3, 3, 0.5) },
        { latex: R`p=\left(1,0,0,a\right)`, options: hidden },
        { latex: R`q=\left(0,1,b,0\right)`, options: hidden },
        { latex: R`c=\left(0,0,1,1\right)`, options: hidden },
        { latex: R`p\wedge q\wedge c`, options: { color: BLUE } },
      ],
    },
    {
      label: 'コーシー–ビネの公式（2 × 3 行列と 3 × 2 行列の積）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-1, 9, -0.6, 6.4] },
      items: [
        { latex: 's=1', param: 's', options: slider(0, 4, 0.5) },
        { latex: R`A=\begin{pmatrix}1 & 2 & 3\\ s & 1 & 2\end{pmatrix}`, options: hidden },
        { latex: R`B=\begin{pmatrix}1 & 0\\ 2 & 1\\ 0 & 3\end{pmatrix}`, options: hidden },
        { latex: R`\Lambda^2A`, options: { color: BLUE } },
        { latex: R`\det\left(AB\right)=\sum_{1\le i<j\le3}\det A_{ij}\det B_{ij}`, options: { color: GREEN } },
        { latex: R`\det\left(AB\right)=\sum_{1\le i<j\le3}\det A_{ij}`, options: { color: RED } },
      ],
    },
    {
      label: '複合行列のトレース（k 次の主小行列式の和）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 6, xy: [-1.5, 12, -1, 11] },
      items: [
        { latex: R`K_n=\left(\begin{cases}2 & i=j\\ 1 & i\ne j\end{cases}\right)_{i,j=1}^{n}`, options: { color: BLUE } },
        { latex: R`\operatorname{tr}\Lambda^kK_n` },
        { latex: R`\operatorname{tr}\Lambda^kK_n=\left(k+1\right)\binom nk`, options: { color: GREEN } },
        { latex: R`\operatorname{tr}\Lambda^kK_n=\left(k+2\right)\binom nk`, options: { color: RED } },
      ],
    },
  ],
}
