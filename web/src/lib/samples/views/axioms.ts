// 性質だけで決めた写像のサンプル（文書 35 の DT3。計算エンジンの core/src/axioms.rs）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const LINE = R`D\left(au+bv,w\right)=a\,D\left(u,w\right)+b\,D\left(v,w\right)`
const SWAP = R`D\left(u,v\right)=-D\left(v,u\right)`

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行列式の公理的な定義（多重線形性・交代性・正規化）',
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
      label: '交代双線形形式と行列式の定数倍（正規化の役割）',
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
      label: '線形写像と基底の像（T(e₁) と T(e₂)）',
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
      label: '外積の公理的な定義（双線形性と交代性）',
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
        { latex: R`P=\left(2,0,s\right)`, options: { color: BLUE } },
        { latex: R`Q=\left(0,2,1\right)`, options: { color: GREEN } },
        { latex: R`N=\frac{1}{2}C\left(P,Q\right)`, options: { color: RED } },
      ],
    },
  ],
}
