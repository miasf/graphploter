// 性質だけで決めた写像のサンプル（文書 35 の DT3。計算エンジンの core/src/axioms.rs）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
/** 原点から出る線分（t は 0〜1） */
const UNIT = { ranges: { t: ['0', '1'] as [string, string] } }
const LINE = R`D\left(au+bv,w\right)=a\,D\left(u,w\right)+b\,D\left(v,w\right)`
const SWAP = R`D\left(u,v\right)=-D\left(v,u\right)`

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行列式の式は、書かなくても決まる — 決めたのは 3 つの約束だけ。▶ で、4 つに分けた平行四辺形のうち 2 つがつぶれ、残りが u₁v₂ − u₂v₁ にまとまる。u・v の先はつかんで動かせる',
      flat: true,
      view: { dims: 3, half: 5, xy: [-2, 6, -2, 5] },
      items: [
        { latex: LINE },
        { latex: SWAP },
        { latex: R`D\left(e_1,e_2\right)=1`, options: { color: BLUE } },
        { latex: R`D\left(\left(3,1\right),\left(1,2\right)\right)`, options: { color: GREEN } },
        { latex: R`D\left(Au,Av\right)=\det\left(A\right)D\left(u,v\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: '最後の 1 つを決めないと、目盛りだけが決まらない — 線型と入れ替えの約束だけなら、答えは「面積の c 倍」。c を動かすと値は変わるのに、「つぶれたら 0」は変わらない',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 5, xy: [-2, 6, -2, 5] },
      items: [
        { latex: 'c=2', param: 'c', options: slider(-3, 3, 0.5) },
        { latex: LINE },
        { latex: R`D\left(u,u\right)=0` },
        { latex: SWAP, options: { color: BLUE } },
        { latex: R`D\left(\left(1,2\right),\left(2,4\right)\right)`, options: { color: RED } },
        { latex: R`D\left(\left(3,1\right),\left(1,2\right)\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '2 つの矢印の行き先だけで、平面の全部の行き先が決まる — e₁ と e₂ がどこへ行くかを書くと、残りは線型の約束が決める。k を動かすと、方眼が丸ごと傾く',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 5, xy: [-4, 6, -3, 5] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(-2, 2, 0.25) },
        { latex: R`T\left(au+bv\right)=a\,T\left(u\right)+b\,T\left(v\right)` },
        { latex: R`T\left(1,0\right)=\left(2,0\right)` },
        { latex: R`T\left(0,1\right)=\left(k,1\right)`, options: { color: BLUE } },
        { latex: R`T\left(2,3\right)`, options: { color: RED } },
      ],
    },
    {
      label: '回る 3 つの約束から、直角に立つ矢印が出てくる — e₁, e₂, e₃ を順に回す約束と線型だけで、外積の 6 つの項が全部決まる。s を動かしても、C(P, Q) は P にも Q にも垂直',
      flat: false,
      play: 's',
      view: { dims: 3, half: 4 },
      items: [
        { latex: 's=1', param: 's', options: slider(-3, 3, 0.25) },
        { latex: R`C\left(au+bv,w\right)=a\,C\left(u,w\right)+b\,C\left(v,w\right)` },
        { latex: R`C\left(u,v\right)=-C\left(v,u\right)` },
        { latex: R`C\left(e_1,e_2\right)=e_3` },
        { latex: R`C\left(e_2,e_3\right)=e_1` },
        { latex: R`C\left(e_3,e_1\right)=e_2` },
        { latex: R`P=\left(2,0,s\right)` },
        { latex: R`Q=\left(0,2,1\right)` },
        { latex: R`t\left(2,0,s\right)`, options: { color: BLUE, ...UNIT } },
        { latex: R`t\left(0,2,1\right)`, options: { color: GREEN, ...UNIT } },
        { latex: R`\frac{t}{2}C\left(P,Q\right)`, options: { color: RED, ...UNIT } },
      ],
    },
  ],
}
