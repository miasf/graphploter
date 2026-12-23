// 分割 Δ のサンプル（文書 28 の RL0）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: '【定積分・リーマン和】自分で刻んだ区間で足す — 軸の上の点をつかんで動かすと、一番広い幅 |Δ| と、x² を右端・左端の高さで足した和が変わる（本当の面積は 1/3）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1, xy: [-0.12, 1.12, -0.2, 1.1] },
      items: [
        { latex: String.raw`\Delta=\left[0,0.3,0.5,1\right]`, options: { color: BLUE } },
        { latex: String.raw`y=x^2,0\le x\le1`, options: { color: RED } },
        { latex: String.raw`\left|\Delta\right|`, options: { color: GREEN } },
        { latex: String.raw`\sum_{k=1}^{n}x_k^2\Delta x_k`, options: { color: RED } },
        { latex: String.raw`\sum_{k=1}^{n}x_{k-1}^2\Delta x_k`, options: { color: BLUE } },
      ],
    },
  ],
  '数値計算と信号': [
    {
      label: '【線積分・曲線の長さ】曲がった道の長さを、まっすぐな棒で測る — N 等分した所を結んだ長さの和が、N を増やすと sin の曲線の長さ（約 3.82）に下から近づく（N を ▶）',
      flat: true,
      openFolder: true,
      play: 'N',
      view: { dims: 3, half: 2, xy: [-0.2, 3.35, -0.45, 1.35] },
      items: [
        { latex: 'N=3', param: 'N', options: { slider: { min: 1, max: 24, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,\pi\right],N\right)`, options: { color: BLUE } },
        { latex: String.raw`y=\sin x,0\le x\le\pi`, options: { color: RED } },
        { latex: String.raw`\sum_{k=1}^{N}\sqrt{\left(\Delta x_k\right)^2+\left(\sin x_k-\sin x_{k-1}\right)^2}`, options: { color: BLUE } },
        { latex: String.raw`\int_0^{\pi}\sqrt{1+\cos^2x}\,dx`, options: { color: RED } },
      ],
    },
  ],
}
