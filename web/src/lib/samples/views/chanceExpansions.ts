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
      label: '平均も散らばりも同じなのに、片側だけへ伸びる — p を動かしても平均 0・分散 1 のまま、3 つ目の数 κ₃ だけが変わる。⚙「展開」の項の数を 2 にすると、灰色の放物線と重なる',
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
      label: '4 つの積の平均は、2 つずつ組ませる 3 通りだけで決まる — 平均 0 の正規分布の組で、X と Y の共分散 a を動かすと、a の入る組だけが変わる',
      flat: true,
      view: { dims: 3, half: 5.5 },
      items: [
        slider('a', 0.5, -1, 1, 0.1),
        { latex: R`\left(X,Y,Z,W\right)\sim N\left(\left(0,0,0,0\right),\begin{pmatrix}3&a&0&1\\a&3&1&0\\0&1&3&1\\1&0&1&3\end{pmatrix}\right)`, options: hidden },
        { latex: R`E\left[XYZW\right]`, options: { color: '#2d70b3', view: { expand: 'pairs', exn: 3 } } },
      ],
    },
    {
      label: '掛け算の中に、足し算で書ける分はどれだけある？ — a = 0 なら 1 つずつの効き目は無く、全部が 2 つの組み合わせの効き目。a を大きくして中心をずらすと、1 つずつの効き目（主効果）が現れる',
      flat: true,
      view: { dims: 3, half: 1.3 },
      items: [
        slider('a', 0.6, 0, 2, 0.1),
        { latex: R`X,Y\sim U\left(-1,1\right)`, options: hidden },
        { latex: R`\left(X+a\right)\left(Y+a\right)`, options: { color: '#388c46', view: { expand: 'effects', exn: 3 } } },
      ],
    },
    {
      label: '鐘の形にゆれる X の e 乗を、まっすぐな分・曲がる分・…に分ける — n 項までの多項式（赤）。式の下に、元のゆれの大きさの何 % まで届いたかが出る',
      flat: true,
      view: { dims: 3, half: 4, xy: [-3.2, 3.2, -1.5, 9] },
      items: [
        slider('n', 3, 1, 8, 1),
        { latex: R`X\sim N\left(0,1\right)`, options: hidden },
        { latex: R`e^X`, options: { color: '#c74440', view: { expand: 'poly', exn: 3 }, fieldExprs: { 'view.exn': 'n' } } },
      ],
    },
    {
      label: 'その時どきで一番ありそうな場所をつないでも、一番ありそうな道にはならない — 家から出ると行き先が散らばる。q（家にとどまる割合）を 0.95 まで上げると、道（線）は「ずっと家」に変わるが、点の並び「家・駅・駅」とは、やはりそろわない',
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
