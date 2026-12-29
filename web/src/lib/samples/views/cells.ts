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
      label: '面積を下と上から追い詰める — 中に全部入るマスだけの広さと、縁に掛かるマスも足した広さ。本当の面積 2√2π ≈ 8.886 は、いつもその間にある。▶ でマスを半分ずつにすると、すき間もほぼ半分ずつになる。S の不等式を書き換えると、自分の図形で測れる',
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
      label: '割るのは縁だけでよい — 釣り鐘の形 0 ≤ y ≤ e^(−x²) の下の面積。中と決まった大きなマスはそのままにして、曲線の通るマスだけを 4 つに割っていく。S を y ≤ sin x などに替えても、同じやり方で面積が挟める',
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
      label: '円の中に整数の点はいくつあるか — 点 1 つに、その点を左下の角にもつ 1 辺 1 のマスを 1 つ配る。だから点の数は、だいたい円の面積 πr²。r を動かすと、ずれるのは縁のオレンジのマスの分だけ',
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
      label: '丸からひし形、星へ — |x|^p + |y|^p ≤ 1 の p を動かす。p = 2 は円（面積 π）、p = 1 はひし形（面積 2。縁がマスの角をちょうど通る）、p を大きくすると正方形（面積 4）に近づき、1 より小さいとへこんだ星になる。下の挟みで面積を読む',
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
      label: '海岸線をマスで数える — 1 辺を半分にすると、まっすぐな線ならマスの数は 2 倍、面なら 4 倍。このぎざぎざの線では約 2.4 倍になる。この増え方から読んだ次元 D は、線（1）と面（2）の間の約 1.25（もっと細かく作れば log 4 / log 3 ≈ 1.262 に近づく）。n を小さくすると、細かいマスではただの折れ線（2 倍）に戻る',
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
