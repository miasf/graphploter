// セルで測るのサンプル（文書 25 の FV13）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// スライダーの ▶ が無い例は、マスを細かくする ▶ が始まる（index.ts の playFrames）。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})
const R = String.raw

const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const GRAY = '#888888'

export const SAMPLES: ViewSamples = {
  測度とルベーグ積分: [
    {
      label: '面積の内側と外側からの評価（楕円と升）',
      flat: true,
      view: { dims: 3, half: 2.4, xy: [-2.7, 2.7, -2, 2] },
      items: [
        { latex: 'h=0.5', param: 'h', options: slider(0.1, 1) },
        { latex: R`S=\left\{\left(x,y\right)\mid x^2+2y^2\le4\right\}`, options: { color: GRAY, opacity: 0.12 } },
        { latex: R`\operatorname{cells}\left(S,h\right)`, options: { color: BLUE } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '面積の評価と境界の細分（ガウス関数の下側）',
      flat: true,
      view: { dims: 3, half: 2, xy: [-2.2, 2.2, -0.75, 1.75] },
      items: [
        { latex: 'h=0.25', param: 'h', options: slider(0.05, 1) },
        { latex: R`\operatorname{cells}\left(S,h\right)`, options: { color: GREEN, view: { adapt: true } } },
        { latex: R`S=\left\{\left(x,y\right)\mid0\le y\le e^{-x^2},\left|x\right|\le2\right\}`, options: { color: GRAY, opacity: 0.12 } },
      ],
    },
  ],
  数論と保型形式: [
    {
      label: '格子点の個数と円の面積（正方形の対応）',
      flat: true,
      view: { dims: 3, half: 7, xy: [-8.6, 8.6, -6.4, 6.4] },
      play: 'r',
      items: [
        { latex: 'r=5.2', param: 'r', options: slider(1.2, 6, 0.05) },
        { latex: R`S=\left\{\left(x,y\right)\mid x^2+y^2\le r^2\right\}`, options: { color: GRAY, opacity: 0.12 } },
        { latex: R`\operatorname{cells}\left(S,1\right)`, options: { color: BLUE, view: { steps: 0 } } },
        { latex: R`\left\{\left(x,y\right)\in\mathbb{Z}^2\mid x^2+y^2\le r^2\right\}`, options: { color: '#000000' } },
      ],
    },
  ],
  凸と不等式: [
    {
      label: '超楕円 |x|ᵖ + |y|ᵖ ≤ 1 の面積（升による評価）',
      flat: true,
      view: { dims: 3, half: 1.25, xy: [-1.6, 1.6, -1.25, 1.25] },
      play: 'p',
      items: [
        { latex: 'p=2', param: 'p', options: slider(0.5, 6, 0.05) },
        { latex: R`S=\left\{\left(x,y\right)\mid\left|x\right|^p+\left|y\right|^p\le1\right\}`, options: { color: GRAY, opacity: 0.12 } },
        { latex: R`\operatorname{cells}\left(S,\frac{1}{16}\right)`, options: { color: GREEN, view: { steps: 3 } } },
      ],
    },
  ],
  フラクタル: [
    {
      label: 'ボックス計数法（コッホ曲線の次元の推定）',
      flat: true,
      view: { dims: 3, half: 0.5, xy: [-0.06, 1.06, -0.27, 0.56] },
      items: [
        { latex: 'n=6', param: 'n', options: slider(0, 7, 1) },
        { latex: 'h=0.1', param: 'h', options: slider(0.05, 0.3) },
        {
          latex: R`\operatorname{cells}\left(\operatorname{lsystem}\left(\text{F},\ \text{F=F+F--F+F},\ 60^{\circ},\ n,\ 3^{-n}\right),h\right)`,
          options: { color: PURPLE, view: { steps: 5 } },
        },
        { latex: R`\operatorname{lsystem}\left(\text{F},\ \text{F=F+F--F+F},\ 60^{\circ},\ n,\ 3^{-n}\right)`, options: { color: PURPLE } },
      ],
    },
  ],
}
