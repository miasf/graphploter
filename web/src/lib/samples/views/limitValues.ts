// 極限・級数の値を厳密に決める行（core/src/exact/uniform_gap.rs・limit_methods.rs・series_methods.rs）のサンプル。
// 図は番号を動かすと近づく様子を、下の行は極限の等式の真偽を出す。
// スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GRAY = '#8a8a8a'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })

export const SAMPLES: ViewSamples = {
  '極限': [
    {
      label: '一様収束の判定（√(x² + 1/n²) と |x|）',
      flat: true,
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 2, xy: [-1.5, 1.5, -0.3, 1.8] },
      items: [
        { latex: 'm=2', param: 'm', options: slider(1, 20, 1) },
        { latex: String.raw`f_n\left(x\right)=\sqrt{x^2+\frac{1}{n^2}}`, options: { visible: false } },
        { latex: String.raw`y=f_m\left(x\right)`, options: { color: BLUE } },
        { latex: String.raw`y=\left|x\right|`, options: { color: RED } },
        { latex: String.raw`\lim_{n\to\infty}\sup_{x\in\mathbb R}\left|f_n\left(x\right)-\left|x\right|\right|=0` },
      ],
    },
    {
      label: '近似単位元（1 点に集中するガウス核の積分）',
      flat: true,
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 2.5, xy: [-2, 2.6, -0.5, 4.3] },
      items: [
        { latex: 'm=2', param: 'm', options: slider(1, 4, 0.25) },
        { latex: String.raw`y=me^{-m^2\left(x-\frac13\right)^2}\left\{-1\le x\le1\right\}`, options: { color: BLUE } },
        { latex: String.raw`x=\frac13`, options: { color: RED } },
        { latex: String.raw`\lim_{n\to\infty}\int_{-1}^1ne^{-n^2\left(x-\frac13\right)^2}dx=\sqrt\pi` },
        { latex: String.raw`\lim_{n\to\infty}\int_{-1}^1ne^{-n^2\left(x-\frac13\right)^2}\cos\left(\pi x\right)dx=\frac{\sqrt\pi}2` },
      ],
    },
    {
      label: '端点に集中する核の極限（(n+1)xⁿ f(x) の積分）',
      flat: true,
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 2, xy: [-0.2, 1.4, -0.5, 6.5] },
      items: [
        { latex: 'm=3', param: 'm', options: slider(1, 20, 1) },
        { latex: String.raw`f\left(x\right)=\cos x\left\{0\le x\le1\right\}`, options: { color: GRAY } },
        { latex: String.raw`y=\left(m+1\right)x^m\cos x\left\{0\le x\le1\right\}`, options: { color: BLUE } },
        { latex: String.raw`\lim_{n\to\infty}\int_0^1\left(n+1\right)x^n\cos\left(x\right)dx=\cos1` },
      ],
    },
  ],
  '集合の書き方': [
    {
      label: '四次曲線の内部の包含（x⁴ + y⁴ ≤ 1 と円板）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.6, xy: [-1.6, 1.6, -1.6, 1.6] },
      items: [
        { latex: 'c=1', param: 'c', options: slider(0.5, 2, 0.01) },
        { latex: String.raw`x^4+y^4\le1`, options: { color: BLUE } },
        { latex: String.raw`x^2+y^2=c`, options: { color: RED } },
        { latex: String.raw`\left\{\left(x,y\right)\mid x^4+y^4\le1\right\}\subseteq\left\{\left(x,y\right)\mid x^2+y^2\le\frac32\right\}` },
        { latex: String.raw`\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}\subseteq\left\{\left(x,y\right)\mid x^4+y^4\le1\right\}` },
      ],
    },
  ],
  '数列': [
    {
      label: '望遠鏡和（arctan 1/(n² + n + 1) の級数）',
      flat: true,
      openFolder: true,
      play: 'N',
      view: { dims: 3, half: 0.7, xy: [-0.15, 1.15, -0.15, 1.05] },
      items: [
        { latex: 'N=2', param: 'N', options: slider(1, 20, 1) },
        { latex: String.raw`S=\sum_{n=1}^N\arctan\frac1{n^2+n+1}`, param: 'S' },
        { latex: String.raw`x^2+y^2=1\left\{x\ge0,y\ge0\right\}`, options: { color: GRAY } },
        { latex: String.raw`y=x\left\{0\le x\le\cos\frac\pi4\right\}`, options: { color: RED } },
        { latex: String.raw`y=x\tan S\left\{0\le x\le\cos S\right\}`, options: { color: BLUE } },
        { latex: String.raw`\sum_{n=1}^\infty\arctan\frac1{n^2+n+1}=\frac\pi4` },
      ],
    },
  ],
}
