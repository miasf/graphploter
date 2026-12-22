// 閉包・内部・境界と、部分空間の中での境界のサンプル（文書 26 の SN22・SN15）。欄の題名ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const GRAY = '#8a8a8a'

export const SAMPLES: ViewSamples = {
  '点集合位相': [
    {
      label: '閉じてから内部をとると、抜けた点がうまる — A は区間から点 a を抜いたもの。上の段から A・閉包・閉包の内部。a が区間の外へ出ると、A に抜けが無くなる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -1.6, 2.4] },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(-3, 3, 0.1) },
        { latex: String.raw`A=\left\{x\mid-2<x<2,x\ne a\right\}`, options: { visible: false } },
        { latex: String.raw`\operatorname{int}\left(\overline{A}\right)`, options: { color: BLUE, lineWidth: 5, view: { stages: true } } },
      ],
    },
    {
      label: '岸の中だけで考える境界 — A は上半平面 Y に入った円板。まっすぐな底の辺は、Y の中で見れば外側に点が無いので、境界 ∂_Y A に入らない。h で円板を上下に',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2.2, xy: [-2.4, 2.4, -0.8, 2.6] },
      items: [
        { latex: 'h=0.4', param: 'h', options: slider(-0.9, 1.5, 0.05) },
        { latex: String.raw`Y=\left\{\left(x,y\right)\mid y\ge0\right\}`, options: { color: GREEN, opacity: 0.12 } },
        { latex: String.raw`A=\left\{\left(x,y\right)\mid x^2+\left(y-h\right)^2<1\right\}\cap Y`, options: { color: GRAY, opacity: 0.3 } },
        { latex: String.raw`\partial_{Y}A`, options: { color: RED, lineWidth: 5 } },
      ],
    },
    {
      label: '集合の計算を 1 段ずつ — 上から A・B・C・B∖C、軸の上が A ∪ (B∖C)。a を動かすと、C で抜いた所が A で少しずつうまる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-4.4, 4.4, -1.6, 3.4] },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(-3, 3, 0.1) },
        { latex: String.raw`A=\left\{x\mid-3\le x\le a\right\}`, options: { visible: false } },
        { latex: String.raw`B=\left\{x\mid-1\le x<3\right\}`, options: { visible: false } },
        { latex: String.raw`C=\left\{x\mid0<x\le2\right\}`, options: { visible: false } },
        { latex: String.raw`A\cup\left(B\setminus C\right)`, options: { color: BLUE, lineWidth: 5, view: { line: true, stages: true } } },
      ],
    },
  ],
}
