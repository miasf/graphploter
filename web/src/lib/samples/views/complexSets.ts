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
      label: '1 の n 乗根と正 n 角形',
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
      label: 'アポロニウスの円（2 点からの距離の比）',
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
      label: '2 乗による扇形の像（偏角の 2 倍）',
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
