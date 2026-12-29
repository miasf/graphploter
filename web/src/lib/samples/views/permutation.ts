// 置換と行列式の定義式（文書 35 の DT1）のサンプル。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import { hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行列式のライプニッツの公式（3 次の置換 6 個の和）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-1.5, 7.5, -1.5, 7.5] },
      items: [
        knob('a', 2, -5, 5, 0.5),
        { latex: R`A=\begin{pmatrix}a&0&1\\1&3&-1\\0&5&4\end{pmatrix}`, options: hidden },
        { latex: R`\sum_{\sigma\in S_3}\operatorname{sgn}\left(\sigma\right)\prod_{i=1}^{3}A_{i,\sigma\left(i\right)}`, options: { color: '#2d70b3' } },
        { latex: R`\det\left(A\right)`, options: hidden },
      ],
    },
    {
      label: 'サラスの方法（3 次の行列式と斜めの 6 本の積）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 11, -3, 9] },
      items: [
        knob('b', 3, -5, 5, 0.5),
        { latex: R`B=\begin{pmatrix}1&2&b\\4&1&2\\2&3&1\end{pmatrix}`, options: hidden },
        { latex: R`\det\left(B\right)=\sum_{\sigma\in S_3}\operatorname{sgn}\left(\sigma\right)b_{1\sigma\left(1\right)}b_{2\sigma\left(2\right)}b_{3\sigma\left(3\right)}`, options: { color: '#388c46', view: { sarrus: true } } },
      ],
    },
    {
      label: '置換の符号と交差数（5 次の置換のべき乗）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 11, -3, 9] },
      play: 'k',
      items: [
        knob('k', 1, 0, 6, 1),
        { latex: R`\sigma=\begin{pmatrix}1&2&3&4&5\\3&1&2&5&4\end{pmatrix}`, options: hidden },
        { latex: R`\sigma^{k}`, options: { color: '#6042a6' } },
      ],
    },
    {
      label: '対称群の偶置換と奇置換（置換の符号の乗法性）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 11, -1, 11] },
      items: [
        knob('n', 3, 1, 4, 1),
        { latex: R`S_n`, options: { color: '#c74440' } },
        { latex: R`\forall\sigma\in S_n,\ \forall\tau\in S_n,\ \operatorname{sgn}\left(\sigma\circ\tau\right)=\operatorname{sgn}\left(\sigma\right)\operatorname{sgn}\left(\tau\right)` },
      ],
    },
  ],
}
