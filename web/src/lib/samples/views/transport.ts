// 時間で変わる流れと、運ばれる領域のサンプル（文書 30 の DF7）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。題は自分たちの言葉で。スライダーは座標・媒介変数の文字（w・x・y・z・t・r）を避ける
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false, added: true } })

export const SAMPLES: ViewSamples = {
  常微分方程式: [
    {
      label: '揺すられる振り子の、3 つの線 — 場が時刻で変わると、今の矢印に沿う線（破線）・1 つの粒子が通った道（実線）・同じ点から出し続けた粒子の線（点つき）は、別の曲線になる。揺する強さ a を 0 にすると、3 つがぴったり重なる（出す点はつまんで動かせる）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 'a=0.6', param: 'a', options: slider(0, 1.5, 0.05) },
        {
          latex: String.raw`\left(y,-\sin x+a\cos\left(2t\right)\right)`,
          options: { color: '#6b7280', view: { flow: true, flowx: 1.2, flowy: 0, flowto: 8 } },
        },
      ],
    },
  ],
  物理: [
    {
      label: '向きの変わる風と、煙突の煙 — 風は東へ吹きながら、北と南へ振れる。煙（点つきの線）は、煙の粒 1 つが飛んだ道（実線）とも、今の風の向き（破線）とも違う形になる。振れの速さ k と強さ b を動かして比べる',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 11, -4, 4] },
      items: [
        { latex: 'b=0.9', param: 'b', options: slider(0, 2, 0.05) },
        { latex: 'k=1.5', param: 'k', options: slider(0.2, 3, 0.1) },
        {
          latex: String.raw`V\left(x,y,t\right)=\left(1,b\cos\left(kt\right)\right)`,
          options: { color: '#6b7280', view: { flow: true, flowx: 0, flowy: 0, flowto: 10 } },
        },
      ],
    },
    {
      label: '形は崩れても、面積は同じ — 振り子の（角, 速さ）の平面で、四角い範囲 A から始まる動きを全部いっしょに流す。細い渦に巻かれても面積は変わらない。摩擦 c を入れると、面積は e の −ct 乗で縮んでいく（c は 0 から動かす）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 'c=0', param: 'c', options: slider(0, 0.6, 0.02) },
        { latex: String.raw`A=\left[0.4,1.6\right]\times\left[-0.6,0.6\right]`, options: { color: '#c7c7c7', visible: false } },
        {
          latex: String.raw`\left(y,-\sin x-cy\right)`,
          options: { color: '#2d70b3', view: { flowset: 'A', flowto: 12 } },
        },
      ],
    },
  ],
}
