// 確率の展開のサンプル: キュムラント・組み分け・主効果と交互作用・直交多項式・見えない状態の列（1 題に 1 個）。
// ⚙ の鍵 expand・exstage・exn は core/src/views/random/expansion.rs、mcnames は core/src/views/chain.rs の表。書き方の決まりは random.ts の頭と同じ
import type { SampleItem } from '../../samples.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
const hidden = { visible: false }
const slider = (name: string, value: number, min: number, max: number, step: number): SampleItem => ({
  latex: `${name}=${value}`,
  param: name,
  options: { slider: { min, max, step, complex: false, stack: false } },
})

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: 'ベルヌーイ分布のキュムラント母関数（標準化と κ₃）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-3, 3, -1, 4] },
      items: [
        slider('p', 0.2, 0.05, 0.95, 0.05),
        { latex: R`Y\sim\operatorname{Ber}\left(p\right)`, options: hidden },
        { latex: R`B=\frac{Y-p}{\sqrt{p\left(1-p\right)}}`, options: { color: '#c74440', view: { expand: 'kappa', exn: 3 } } },
        { latex: R`y=\frac{x^2}{2}`, options: { color: '#888888' } },
        { latex: R`\kappa_3\left(B\right)`, options: { color: '#6042a6' } },
      ],
    },
    {
      label: 'イッセルリスの定理（4 変量正規分布の積の期待値）',
      flat: true,
      view: { dims: 3, half: 5.5 },
      items: [
        slider('a', 0.5, -1, 1, 0.1),
        { latex: R`\left(X,Y,Z,W\right)\sim N\left(\left(0,0,0,0\right),\begin{pmatrix}3&a&0&1\\a&3&1&0\\0&1&3&1\\1&0&1&3\end{pmatrix}\right)`, options: hidden },
        { latex: R`E\left[XYZW\right]`, options: { color: '#2d70b3', view: { expand: 'pairs', exn: 3 } } },
      ],
    },
    {
      label: '分散分析分解（積の主効果と交互作用）',
      flat: true,
      view: { dims: 3, half: 1.3 },
      items: [
        slider('a', 0.6, 0, 2, 0.1),
        { latex: R`X,Y\sim U\left(-1,1\right)`, options: hidden },
        { latex: R`\left(X+a\right)\left(Y+a\right)`, options: { color: '#388c46', view: { expand: 'effects', exn: 3 } } },
      ],
    },
    {
      label: 'エルミート多項式による展開（eˣ と正規分布）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-3.2, 3.2, -1.5, 9] },
      items: [
        slider('n', 3, 1, 8, 1),
        { latex: R`X\sim N\left(0,1\right)`, options: hidden },
        { latex: R`e^X`, options: { color: '#c74440', view: { expand: 'poly', exn: 3 }, fieldExprs: { 'view.exn': 'n' } } },
      ],
    },
    {
      label: '隠れマルコフモデル（ビタビ経路と時刻ごとの確率）',
      flat: true,
      view: { dims: 3, half: 4.6 },
      items: [
        slider('q', 0.3, 0, 1, 0.05),
        { latex: R`A=\begin{pmatrix}q&\frac{1-q}{2}&\frac{1-q}{2}\\0&1&0\\0&1&0\end{pmatrix}`, options: hidden },
        { latex: R`B=\begin{pmatrix}\frac12&\frac12\\\frac12&\frac12\\\frac12&\frac12\end{pmatrix}`, options: hidden },
        { latex: R`\operatorname{viterbi}\left(\left(0.4,0.35,0.25\right),A,B,\left(1,2,1\right)\right)`, options: { color: '#2d70b3', view: { mcnames: '家, 駅, 店' } } },
      ],
    },
  ],
}
