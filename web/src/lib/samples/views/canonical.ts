// 固有値・最小多項式・標準形・行列の関数のサンプル（文書 37 の LN4。core/src/views/canonical.rs・matrix_functions.rs）。
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, ...(step ? { step, stepExpr: String(step) } : {}), complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: 'ゲルシュゴリンの定理（固有値を含む円板）',
      flat: true,
      view: { dims: 3, half: 7 },
      items: [
        { latex: 'c=1', param: 'c', options: slider(0, 3) },
        { latex: R`A=\begin{pmatrix}4&c&0\\-c&1&0.5\\0.5&c&-4\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{gershgorin}\left(A\right)`, options: { color: '#2d70b3', lineWidth: 3 } },
      ],
    },
    {
      label: 'ジョルダン標準形とジョルダン細胞の大きさ',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-1, 1, 0.5) },
        { latex: R`A=\begin{pmatrix}2&1&0&0\\0&2&a&0\\0&0&2&0\\0&0&0&2\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{jordanblocks}\left(A\right)`, options: { color: '#c74440', lineWidth: 3 } },
        { latex: R`\operatorname{jordan}\left(A\right)`, options: { visible: false } },
      ],
    },
    {
      label: '最小多項式とケーリー・ハミルトンの定理（重複固有値）',
      flat: true,
      view: { dims: 3, half: 6 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-1, 1, 0.5) },
        { latex: R`A=\begin{pmatrix}2&a&0\\0&2&0\\0&0&-1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{minpoly}\left(A\right)`, options: { color: '#6042a6', lineWidth: 4 } },
        { latex: R`p\left(t\right)=\left(t-2\right)\left(t+1\right)`, options: { visible: false } },
        { latex: R`p\left(A\right)=O` },
        { latex: R`\chi_A\left(A\right)=O` },
      ],
    },
    {
      label: 'スミス標準形と格子の基底（行列式が 6 の整数行列）',
      flat: true,
      view: { dims: 3, half: 8 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-3, 3, 1) },
        { latex: R`M=\begin{pmatrix}2&a\\0&3\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{smith}\left(M\right)`, options: { color: '#388c46', lineWidth: 3 } },
      ],
    },
  ],
  常微分方程式: [
    {
      label: '行列の指数関数と線形系の流れ（面積の変化）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'k=-0.2', param: 'k', options: slider(-0.5, 0.5) },
        { latex: R`A=\begin{pmatrix}k&-1.5\\1&k\end{pmatrix}`, options: { visible: false } },
        { latex: R`e^{tA}`, options: { color: '#2d70b3', lineWidth: 3 } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '行列のべき乗の過渡的増大（スペクトル半径 0.7）',
      flat: true,
      view: { dims: 3, half: 12, xy: [-2, 30, -2, 14] },
      items: [
        { latex: 'c=6', param: 'c', options: slider(0, 10) },
        { latex: R`A=\begin{pmatrix}0.7&c\\0&0.7\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{neumann}\left(A\right)`, options: { color: '#2d70b3', lineWidth: 3 } },
      ],
    },
  ],
}
