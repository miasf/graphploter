// 行列の式のサンプル（文書 37 の LN1）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 図は点・線分・列ベクトルの矢印だけ。式の後ろの添字・交換子・1 のベクトル・行列単位・行列の数列の答えは、core/src/views/matrix_language.rs と core/src/expand/units.rs
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const GRAY = '#888888'
const BLACK = '#000000'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })
const unit = { ranges: { t: ['0', '1'] as [string, string], u: ['0', '1'] as [string, string], v: ['0', '1'] as [string, string] } }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '交換子 [A, B] と 2 つのせん断の順序',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 5, xy: [-2, 8, -2, 6] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0, 1.4) },
        { latex: 'a=1.5', param: 'a', options: slider(-1, 2) },
        { latex: 'b=1', param: 'b', options: slider(-1, 2) },
        { latex: R`A=I_2+kE_{12}`, options: { visible: false } },
        { latex: R`B=I_2+kE_{21}`, options: { visible: false } },
        { latex: R`p=\left(a,b\right)`, options: { color: BLACK } },
        { latex: R`\left[p+t\left(Bp-p\right),Bp+t\left(ABp-Bp\right)\right]`, options: { color: BLUE, lineWidth: 1.5, ...unit } },
        { latex: R`\left[p+t\left(Ap-p\right),Ap+t\left(BAp-Ap\right)\right]`, options: { color: RED, lineWidth: 1.5, ...unit } },
        { latex: R`ABp`, options: { color: BLUE } },
        { latex: R`BAp`, options: { color: RED } },
        { latex: R`BAp+t\left[A,B\right]p`, options: { color: GREEN, lineWidth: 3, ...unit } },
        { latex: R`\left[A,B\right]=k^2\left(E_{11}-E_{22}\right)` },
        { latex: R`\operatorname{tr}\left(\left[A,B\right]\right)=0` },
      ],
    },
    {
      label: 'フィボナッチ数列の行列表示と黄金比',
      flat: true,
      view: { dims: 3, half: 7, xy: [-1.5, 10.5, -1, 9] },
      play: 'a',
      items: [
        { latex: 'a=1', param: 'a', options: slider(-1, 1.5) },
        { latex: R`F=\begin{pmatrix}0&1\\1&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`p=\left(a,1-a\right)`, options: { color: BLACK } },
        { latex: R`y=\frac{1+\sqrt5}{2}x`, options: { color: RED, lineWidth: 1.5 } },
        { latex: R`\left[Fp,F^2p,F^3p,F^4p,F^5p\right]`, options: { color: BLUE } },
        { latex: R`\left(F^{10}\right)_{12}` },
        { latex: R`\left(F^{100}\right)_{12}=354224848179261915075` },
      ],
    },
    {
      label: '中心化行列と直交射影（平均を引く操作 P² = P）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 5, xy: [-5.5, 6.5, -4.5, 4.5] },
      items: [
        { latex: 'a=4', param: 'a', options: slider(-4, 5) },
        { latex: 'b=2', param: 'b', options: slider(-4, 4) },
        { latex: R`P=I_2-\frac{\mathbf{1}\mathbf{1}^{\mathsf T}}{2}`, options: { visible: false } },
        { latex: R`p=\left(a,b\right)`, options: { color: BLACK } },
        { latex: 'y=-x', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`p+t\left(Pp-p\right)`, options: { color: RED, lineWidth: 2, ...unit } },
        { latex: 'Pp', options: { color: BLUE } },
        { latex: 'P^2=P' },
        { latex: R`P\mathbf{1}=0` },
      ],
    },
    {
      label: '行列の指数関数と回転行列（e^(sJ)）',
      flat: true,
      play: 's',
      view: { dims: 3, half: 2.6, xy: [-2.4, 2.4, -1.8, 1.8] },
      items: [
        { latex: 's=0.7', param: 's', options: slider(0, 6.28) },
        { latex: R`J=E_{21}-E_{12}`, options: { visible: false } },
        { latex: R`Q\left(a\right)=e^{aJ}`, options: { visible: false } },
        { latex: 'x^2+y^2=1', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`Q\left(s\right)`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`Q\left(1\right)Q\left(2\right)=Q\left(3\right)` },
        { latex: R`Q\left(1\right)Q\left(2\right)=Q\left(2\right)` },
      ],
    },
    {
      label: '隣接行列のべき乗と歩道の数',
      flat: true,
      view: { dims: 3, half: 3, xy: [-3.4, 3.4, -2.4, 2.4] },
      items: [
        { latex: 'n=2', param: 'n', options: slider(1, 8, 1) },
        { latex: R`G=\begin{pmatrix}0&1&1&0\\1&0&1&1\\1&1&0&1\\0&1&1&0\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left(G^{n}\right)_{1,4}` },
        { latex: R`\left(G^{2}\right)_{1,4}=2` },
        {
          latex: R`\left[\left(-2+2t,1.5t\right),\left(-2+2t,-1.5t\right),\left(0,-1.5+3t\right),\left(2-2t,1.5t\right),\left(2-2t,-1.5t\right)\right]`,
          options: { color: GRAY, lineWidth: 2, ...unit },
        },
        { latex: R`\left[\left(0,1.5\right),\left(0,-1.5\right)\right]`, options: { color: BLUE } },
        { latex: R`\left[\left(-2,0\right),\left(2,0\right)\right]`, options: { color: RED } },
        { latex: R`\mathbf{1}^{\mathsf T}G\mathbf{1}=10` },
      ],
    },
  ],
}
