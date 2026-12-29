// 縮約の順とテンソルネットワークの図のサンプル。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import { hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
/** 図は第 1 象限の 0〜10 に描かれる */
const view = { dims: 3, half: 6, xy: [-1, 11, -1, 11] as [number, number, number, number] } as const

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '答えは同じなのに、掛け算は 25 倍 — 3 つの行列の積は、どこから掛けても同じ答え。でも (AB)C は途中で大きな行列を作り、A(BC) は小さいまま進む。▶ で 1 手ずつまとめ、行の下のボタンで順を替える。m を小さくすると、どこで差が縮まるか',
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
      label: '輪にした行列の積は、最後にトレースになる — 4 つの行列を輪につなぐと、外に出る線が 1 本も無い。▶ でまとめていくと輪が縮み、最後の 1 手で残りの番号を全部足して、数 1 つになる。下の行の tr と見比べて',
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
      label: '大きな表を、小さな部品の鎖で持つ — 番号が 4 つの表を、隣とだけ手をつなぐ 4 つの部品に分けた形。つなぎ目の太さ d を大きくすると細かい表まで書けるが、まとめる計算は重くなる（▶ の下の小さなグラフが、ここまでの掛け算）',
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
