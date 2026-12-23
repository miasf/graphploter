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
      label: '要素を 1 つ増やすと、部分集合は 2 倍 — 1 から n までの数の部分集合を全部並べ、含まれるものどうしを線で結ぶ。新しい要素を「入れない」と「入れる」の 2 枚の写しになる（n を ▶。上へ行くほど要素が多い）',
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
      label: '条件で選んだ部分集合 — {1, 2, 3, 4} の部分集合のうち、要素が k 個以下のものだけを残す。k = 1 では {1} から {4} が横に並び、k を増やすと上へ段が増えて、最後は全部そろう。下の行は {1, 2, 3} が残っているか（k を ▶）',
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
      label: '対称な行列を空間の点に — [[a, b], [b, d]] を点 (a, b, d) と見ると、行列式が s のもの（青）は 2 枚の皿か、つながった筒。s = 0 で、逆行列の無い行列の円錐になる。赤は対角の和が 0 のもの（s を ▶）',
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
