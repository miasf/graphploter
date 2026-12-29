// 掃き出し・基本行列・連立方程式・LU のサンプル（文書 37 の LN3）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// ⚙ の見せ方は view の linalg: 'elim'（右に単位行列を並べるのは elimbeside: 'I'）。[A∣b]・PA=LU の行は、⚙ なしで掃き出しの図になる。計算は core/src/views/elimination.rs
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行基本変形と連立 1 次方程式（2 直線の交点の不変）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'c=5', param: 'c', options: slider(-4, 9, 0.5) },
        { latex: R`A=\begin{pmatrix}1&2\\3&-1\end{pmatrix}`, options: { visible: false } },
        { latex: R`b=\begin{pmatrix}4\\c\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left[A\mid b\right]`, options: { color: '#2d70b3', lineWidth: 3 } },
      ],
    },
    {
      label: '連立 1 次方程式の解の分類（係数行列の階数）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(-2, 2, 0.25) },
        { latex: R`A=\begin{pmatrix}1&a\\a&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`b=\begin{pmatrix}1\\1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left[A\mid b\right]`, options: { color: '#c74440', lineWidth: 3 } },
        { latex: R`\operatorname{rank}\left[A\mid b\right]` },
      ],
    },
    {
      label: '3 元連立 1 次方程式の掃き出し法（3 平面の交点）',
      flat: false,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'd=2', param: 'd', options: slider(-3, 6, 0.5) },
        { latex: R`A=\begin{pmatrix}1&1&1\\1&-1&2\\2&1&-1\end{pmatrix}`, options: { visible: false } },
        { latex: R`b=\begin{pmatrix}3\\d\\2\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left[A\mid b\right]`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '行基本変形と行列式（平行四辺形の面積）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3, 4, 0.5) },
        { latex: R`A=\begin{pmatrix}3&1\\1&a\end{pmatrix}`, options: { color: '#6042a6', lineWidth: 3, view: { linalg: 'elim' } } },
      ],
    },
    {
      label: '掃き出し法による逆行列（[A | I] の行基本変形）',
      flat: true,
      view: { dims: 3, half: 6 },
      items: [
        { latex: 'a=5', param: 'a', options: slider(2, 6, 0.5) },
        { latex: R`A=\begin{pmatrix}1&2\\2&a\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left[A\mid I\right]`, options: { color: '#fa7e19', lineWidth: 3 } },
        { latex: R`\operatorname{rank}A` },
      ],
    },
    {
      label: 'LU 分解（行の入れ替えを含む PA = LU）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'a=4', param: 'a', options: slider(-2, 6, 0.5) },
        { latex: R`A=\begin{pmatrix}2&1\\a&3\end{pmatrix}`, options: { visible: false } },
        { latex: 'PA=LU', options: { color: '#2d70b3', lineWidth: 3 } },
        { latex: 'PA-LU=0' },
      ],
    },
  ],
}
