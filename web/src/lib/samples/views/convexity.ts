// 凸な集合の見方（文書 30 の DF10: 支持線・支持関数・極集合・分ける直線）のサンプル。欄の題名ごとに書くと、その欄の終わりに足される。
// 題と式は自分たちのもの。どれもスライダーか、絵の ▶（向き）で動く
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

export const SAMPLES: ViewSamples = {
  凸と不等式: [
    {
      label: 'どこから挟んでも幅が同じ、円でない形 — 正三角形の 3 つの角から、辺の長さの円板を描いて重ねた所。向きを 1 周すると支持線の位置 h は変わるのに、反対側との幅はいつも 2。転がしても上の板は揺れない（▶ で向きを回す）',
      flat: true,
      view: { dims: 3, half: 2, xy: [-1.4, 3.4, -1, 2.6] },
      items: [
        {
          latex: R`A=\left\{\left(x,y\right)\mid x^2+y^2\le4,\left(x-2\right)^2+y^2\le4,\left(x-1\right)^2+\left(y-\sqrt3\right)^2\le4\right\}`,
          options: { color: BLUE, opacity: 0.35, view: { support: true } },
        },
        { latex: R`\operatorname{width}\left(A\right)`, options: { color: RED } },
      ],
    },
    {
      label: '角は辺に、辺は角に入れ替わる — 多角形 A と、その極集合。A の点 a をつかんで縁に沿って動かすと、対応する直線 a·y = 1 が極集合の縁をなでていく。s で A の上の角を下げて原点に近づけると、極集合は上へ伸びていく（紫の点は、上向きの支持関数の逆数の高さ）',
      flat: true,
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 2.4, xy: [-3.2, 3.2, -2.4, 2.4] },
      items: [
        { latex: 's=1.2', param: 's', options: slider(0.5, 2, 0.05) },
        { latex: R`A=\operatorname{conv}\left(\left\{\left(-1.5,-0.7\right),\left(1.2,-1\right),\left(1.4,0.42\right),\left(-0.2,s\right)\right\}\right)`, options: { color: BLUE, opacity: 0.4, view: { polar: 'over', px: 1.4, py: 0.42 } } },
        { latex: R`\left(0,\frac{1}{h_A\left(\frac{\pi}{2}\right)}\right)`, options: { color: PURPLE, lineWidth: 5 } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '2 種類の点を、いちばん余裕をもって分ける線 — 青の点と緑の点をそれぞれ輪ゴムで囲み、囲みどうしのいちばん近い 2 点を結ぶ。その真ん中を通る直線が、どちらの点からも一番遠い境目になる。s で緑の群を近づけると余裕が減り、囲みが重なると 1 本の直線では分けられない',
      flat: true,
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 5, xy: [-6, 7, -4.5, 4.5] },
      items: [
        { latex: 's=1.5', param: 's', options: slider(-3, 3, 0.05) },
        { latex: R`P=\left[\left(-4.4,1.2\right),\left(-3.1,-1.9\right),\left(-2.2,2.6\right),\left(-1.3,-0.6\right),\left(-3.4,0.3\right),\left(-1.9,1.1\right)\right]`, options: { color: BLUE } },
        { latex: R`Q=\left[\left(s,1.4\right),\left(s+1.1,-1.6\right),\left(s+2.4,2.7\right),\left(s+3.1,-0.2\right),\left(s+1.7,0.6\right)\right]`, options: { color: GREEN } },
        { latex: R`B=\operatorname{hull}\left(Q\right)`, options: { color: GREEN, opacity: 0.4 } },
        { latex: R`A=\operatorname{hull}\left(P\right)`, options: { color: BLUE, opacity: 0.4, view: { with: 'B' } } },
      ],
    },
  ],
}
