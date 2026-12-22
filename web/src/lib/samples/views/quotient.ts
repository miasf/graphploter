// 群で割った商のサンプル（文書 27 の NQ2）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

export const SAMPLES: ViewSamples = {
  '位相幾何': [
    {
      label: '数直線を長さ L で割ると円 — 区間 [0, L) が丸まって、両端が 1 点になる（▶。L で周の長さが変わる。赤は a と a + L の類）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-1.4, 5.4, -2.2, 2.2] },
      items: [
        { latex: 'L=5', param: 'L', options: slider(1, 10, 0.1) },
        { latex: 'a=1', param: 'a', options: slider(-10, 10, 0.1) },
        { latex: String.raw`\mathbb{R}/L\mathbb{Z}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: String.raw`\left[a\right]_{\mathbb{R}/L\mathbb{Z}}`, options: { color: RED } },
      ],
    },
    {
      label: '平面を格子で割るとトーラス — 正方形の同じ色の辺が貼り合わさる（▶。辺の上の点は、貼る前は 2 か所に見える）',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 'b=0.3', param: 'b', options: slider(0, 1) },
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: PURPLE } },
        { latex: String.raw`\left[\left(0,b\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: RED } },
      ],
    },
    {
      label: '割る前の平面で類を見る — 斜めの格子で移り合う点が全部 1 つの類（a を ▶。どの平行四辺形にも 1 つずつ入る）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 'a=0.2', param: 'a', options: slider(-2, 2) },
        { latex: String.raw`\mathbb{R}^2/\left\langle\left(2,0\right),\left(\frac12,\frac32\right)\right\rangle`, options: { color: BLUE, view: { view: 'cover' } } },
        { latex: String.raw`\left[\left(a,\frac{a}{2}\right)\right]_{\mathbb{R}^2/\left\langle\left(2,0\right),\left(\frac12,\frac32\right)\right\rangle}`, options: { color: RED } },
      ],
    },
    {
      label: '1 方向だけで割ると円柱 — 帯の左右の辺だけが貼り合わさる（▶。上と下は、表示範囲で切れているだけ）',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'c=1', param: 'c', options: slider(-3, 3, 0.1) },
        { latex: String.raw`\mathbb{R}^2/\left(6\mathbb{Z}\times\left\{0\right\}\right)`, options: { color: GREEN } },
        { latex: String.raw`\left[\left(0,c\right)\right]_{\mathbb{R}^2/\left(6\mathbb{Z}\times\left\{0\right\}\right)}`, options: { color: RED } },
      ],
    },
  ],
  '数論と保型形式': [
    {
      label: '時計の上の足し算 — n で割った余りの円に +4 の矢印。輪の数は n と 4 の最大公約数（n を ▶）',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 3, xy: [-3.4, 3.4, -3, 3] },
      items: [
        { latex: 'n=12', param: 'n', options: slider(3, 16, 1) },
        { latex: String.raw`\mathbb{Z}/n\mathbb{Z}`, options: { color: BLUE, view: { step: '4' } } },
      ],
    },
    {
      label: '見た目が同じでも違う類 — 0 と 10⁻²⁰ は画面では重なるが、差が整数でないので別の類。0.1 + 0.2 と 1.3 は同じ類',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.3, 0.3, -0.24, 0.24] },
      items: [
        { latex: String.raw`\mathbb{R}/\mathbb{Z}`, options: { color: BLUE } },
        { latex: String.raw`\left[0\right]_{\mathbb{R}/\mathbb{Z}}=\left[10^{-20}\right]_{\mathbb{R}/\mathbb{Z}}`, options: { color: RED } },
        { latex: String.raw`\left[0.1+0.2\right]_{\mathbb{R}/\mathbb{Z}}=\left[1.3\right]_{\mathbb{R}/\mathbb{Z}}`, options: { color: GREEN } },
      ],
    },
    {
      label: '格子の点を格子で割った有限の群 — ℤ/4ℤ × ℤ/5ℤ はトーラスの上の 20 点。どの点も隣は 4 つ（▶ で長方形から貼る）',
      view: { dims: 3, half: 3.2 },
      items: [{ latex: String.raw`\mathbb{Z}/4\mathbb{Z}\times\mathbb{Z}/5\mathbb{Z}`, options: { color: PURPLE } }],
    },
  ],
}
