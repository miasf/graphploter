// テンソルを使う題材（core/src/views/tensor_uses.rs）のサンプル: 状態の分割・応力・ひずみ・注意の重み。
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: 'シュミット分解とエンタングルメントエントロピー',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(0, 1.5) },
        { latex: R`\psi=\cos\left(a\right)e_1\otimes e_1+\sin\left(a\right)e_2\otimes e_2`, options: { visible: false } },
        { latex: R`\operatorname{schmidt}\left(\psi\right)`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '3 粒子の GHZ 状態と W 状態の縮約密度行列',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: 's=1', param: 's', options: slider(0, 1) },
        { latex: R`\psi=\left(1-s\right)\left(e_{111}+e_{222}\right)+s\left(e_{112}+e_{121}+e_{211}\right)`, options: { visible: false } },
        { latex: R`\operatorname{schmidt}\left(\psi\right)`, options: { color: '#6042a6' } },
      ],
    },
  ],
  物理: [
    {
      label: 'モールの応力円（垂直応力とせん断応力）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'p=4', param: 'p', options: slider(-5, 5) },
        { latex: 'q=-1', param: 'q', options: slider(-5, 5) },
        { latex: 'b=2', param: 'b', options: slider(-3, 3) },
        { latex: 'c=0.4', param: 'c', options: slider(0, 3.14) },
        { latex: R`\sigma=\begin{pmatrix}p&b\\b&q\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{mohr}\left(\sigma,c\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '微小ひずみの限界（回転と右ストレッチテンソル）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: 'c=0.8', param: 'c', options: slider(0, 1.5) },
        { latex: R`F=\begin{pmatrix}\cos c&-\sin c\\\sin c&\cos c\end{pmatrix}`, options: { visible: false } },
        { latex: R`U=\sqrt{F^{\mathsf T}F}`, options: { color: '#388c46' } },
        { latex: R`\varepsilon=\frac{1}{2}\left(F+F^{\mathsf T}\right)-I`, options: { color: '#c74440' } },
      ],
    },
  ],
  '数値計算と信号': [
    {
      label: 'アテンションの重みとソフトマックス関数',
      flat: true,
      view: { dims: 3, half: 4.5 },
      items: [
        { latex: 'g=2', param: 'g', options: slider(0, 20) },
        { latex: R`Q=g\begin{pmatrix}1&0\\0&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`K=\begin{pmatrix}1&0\\0&1\\\frac{1}{2}&\frac{1}{2}\end{pmatrix}`, options: { visible: false } },
        { latex: R`V=\begin{pmatrix}2&0\\0&2\\1&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{attention}\left(Q,K,V\right)`, options: { color: '#fa7e19' } },
      ],
    },
  ],
}
