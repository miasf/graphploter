// 行列の部分空間・最小二乗・特異値のサンプル（文書 30 の DF4）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 図の見せ方は view の linalg（four・qr・fit・norm）、並べ方は side（both・input・output・over）、描く広さは reach（subspacesView.ts・core/src/views/subspaces.rs）
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行列の 4 つの基本部分空間',
      flat: true,
      view: { dims: 3, half: 10 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0, 2) },
        { latex: R`A=\begin{pmatrix}0.5&a\\0.25&0.5\end{pmatrix}`, options: { color: '#2d70b3', lineWidth: 4, view: { linalg: 'four', reach: 4 } } },
      ],
    },
    {
      label: '作用素ノルムの定義（単位円の像の最大の長さ）',
      flat: true,
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 'a=1.5', param: 'a', options: slider(-2, 2) },
        { latex: R`A=\begin{pmatrix}1&a\\0&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\lVert A\rVert `, options: { color: '#f2b26b', lineWidth: 9, view: { linalg: 'norm', reach: 3, vector: false } } },
        { latex: R`\sup_{\lVert v\rVert =1}\lVert Av\rVert `, options: { color: '#2d70b3', lineWidth: 3, view: { linalg: 'norm', reach: 3 } } },
        { latex: R`\frac{\max_{\lVert v\rVert =1}\lVert Av\rVert }{\min_{\lVert v\rVert =1}\lVert Av\rVert }` },
        { latex: R`\operatorname{cond}\left(A\right)` },
      ],
    },
    {
      label: '特異値と条件数（単位球の像の楕円体）',
      flat: false,
      view: { dims: 3, half: 3 },
      play: 'h',
      items: [
        { latex: 'h=0.6', param: 'h', options: slider(0, 1.5) },
        { latex: R`A=\begin{pmatrix}2&0.5&0\\0&1.5&0\\0&0&h\end{pmatrix}`, options: { visible: false } },
        { latex: R`\max\left\{\lVert Av\rVert \mid\lVert v\rVert =1\right\}`, options: { color: '#2d70b3', lineWidth: 3, view: { linalg: 'norm', reach: 2.5 } } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '擬スペクトル（行列の摂動と固有値の範囲）',
      flat: true,
      view: { dims: 3, half: 2.4, xy: [-2, 3, -2, 2] },
      play: 'c',
      items: [
        { latex: 'c=3', param: 'c', options: slider(0, 6) },
        { latex: R`A=\begin{pmatrix}0&c\\0&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\sigma_{\min}\left(zI-A\right)=0.1`, options: { color: '#c74440' } },
        { latex: R`\sigma_{\min}\left(zI-A\right)=0.3`, options: { color: '#fa7e19' } },
        { latex: R`\sigma_{\min}\left(zI-A\right)=0.6`, options: { color: '#388c46' } },
        { latex: R`\left[\left(0,0\right),\left(1,0\right)\right]`, options: { color: '#000000', lineWidth: 4 } },
      ],
    },
    {
      label: '連立 1 次方程式の条件数（平行に近い 2 直線）',
      flat: true,
      view: { dims: 3, half: 2.6 },
      play: 'b',
      items: [
        { latex: 'b=0.5', param: 'b', options: slider(-1, 2) },
        { latex: R`A=\begin{pmatrix}1&1\\1&b\end{pmatrix}`, options: { visible: false } },
        { latex: R`\kappa\left(M\right)=\frac{\max_{\lVert v\rVert =1}\lVert Mv\rVert }{\min_{\lVert v\rVert =1}\lVert Mv\rVert }`, options: { visible: false } },
        { latex: R`\kappa\left(A\right)`, options: { color: '#6042a6', lineWidth: 4, view: { linalg: 'norm', reach: 2.5 } } },
        { latex: R`x+y=1`, options: { color: '#999999', lineWidth: 2 } },
        { latex: R`x+by=1`, options: { color: '#c74440', lineWidth: 2 } },
      ],
    },
  ],
  '確率・統計・情報': [
    {
      label: '最小二乗法と像への直交射影（3 点への直線の当てはめ）',
      flat: false,
      view: { dims: 3, half: 4 },
      play: 'h',
      items: [
        { latex: 'h=0.5', param: 'h', options: slider(-1, 4) },
        { latex: R`A=\begin{pmatrix}1&0\\1&1\\1&2\end{pmatrix}`, options: { visible: false } },
        { latex: R`b=\left(1,h,3\right)`, options: { visible: false } },
        { latex: R`Ax=b`, options: { color: '#2d70b3', lineWidth: 4, view: { side: 'output', reach: 3 } } },
      ],
    },
  ],
}
