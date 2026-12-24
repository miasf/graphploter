// 外積の図のサンプル（文書 40 の EA5。計算エンジンの core/src/views/exterior.rs）: つまんで裏返す平行四辺形・壁に落ちる 3 つの影・4 つの升・間隔で割る差。
// どれも外積の行そのものの図（⚙「見せ方」）で、絵のために書いた式の行は無い。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: 'つまんで裏返すと、面積が負になる — 矢印の先をつかんで、もう 1 本の向こう側まで回す。ぺしゃんこになる瞬間に 0 になり、回る矢印と ± が逆になる。▶ で、4 枚に分かれてから 1 枚に戻る',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-2.5, 6, -2.4, 4.4] },
      items: [
        { latex: R`u=\left(3,1\right)`, options: hidden },
        { latex: R`v=\left(1,2\right)`, options: hidden },
        { latex: R`W=u\wedge v`, options: { color: BLUE } },
        { latex: R`v\wedge u`, options: { color: PURPLE, visible: false } },
      ],
    },
    {
      label: '1 枚の板が、3 枚の壁に影を落とす — 矢印の先をつかんで板を傾けると、影がやせたり裏返ったりして、3 つの数が変わる。▶ で、板の写しが壁へ 1 枚ずつ落ちる。影をたたくと、どの成分を使うかが分かる',
      openFolder: true,
      view: { dims: 3, half: 4.5 },
      items: [
        { latex: R`u=\left(2,0.5,1\right)`, options: hidden },
        { latex: R`v=\left(-0.5,2,1.5\right)`, options: hidden },
        { latex: R`W=u\wedge v`, options: { color: BLUE } },
      ],
    },
    {
      label: '4 つの升のうち、2 つは消え、1 つは裏返る — 矢印どうしのかけ算を、升に分けた表。升をたたくと元の項が光る。▶ で、残った 2 つが重なって 1 つの数になる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [0.4, 10.4, 0.3, 8.3] },
      items: [
        { latex: 'a=3', param: 'a', options: slider(-4, 4, 0.5) },
        { latex: 'b=1', param: 'b', options: slider(-4, 4, 0.5) },
        { latex: 'c=1', param: 'c', options: slider(-4, 4, 0.5) },
        { latex: 'd=2', param: 'd', options: slider(-4, 4, 0.5) },
        { latex: R`\left(ae_1+be_2\right)\wedge\left(ce_1+de_2\right)`, options: { color: BLUE, view: { extpic: 'table' } } },
      ],
    },
    {
      label: '0 になるはずの面積が、割ると残る — 青い曲線の上の近い 2 点と、横向きの矢印で作った平行四辺形。間隔 h を 0 へ近づけるとつぶれるのに、h で割ったほうは、薄い線の形に落ち着く',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-2.2, 3.8, -1.4, 3.4] },
      items: [
        { latex: 'h=0.5', param: 'h', options: slider(-1, 1, 0.05) },
        { latex: 'c=0.5', param: 'c', options: slider(-1, 1.5, 0.1) },
        { latex: R`g\left(s\right)=\left(s,s^2\right)`, options: hidden },
        { latex: R`\left(s,s^2\right)\left\{-2\le s\le2\right\}`, options: { color: BLUE } },
        { latex: R`v=\left(-1.5,0\right)`, options: hidden },
        { latex: R`\left(g\left(c+h\right)-g\left(c\right)\right)\wedge v`, options: { color: RED } },
        { latex: R`g\left(c\right)`, options: { color: GREEN } },
        { latex: R`g\left(c+h\right)`, options: { color: GREEN } },
      ],
    },
  ],
}
