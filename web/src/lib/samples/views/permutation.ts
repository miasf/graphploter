// 置換と行列式の定義式（文書 35 の DT1）のサンプル。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import { hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行列式は、駒の置き方を全部ためした答え — どの行にも列にも 1 つずつ駒を置く方法は 6 通り。▶ で 1 つずつ置いて、駒の下の数を掛け、符号が + なら足し、− なら引く（駒の色が変わる）。式の下の小さなグラフが、行列式にたどり着くまで。a を動かすと、a に駒が載る 2 通りの分だけ答えが変わる',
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
      label: '斜めに掛けるあの覚え方が、3 次で終わる理由 — 右に 2 列を書き足すと、6 通りの駒がちょうど斜めの 3 本と 3 本に並ぶ（▶）。4 次になると置き方は 24 通りで、斜めの線は 8 本しかない。⚙ で線を消すと、ふつうの駒の図に戻る',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 11, -3, 9] },
      items: [
        knob('b', 3, -5, 5, 0.5),
        { latex: R`B=\begin{pmatrix}1&2&b\\4&1&2\\2&3&1\end{pmatrix}`, options: hidden },
        { latex: R`\det\left(B\right)=\sum_{\sigma\in S_3}\operatorname{sgn}\left(\sigma\right)b_{1\sigma\left(1\right)}b_{2\sigma\left(2\right)}b_{3\sigma\left(3\right)}`, options: { color: '#388c46', view: { sarrus: true } } },
      ],
    },
    {
      label: 'ひもの交わりを数えると、並べ替えの符号が出る — 上の k から下の行き先へひもを引く。交わりが偶数個なら符号は 1、奇数個なら −1。k を進めると同じ並べ替えをくり返し、何回目かで全部のひもがまっすぐに戻る',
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
      label: '並べ替えの全部を、偶数と奇数の 2 組に — n 個の番号の並べ替えを、小さなひもの図で全部並べた。色は交わりの数の偶奇で、2 組はいつも同じ数ずつ（n = 1 だけは別）。n を 4 にすると 24 通り。次の行は、符号が掛け算と相性がよいことを、全部の組で確かめる',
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
