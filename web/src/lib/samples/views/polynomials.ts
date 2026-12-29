// 多項式の項と根のサンプル: 項の矢印・最大の項の線・根が重なる所の影・係数を回したときの入れ替わり（ボタンは views/polynomialRow.ts）。
// 欄の題名（samples.ts の OLD_SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。どの欄に出るかは placement.ts
import type { SampleItem } from '../../samples.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
const slider = (name: string, value: number, min: number, max: number, step: number): SampleItem => ({
  latex: `${name}=${value}`,
  param: name,
  options: { slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } },
})
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

export const SAMPLES: ViewSamples = {
  '代数曲線と特異点': [
    {
      label: '足し算の矢印が、元の所へ戻る瞬間 — 1, z, z², z³, z⁴ を頭と尾でつなぐ。点 z を単位円に沿って回すと（q が偏角）、1 周の 1/5 ごとに正五角形が閉じ、そこが根。丸い点 z を直接つかんでもよい',
      flat: true,
      openFolder: true,
      play: 'q',
      view: { dims: 3, half: 2.6, xy: [-2.6, 3.4, -1.8, 2.6] },
      items: [
        slider('q', 0.9, 0, 6.3, 0.05),
        { latex: R`f\left(z\right)=1+z+z^{2}+z^{3}+z^{4}`, options: { color: BLUE, opacity: 0.35, view: { terms: true, termx: 0.62, termy: 0.78 }, fieldExprs: { 'view.termx': R`\cos q`, 'view.termy': R`\sin q` } } },
      ],
    },
    {
      label: '太った領域が、やせて骨組みになる — 2 次曲線の解の大きさを、t を底にした対数の目盛りで見る。係数のいくつかを t 倍しながら t を大きくすると、領域は、いちばん大きい項が 2 つ並ぶ折れ線（橙）へ縮む。折れ線は近似で、解の像そのものではない',
      flat: true,
      openFolder: true,
      play: 't',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: R`\left(z,w\right)\in\mathbb{C}^{2}` },
        slider('t', 6, 1.5, 200, 0.5),
        { latex: R`1+tz+tw+z^{2}+tzw+w^{2}=0`, options: { visible: false } },
        { latex: R`\left(\frac{\ln\left|z\right|}{\ln t},\frac{\ln\left|w\right|}{\ln t}\right)`, options: { color: PURPLE, opacity: 0.4, view: { amptrop: true } } },
      ],
    },
    {
      label: '面を真上から照らすと、影の縁で根が重なる — xz² + yz + a = 0 の根 z を高さにした面。床の線の 1 本は 2 つの根が 1 つになる所（判別式 = 0）、もう 1 本は根が無限の高さへ逃げる所（x = 0）。線を越えると、真上にある面の枚数が変わる',
      flat: false,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 5 },
      items: [
        slider('a', 1, -2, 2, 0.1),
        { latex: R`xz^{2}+yz+a=0`, options: { color: GREEN, opacity: 0.5, view: { fold: true, foldx: 2, foldy: 1 } } },
      ],
    },
    {
      label: '係数が 1 周して戻ると、根は席を替わっている — z³ − 3z + c = 0 の c を、半径 k の円に沿って 1 周させる。k が 2 より小さければ根は元の席へ、2 より大きいと c = 2 と c = −2 をまとめて囲んで、3 つの根が順に入れ替わる。▶ で根が動く',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 3.4 },
      items: [
        slider('k', 2.6, 0.2, 4, 0.2),
        { latex: R`z^{3}-3z+c=0`, options: { color: BLUE, lineWidth: 3 } },
        { latex: R`c=ke^{i\theta}`, options: { color: GREEN, opacity: 0.6 } },
        { latex: R`0\le\theta\le2\pi` },
      ],
    },
  ],
}
