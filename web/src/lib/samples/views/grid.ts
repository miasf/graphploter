// 格子の漸化式のサンプル（文書 25 の FV22）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 広さと段の数は行の ⚙（view）に書いてある（どの表示範囲で足しても同じ絵になる）。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

/** 升の中身の関数・初めの段の行（曲面や点が升に重ならないように隠す） */
const hidden = { visible: false }

const slider = (min: number, max: number, step = 1) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})

const RED = '#c74440'

/** 縦横とも −r から r まで */
const square = (r: number, steps: number, more = {}) => ({ view: { i0: -r, i1: r, j0: -r, j1: r, steps, ...more } })

export const SAMPLES: ViewSamples = {
  '離散数学': [
    {
      label: '1 次元セル・オートマトン（ウルフラムの規則番号）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 32, xy: [-50, 50, -52, 3] },
      items: [
        { latex: 'R=30', param: 'R', options: slider(0, 255) },
        {
          latex: String.raw`b_{n+1}\left(i\right)=\operatorname{mod}\left(\left\lfloor\frac{R}{2^{4b_n\left(i-1\right)+2b_n\left(i\right)+b_n\left(i+1\right)}}\right\rfloor,2\right)`,
          options: { view: { i0: -48, i1: 48, steps: 48 } },
        },
        { latex: String.raw`b_0\left(i\right)=\max\left(0,1-\left|i\right|\right)`, options: hidden },
      ],
    },
    {
      label: '格子路の数え上げ（通れない升がある場合）',
      flat: true,
      openFolder: true,
      play: 'p',
      view: { dims: 3, half: 6, xy: [-1.6, 9.6, -8.6, 1.6] },
      items: [
        { latex: 'p=3', param: 'p', options: slider(1, 8) },
        {
          latex: String.raw`D\left(i,j\right)=\begin{cases}0&i=p,j=3\\D\left(i-1,j\right)+D\left(i,j-1\right)&\text{otherwise}\end{cases}`,
          options: { view: { rows: 9, cols: 9, color: 'log', play: 'none' } },
        },
        { latex: String.raw`D\left(i,0\right)=1`, options: hidden },
        { latex: String.raw`D\left(0,j\right)=1`, options: hidden },
      ],
    },
    {
      label: 'ライフゲーム（グライダーの周期 4 の移動）',
      flat: true,
      view: { dims: 3, half: 9, xy: [-9, 9, -9, 9] },
      items: [
        {
          latex: String.raw`a_{n+1}\left(i,j\right)=\begin{cases}1&\sum_{p=-1}^{1}\sum_{q=-1}^{1}a_n\left(i+p,j+q\right)=3\\a_n\left(i,j\right)&\sum_{p=-1}^{1}\sum_{q=-1}^{1}a_n\left(i+p,j+q\right)=4\\0&\text{otherwise}\end{cases}`,
          options: square(8, 68, { edge: 'wrap' }),
        },
        {
          latex: String.raw`a_0\left(i,j\right)=\begin{cases}1&j=0,-1\le i\le1\\1&i=1,j=1\\1&i=0,j=2\\0&\text{otherwise}\end{cases}`,
          options: hidden,
        },
      ],
    },
  ],
  '物理': [
    {
      label: '砂山モデル（4 粒で崩れる格子の規則）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 14, xy: [-14, 14, -14, 14] },
      items: [
        { latex: 'N=1000', param: 'N', options: slider(100, 2000, 100) },
        {
          latex: String.raw`a_{n+1}\left(i,j\right)=\operatorname{mod}\left(a_n\left(i,j\right),4\right)+\left\lfloor\frac{a_n\left(i-1,j\right)}{4}\right\rfloor+\left\lfloor\frac{a_n\left(i+1,j\right)}{4}\right\rfloor+\left\lfloor\frac{a_n\left(i,j-1\right)}{4}\right\rfloor+\left\lfloor\frac{a_n\left(i,j+1\right)}{4}\right\rfloor`,
          options: square(16, 100, { settle: true }),
        },
        { latex: String.raw`a_0\left(i,j\right)=N\max\left(0,1-\left|i\right|-\left|j\right|\right)`, options: hidden },
      ],
    },
  ],
  '確率・統計・情報': [
    {
      label: '非対称ランダムウォーク（位置の確率分布）',
      flat: true,
      openFolder: true,
      play: 'q',
      view: { dims: 3, half: 24, xy: [-36, 36, -42, 3] },
      items: [
        { latex: 'q=0.7', param: 'q', options: slider(0, 1, 0.05) },
        {
          latex: String.raw`b_{n+1}\left(i\right)=qb_n\left(i-1\right)+\left(1-q\right)b_n\left(i+1\right)`,
          options: { view: { i0: -40, i1: 40, steps: 40, numbers: false, play: false } },
        },
        { latex: String.raw`b_0\left(i\right)=\max\left(0,1-\left|i\right|\right)`, options: hidden },
        { latex: String.raw`\left(-\left(2q-1\right)t,t\right)`, options: { color: RED, ranges: { t: ['-40', '0'] } } },
      ],
    },
  ],
  '金融・生物・音・暗号': [
    {
      label: '格子上の感染モデル（確率つきセルオートマトン）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 21, xy: [-21, 21, -21, 21] },
      items: [
        { latex: 'p=0.6', param: 'p', options: slider(0, 1, 0.05) },
        { latex: String.raw`X_k\sim U\left(0,1\right)`, options: hidden },
        {
          latex: String.raw`a_{n+1}\left(i,j\right)=\begin{cases}\min\left(2,2a_n\left(i,j\right)\right)&a_n\left(i,j\right)>0\\1&\mathbf{1}_{a_n\left(i-1,j\right)=1}+\mathbf{1}_{a_n\left(i+1,j\right)=1}+\mathbf{1}_{a_n\left(i,j-1\right)=1}+\mathbf{1}_{a_n\left(i,j+1\right)=1}>0,X_{i+100j+10000n}<p\\0&\text{otherwise}\end{cases}`,
          options: square(20, 60, { numbers: false }),
        },
        { latex: String.raw`a_0\left(i,j\right)=\max\left(0,1-\left|i\right|-\left|j\right|\right)`, options: hidden },
      ],
    },
    {
      label: '編集距離（動的計画法の表）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1.6, 8.6, -7.6, 1.6] },
      items: [
        { latex: String.raw`s=\left(1,3,2,4,4,1,2\right)`, options: hidden },
        { latex: String.raw`c=\left(1,2,4,3,1,1,2,3\right)`, options: hidden },
        {
          latex: String.raw`D\left(i,j\right)=\min\left(D\left(i-1,j\right)+1,D\left(i,j-1\right)+1,D\left(i-1,j-1\right)+\mathbf{1}_{s_i\ne c_j}\right)`,
          options: { view: { rows: 8, cols: 9 } },
        },
        { latex: String.raw`D\left(i,0\right)=i`, options: hidden },
        { latex: String.raw`D\left(0,j\right)=j`, options: hidden },
      ],
    },
  ],
}
