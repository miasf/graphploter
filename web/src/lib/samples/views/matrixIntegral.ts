// 値がベクトル・行列の積分と、積の積分のサンプル（文書 41 の CG6）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 積の積分の図（道すじと ▶）・交換するかの文は core/src/views/product_integral.rs、成分ごとの積分は core/src/expand/parts.rs
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const GRAY = '#888888'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })
const unit = { ranges: { t: ['0', '1'] as [string, string], u: ['0', '1'] as [string, string], v: ['0', '1'] as [string, string] } }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '小さな回転を何度も掛けると、球の上に道ができる — 回す軸そのものが少しずつ向きを変えるので、順に掛けた答えは 1 回の回転の式では書けない。灰色の道は、順番を忘れてまとめて回したときの行き先（T を ▶）',
      play: 'T',
      view: { dims: 3, half: 1.6 },
      items: [
        { latex: 'T=5', param: 'T', options: slider(0.1, 12) },
        { latex: 'a=2', param: 'a', options: slider(0, 5) },
        { latex: R`A\left(s\right)=\begin{pmatrix}0&0&\cos\left(as\right)\\0&0&\sin\left(as\right)\\-\cos\left(as\right)&-\sin\left(as\right)&0\end{pmatrix}`, options: { visible: false } },
        { latex: R`\prod_0^T\left(I+A\left(s\right)\,ds\right)\begin{pmatrix}0\\0\\1\end{pmatrix}`, options: { color: BLUE, lineWidth: 3 } },
        { latex: 'x^2+y^2+z^2=1', options: { color: GRAY, opacity: 0.2 } },
        { latex: R`\det\prod_0^T\left(I+A\left(s\right)\,ds\right)=1` },
      ],
    },
    {
      label: '同じ動きを逆の順にすると、違う所に着く — 青は「回してから、だんだん引き伸ばす」、赤は「引き伸ばしてから、だんだん回す」。小さな変化は同じものばかりなのに、掛ける順で行き先が変わる（回す強さ k を ▶）',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 3, xy: [-2.2, 3.4, -1.6, 2.6] },
      items: [
        { latex: 'k=2', param: 'k', options: slider(0.3, 4) },
        { latex: R`J=\begin{pmatrix}0&-1\\1&0\end{pmatrix}`, options: { visible: false } },
        { latex: R`S=\begin{pmatrix}1&0\\0&-1\end{pmatrix}`, options: { visible: false } },
        { latex: R`A\left(s\right)=k\left(1-s\right)J+2sS`, options: { visible: false } },
        { latex: R`\prod_0^1\left(I+A\left(s\right)\,ds\right)\begin{pmatrix}1\\0\end{pmatrix}`, options: { color: BLUE, lineWidth: 3 } },
        { latex: R`\prod_0^1\left(I+A\left(1-s\right)\,ds\right)\begin{pmatrix}1\\0\end{pmatrix}`, options: { color: RED, lineWidth: 3 } },
        { latex: R`\prod_0^1\left(I+A\left(s\right)\,ds\right)=e^{\int_0^1A\left(s\right)\,ds}` },
      ],
    },
    {
      label: 'ぐるっと回る矢印を平均すると、消えていく — 円の上を進む矢印を、0 から T まで足し合わせて T で割ると、緑の「平均の向き」になる。ちょうど 1 周すると、反対向きどうしが打ち消し合って 0（T を ▶）',
      flat: true,
      play: 'T',
      view: { dims: 3, half: 1.6, xy: [-1.7, 1.7, -1.25, 1.25] },
      items: [
        { latex: 'T=2', param: 'T', options: slider(0.1, 12.57) },
        { latex: 'x^2+y^2=1', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`\left(\cos\left(Tt\right),\sin\left(Tt\right)\right)`, options: { color: BLUE, lineWidth: 4, ...unit } },
        { latex: R`\vec{m}=\frac1T\int_0^T\left(\cos s,\sin s\right)\,ds`, options: { color: GREEN, lineWidth: 4 } },
        { latex: R`\int_0^{2\pi}\left(\cos s,\sin s\right)\,ds=\left(0,0\right)` },
      ],
    },
  ],
}
