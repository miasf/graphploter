// 集合の集合・行列の集合（文書 26 の SN21）のサンプル。欄の題名ごとに書くと、その欄の終わりに足される。
// 題と式は自分たちのもの。どれも開いたときに ▶ を押せるスライダーが 1 つある
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  離散数学: [
    {
      label: 'べき集合の元の個数（2ⁿ 個）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 5, xy: [-7, 7, -4.6, 4.6] },
      items: [
        { latex: 'n=3', param: 'n', options: slider(1, 5, 1) },
        { latex: R`A=\left\{k\in\mathbb{Z}\mid1\le k\le n\right\}`, options: { visible: false } },
        { latex: R`\mathcal{P}\left(A\right)`, options: { color: BLUE, lineWidth: 5 } },
        { latex: R`\left|\mathcal{P}\left(A\right)\right|=2^n`, options: { color: GRAY } },
      ],
    },
  ],
  集合の書き方: [
    {
      label: '元の個数で選ぶ部分集合の族',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 5, xy: [-7, 7, -4.6, 4.6] },
      items: [
        { latex: 'k=2', param: 'k', options: slider(0, 4, 1) },
        { latex: R`E=\left\{x\mid x\in\left\{1,2,3,4\right\}\right\}`, options: { visible: false } },
        { latex: R`F=\left\{X\subseteq E\mid\left|X\right|\le k\right\}`, options: { color: ORANGE, lineWidth: 5 } },
        { latex: R`\left|F\right|`, options: { color: GRAY } },
        { latex: R`\left\{1,2,3\right\}\in F`, options: { color: GRAY } },
      ],
    },
  ],
  'ベクトル・行列': [
    {
      label: '2 次の対称行列の行列式と 2 次曲面（ad − b² = s）',
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: 's=0.5', param: 's', options: slider(-1, 1, 0.05) },
        { latex: R`\left\{\begin{pmatrix}a&b\\b&d\end{pmatrix}\mid ad-b^2=s\right\}`, options: { color: BLUE, opacity: 0.75 } },
        { latex: R`\left\{\begin{pmatrix}a&b\\b&d\end{pmatrix}\mid a+d=0\right\}`, options: { color: RED, opacity: 0.35 } },
      ],
    },
  ],
}
