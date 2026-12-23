// 複素数の集合（文書 26 の SN19）のサンプル。欄「等角写像」の終わりに足される。題と式は自分たちのもの。
// スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const SAMPLES: ViewSamples = {
  '等角写像': [
    {
      label: '1 の n 乗根は、正 n 角形の頂点 — z^n = 1 の解（赤）はいつも単位円の上に並び、青い円板の中には 1 つも来ない。−1 が解に入るのは n が偶数のときだけ（n を ▶）',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 2, xy: [-2.2, 2.2, -1.6, 1.6] },
      items: [
        { latex: 'n=5', param: 'n', options: slider(2, 12, 1) },
        { latex: String.raw`U=\left\{z\in\mathbb{C}\mid z^n=1\right\}`, options: { color: RED } },
        { latex: String.raw`\left\{z\in\mathbb{C}\mid\left|z\right|=1\right\}`, options: { color: GRAY } },
        { latex: String.raw`\left\{z\in\mathbb{C}\mid\left|z\right|<\frac12\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: String.raw`-1\in U`, options: { color: GREEN } },
      ],
    },
    {
      label: '2 点からの距離の比で、平面が分かれる — i（上の赤い点）までの距離が、−i（下）までの距離の k 倍より小さい所。k = 1 でちょうど上半分、ずらすと円の内側か外側になる。−3i が入るのは k が 2 を超えてから（k を ▶）',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 4, xy: [-4.4, 4.4, -3.6, 3.6] },
      items: [
        { latex: 'k=1.6', param: 'k', options: slider(0.4, 2.5) },
        { latex: String.raw`A=\left\{z\in\mathbb{C}\mid\left|z-i\right|<k\left|z+i\right|\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: String.raw`\left\{z\in\mathbb{C}\mid z^2=-1\right\}`, options: { color: RED } },
        { latex: String.raw`-3i\in A`, options: { color: GREEN } },
      ],
    },
    {
      label: '扇を 2 乗すると、開きが 2 倍になる — 偏角が a までの扇 S（青）と、その点を全部 2 乗した集合（オレンジ）。a が π/2 に近づくと上半分いっぱいに広がり、i が入るのは a が π/4 を超えてから（a を ▶）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-2.8, 2.8, -1.2, 2.8] },
      items: [
        { latex: 'a=0.9', param: 'a', options: slider(0.2, 1.5) },
        { latex: String.raw`S=\left\{z\in\mathbb{C}\mid0<\arg z<a,\ \left|z\right|<\frac32\right\}`, options: { color: BLUE, opacity: 0.45 } },
        { latex: String.raw`\left\{z^2\mid z\in S\right\}`, options: { color: ORANGE, opacity: 0.3 } },
        { latex: String.raw`i\in\left\{z^2\mid z\in S\right\}`, options: { color: GREEN } },
      ],
    },
  ],
}
