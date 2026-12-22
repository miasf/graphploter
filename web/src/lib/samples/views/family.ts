// 番号で並べる族のサンプル（文書 25 の FV21）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '名前のある曲線（媒介変数・極）': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  数論と保型形式: [
    {
      label: '円周の点を、番号が m 倍の点と結ぶ — 弦の束がハート形の線を包む（m = 2 で 1 つ、3 で 2 つのくぼみ。m を ▶）',
      flat: true,
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 1.3 },
      items: [
        { latex: 'n=60', param: 'n', options: slider(3, 200, 1) },
        { latex: 'm=2', param: 'm', options: slider(2, 9, 0.02) },
        {
          latex: String.raw`\left\{\left(\left(1-t\right)\cos\frac{2\pi k}{n}+t\cos\frac{2\pi mk}{n},\left(1-t\right)\sin\frac{2\pi k}{n}+t\sin\frac{2\pi mk}{n}\right)\mid0\le t\le1,k\in\left\{0,\dots,n-1\right\}\right\}`,
          options: { color: BLUE, view: { color: true } },
        },
        { latex: String.raw`\left\{e^{\frac{2\pi ik}{n}}\mid k\in\left\{0,\dots,n-1\right\}\right\}`, options: { color: RED } },
      ],
    },
  ],
  'ベクトル・行列': [
    {
      label: '同じ行列を 20 回掛け続けた矢印 — M の累乗で (1, 0) が回りながら縮む（a を変えると、うずの巻き方が変わる）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 1.2 },
      items: [
        { latex: 'a=0.4', param: 'a', options: slider(0.1, 1.5, 0.01) },
        { latex: String.raw`M=0.93\begin{pmatrix}\cos a&-\sin a\\\sin a&\cos a\end{pmatrix}`, options: { visible: false } },
        { latex: String.raw`\left\{tM^k\left(1,0\right)\mid0\le t\le1,k\in\left\{0,\dots,20\right\}\right\}`, options: { color: BLUE } },
        { latex: String.raw`\left\{M^k\left(1,0\right)\mid k\in\left\{0,\dots,20\right\}\right\}`, options: { color: RED } },
      ],
    },
  ],
  物理: [
    {
      label: '丸い鏡に平行な光を当てる — 反射した光線の束が、コーヒーカップの底の明るい線（火線）を作る（光線の数 n を ▶）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.2 },
      items: [
        { latex: 'n=10', param: 'n', options: slider(1, 40, 1) },
        { latex: String.raw`\left(\cos t,\sin t\right)`, options: { color: GRAY } },
        {
          latex: String.raw`\left\{\left(\cos\frac{\pi k}{2n+1}-1.6t\cos\frac{2\pi k}{2n+1},\sin\frac{\pi k}{2n+1}-1.6t\sin\frac{2\pi k}{2n+1}\right)\mid0\le t\le1,k\in\left\{-n,\dots,n\right\}\right\}`,
          options: { color: BLUE },
        },
      ],
    },
  ],
  位相幾何: [
    {
      label: 'トーラスは「円の点ごとに円を 1 つ付けたもの」— 底の円の k 番目の点に立つ輪を並べる（輪の数 n を ▶ で増やすと面が見えてくる）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'n=12', param: 'n', options: slider(1, 60, 1) },
        {
          latex: String.raw`\left\{\left(\left(2+0.7\cos t\right)\cos\frac{2\pi k}{n},\left(2+0.7\cos t\right)\sin\frac{2\pi k}{n},0.7\sin t\right)\mid0\le t\le2\pi,k\in\left\{0,\dots,n-1\right\}\right\}`,
          options: { color: BLUE, view: { color: true } },
        },
        { latex: String.raw`\left(2\cos t,2\sin t,0\right)`, options: { color: RED } },
      ],
    },
  ],
  '名前のある曲線（媒介変数・極）': [
    {
      label: '自分の曲線を番号で並べる — f と g を書き換えると、k 番目の曲線 (f(t), g(t) + k/4) が n 本できる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'n=9', param: 'n', options: slider(1, 40, 1) },
        { latex: String.raw`f\left(t\right)=3\cos t` },
        { latex: String.raw`g\left(t\right)=\sin2t` },
        {
          latex: String.raw`\left\{\left(f\left(t\right),g\left(t\right)+\frac{k}{4}\right)\mid0\le t\le2\pi,k\in\left\{1,\dots,n\right\}\right\}`,
          options: { color: GREEN },
        },
      ],
    },
  ],
}
