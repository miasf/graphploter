// 縮約の順とテンソルネットワークの図のサンプル。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import { hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
/** 図は第 1 象限の 0〜10 に描かれる */
const view = { dims: 3, half: 6, xy: [-1, 11, -1, 11] as [number, number, number, number] } as const

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行列の積の結合法則と計算量（掛ける順序）',
      flat: true,
      view,
      items: [
        knob('m', 80, 1, 100, 1),
        { latex: R`A\in\mathbb{R}^{50\times3}`, options: hidden },
        { latex: R`B\in\mathbb{R}^{3\times m}`, options: hidden },
        { latex: R`C\in\mathbb{R}^{m\times2}`, options: hidden },
        { latex: R`\operatorname{contractionorder}\left(A,B,C\right)`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: 'トレースとテンソルネットワーク（環状の行列の積）',
      flat: true,
      view,
      items: [
        knob('a', 2, -4, 4, 0.5),
        { latex: R`A=\begin{pmatrix}1&a\\0&1\end{pmatrix}`, options: hidden },
        { latex: R`B=\begin{pmatrix}2&1\\1&1\end{pmatrix}`, options: hidden },
        { latex: R`\operatorname{network}\left(\sum_{i,j,k,l}A_{ij}B_{jk}A_{kl}B_{li}\right)`, options: { color: '#388c46' } },
        { latex: R`\operatorname{tr}\left(ABAB\right)`, options: hidden },
      ],
    },
    {
      label: 'テンソルトレイン分解（結合の次元と計算量）',
      flat: true,
      view,
      items: [
        knob('d', 3, 1, 12, 1),
        { latex: R`G\in\mathbb{R}^{2\times d},H\in\mathbb{R}^{d\times2\times d}`, options: hidden },
        { latex: R`K\in\mathbb{R}^{d\times2\times d},L\in\mathbb{R}^{d\times2}`, options: hidden },
        { latex: R`\operatorname{network}\left(\sum_{a,b,c}G_{pa}H_{aqb}K_{bsc}L_{ce}\right)`, options: { color: '#6042a6' } },
      ],
    },
  ],
}
