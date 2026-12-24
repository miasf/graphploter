// 外積代数のサンプル（文書 40 の EA1・EA2。計算エンジンの core/src/exterior.rs）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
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
      label: '行列式は、外積 1 行で書ける — 2 本の矢印が囲む形は、灰色の正方形の何枚分か。▶ で 4 枚に分けると、2 枚がつぶれ、1 枚が裏返り、残りが 1 枚にまとまる。矢印の先はつかんで動かせる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-2, 6.5, -2.2, 4.6] },
      items: [
        { latex: 'a=3', param: 'a', options: slider(-4, 4, 0.1) },
        { latex: 'b=1', param: 'b', options: slider(-4, 4, 0.1) },
        { latex: 'c=1', param: 'c', options: slider(-4, 4, 0.1) },
        { latex: 'd=2', param: 'd', options: slider(-4, 4, 0.1) },
        { latex: R`A=\begin{pmatrix}a & b\\ c & d\end{pmatrix}`, options: hidden },
        { latex: R`T\left(x\right)=Ax`, options: hidden },
        { latex: R`T\left(e_1\right)\wedge T\left(e_2\right)=D\left(T\right)\,e_1\wedge e_2`, options: { color: BLUE } },
        { latex: R`D\left(T\right)=ad-bc`, options: { color: GREEN } },
        { latex: R`\sum_{\sigma\in S_2}\operatorname{sgn}\left(\sigma\right)\prod_{i=1}^{2}A_{i,\sigma\left(i\right)}=D\left(T\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: '3 本の外積から、3 次の行列式の 6 つの項が出る — 27 個に分けたうち 21 個はつぶれて 0。▶ で、残る 6 つの箱を 1 つずつ足し引きする。s を −4 にすると、斜めの箱がぺしゃんこになって 0',
      openFolder: true,
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 's=2', param: 's', options: slider(-6, 3, 0.5) },
        { latex: R`A=\begin{pmatrix}2 & 1 & 0\\ 0 & 1 & s\\ 1 & 0 & 2\end{pmatrix}`, options: hidden },
        { latex: R`Ae_1\wedge Ae_2\wedge Ae_3=D\left(A\right)\,e_1\wedge e_2\wedge e_3`, options: { color: BLUE } },
        { latex: R`D\left(A\right)=\det\left(A\right)`, options: { color: GREEN } },
        { latex: R`Ae_2\wedge Ae_1\wedge Ae_3=-D\left(A\right)\,e_1\wedge e_2\wedge e_3`, options: { color: RED, visible: false } },
      ],
    },
  ],
}
