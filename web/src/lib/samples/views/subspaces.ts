// 行列の部分空間・最小二乗・特異値のサンプル（文書 30 の DF4）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 図の見せ方は view の linalg（four・qr・fit）、並べ方は side（both・input・output）、描く広さは reach（subspacesView.ts・core/src/views/subspaces.rs）
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行列が消してしまう向き — a が 1 になった時だけ、行列は平面を 1 本の直線に潰す。左（入力側）に消える向き（核）と、それに直角な行空間、右（出力側）に届く所（像）と、それに直角な左の核。左の x の先をつかんで動かすと、核の向きに動かす間は右の Ax が動かない',
      flat: true,
      view: { dims: 3, half: 10 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0, 2) },
        { latex: R`A=\begin{pmatrix}0.5&a\\0.25&0.5\end{pmatrix}`, options: { color: '#2d70b3', lineWidth: 4, view: { linalg: 'four', reach: 4 } } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '固有値はどのくらい動きやすいか — 線は、行列 A を少しだけ（赤 0.1・橙 0.3・緑 0.6 まで）変えたときに、固有値が届く範囲の縁。c が 0 なら固有値（黒い点）のまわりの小さな円。c を大きくすると、固有値は同じ 0 と 1 のままなのに、範囲だけが大きくふくらむ',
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
  ],
  '確率・統計・情報': [
    {
      label: '直線の当てはめは、影を落とすこと — 横が 0, 1, 2 の 3 つの点（高さ 1, h, 3）に直線を当てはめる。3 つの高さを空間の 1 点 b と見ると、直線で作れる高さの組は 1 枚の平面（像）。b から平面へまっすぐ下ろした足 p が、いちばん近い直線の高さ。h が 2 なら b は平面に乗り、ずれは 0',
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
