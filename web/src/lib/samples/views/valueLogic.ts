// 値としての ∧・∨・⊕・¬ のサンプル（文書 32 の BA1）。欄の題名ごとに書くと、その欄の終わりに足される
import { BLUE, GRAY, ORANGE, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '4 つの角の値を決めると、0・1 の関数が 1 つ決まる — a は左下、b は左上、c は右下、k は右上の角の値。● が 1、○ が 0。0 と 1 を入れ替えると、16 通りの全部が作れる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.2, xy: [-0.6, 1.6, -0.6, 1.6] },
      items: [
        knob('a', 0, 0, 1, 1),
        knob('b', 1, 0, 1, 1),
        knob('c', 1, 0, 1, 1),
        knob('k', 0, 0, 1, 1),
        { latex: String.raw`f\left(x,y\right)=\left(a\land\lnot x\land\lnot y\right)\lor\left(b\land\lnot x\land y\right)\lor\left(c\land x\land\lnot y\right)\lor\left(k\land x\land y\right)`, options: { color: BLUE } },
        { latex: String.raw`\left\{\left(x,y\right)\mid0\le x\le1,0\le y\le1\right\}`, options: { color: GRAY } },
      ],
    },
    {
      label: '0・1 の関数の微分を 3 通りに書く — ∂f/∂x は「x を反転すると値が変わる所」。記号でも、0 と 1 を入れた 2 つの値の ⊕ でも、反転した点との ⊕ でも、同じ点に重なる。a で関数を替える',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.2, xy: [-0.6, 1.6, -0.6, 1.6] },
      items: [
        knob('a', 1, 0, 1, 1),
        { latex: String.raw`f\left(x,y\right)=\left(x\land y\right)\lor\left(a\land\lnot x\right)`, options: { visible: false } },
        { latex: String.raw`z=\frac{\partial f}{\partial x}`, options: { color: RED } },
        { latex: String.raw`z=f\left(0,y\right)\oplus f\left(1,y\right)`, options: { color: BLUE } },
        { latex: String.raw`z=f\left(x,y\right)\oplus f\left(x\oplus1,y\right)`, options: { color: ORANGE } },
      ],
    },
  ],
}
