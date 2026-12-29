// 0・1 の状態の動き（固定点・周期・更新の順番・可逆か）のサンプル（文書 32 の BA8）。欄の題名ごとに書くと、その欄の終わりに足される
import { BLUE, GREEN, ORANGE, PURPLE, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '有限集合の写像の反復（固定点と周期軌道）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.2, xy: [-0.6, 1.7, -0.6, 1.7] },
      items: [
        knob('a', 1, 0, 1, 1),
        knob('b', 1, 0, 1, 1),
        knob('c', 1, 0, 1, 1),
        knob('k', 0, 0, 1, 1),
        { latex: String.raw`\left(x,y\right)\mapsto\left(\left(a\land x\right)\oplus\left(b\land y\right),\left(c\land x\right)\oplus\left(k\land y\right)\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: 'T フリップフロップの状態遷移',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1, xy: [-0.7, 1.7, -1, 1] },
      items: [
        knob('q', 3, 1, 8, 1),
        { latex: String.raw`Q_{n+1}=Q_n\oplus T_n`, options: hidden },
        { latex: String.raw`T_n=0^{\operatorname{mod}\left(n,q\right)}`, options: hidden },
        { ...knob('Q_0', 0, 0, 1, 1), param: 'Q0' },
        { latex: String.raw`\operatorname{transitions}\left(Q\right)`, options: { color: PURPLE } },
      ],
    },
  ],
  '離散数学': [
    {
      label: '3 ビットのブール写像の状態遷移図（長さ 6 と 2 の周期）',
      flat: false,
      openFolder: true,
      view: { dims: 3, half: 1.1, xy: [-0.6, 1.6, -0.6, 1.6] },
      items: [{ latex: String.raw`\left(a,b,c\right)\mapsto\left(\lnot c,a,b\right)`, options: { color: GREEN } }],
    },
    {
      label: '線形帰還シフトレジスタ（5 ビットと周期 31）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 6, xy: [-5.6, 5.6, -5.4, 5.6] },
      items: [
        knob('s', 1, 0, 1, 1),
        { latex: String.raw`F\left(a,b,c,d,p\right)=\left(p\oplus\left(s\land b\right),a,b,c,d\right)`, options: { visible: false } },
        { latex: String.raw`\operatorname{transitions}\left(F\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '1 次元セル・オートマトン（規則 60 と規則 30）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 26, xy: [-33, 33, -33, 2] },
      items: [
        knob('s', 0, 0, 1, 1),
        {
          latex: String.raw`b_{n+1}\left(i\right)=b_n\left(i-1\right)\oplus\left(b_n\left(i\right)\lor\left(s\land b_n\left(i+1\right)\right)\right)`,
          options: { view: { i0: -32, i1: 32, steps: 31 } },
        },
        { latex: String.raw`b_0\left(i\right)=\max\left(0,1-\left|i\right|\right)`, options: hidden },
      ],
    },
  ],
}
