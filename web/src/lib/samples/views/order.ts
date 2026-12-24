// 束のハッセ図・補元・含意・演算の組から作れる関数のサンプル（文書 32 の BA5）。欄の題名ごとに書くと、その欄の終わりに足される。
// ⚙ の鍵は core/src/views/order.rs の頭
import { BLUE, PURPLE, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '割り切る関係を、下から上へ積み上げた図 — n の約数を、割り切るすぐ上の数と線で結ぶ。図の点をたたいて 2 つの数を選ぶと、下へ伸びる道の先が最大公約数、上へ伸びる道の先が最小公倍数。n を変えると、素因数の形で図の形が変わる（30 は立方体、36 は 3 × 3 のます目、32 は 1 本の鎖）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-2.6, 2.9, -0.7, 4.8] },
      items: [
        knob('n', 36, 2, 60, 1),
        { latex: R`D=\left\{d\in\mathbb{N}\mid d\mid n\right\}`, options: { visible: false } },
        { latex: R`K=\left(D,\mid\right)`, options: { visible: false } },
        { latex: R`\operatorname{hasse}\left(K\right)`, options: { color: BLUE, view: { ordershow: 'path' } } },
      ],
    },
    {
      label: '「a と組んでも b を超えない」いちばん大きい元 — ● は、a との最大公約数が b を割り切る約数 z。その中でいちばん上の元が「a ならば b」の値になる。36 の約数では a = 6、b = 2 の答えは 4 で、「a でない、または b」の 6 とは違う',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-2.6, 2.9, -0.7, 4.8] },
      items: [
        knob('a', 6, 1, 36, 1),
        knob('b', 2, 1, 36, 1),
        { latex: R`D=\left\{1,2,3,4,6,9,12,18,36\right\}`, options: { visible: false } },
        { latex: R`K=\left(D,\gcd,\operatorname{lcm},x\mapsto\frac{36}{x},1,36\right)`, options: { visible: false } },
        { latex: R`\operatorname{hasse}\left(K,\left\{z\in D\mid\gcd\left(a,z\right)\mid b\right\}\right)`, options: { color: BLUE } },
        { latex: R`6\Rightarrow_{K}2` },
      ],
    },
    {
      label: '分配の法則が崩れる、いちばん小さい 2 つの形 — 5 つの数を「割り切る」で並べた図。k = 5 なら中段に 3 つ並ぶ形、k = 4 なら五角形。どちらも x ∧ (y ∨ z) と (x ∧ y) ∨ (x ∧ z) が違う元になり、図に x・y・z と左右の値が出る。⚙ の「反例の番号」で、ほかの反例も見られる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2.4, xy: [-2.2, 2.6, -0.8, 3.6] },
      items: [
        knob('k', 5, 4, 5, 1),
        { latex: R`K=\left(\left\{1,2,3,k,60\right\},\mid\right)`, options: { visible: false } },
        { latex: R`\operatorname{hasse}\left(K\right)`, options: { color: PURPLE, view: { ordershow: 'dist' } } },
        { latex: R`K\models x\land\left(y\lor z\right)=\left(x\land y\right)\lor\left(x\land z\right)` },
      ],
    },
    {
      label: '1 つの部品だけで、どこまで作れるか — 点は 2 つの入力の関数 16 個の全部で、● が部品 f をつないで作れるもの。▶ で 1 段ずつ増える。a = 1 の f は「両方 1 でなければ 1」で、全部が作れる。a = 0 の f はただの「かつ」で、3 個で止まる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4.4, xy: [-4.4, 5, -2, 6] },
      items: [
        knob('a', 1, 0, 1, 1),
        { latex: R`f\left(x,y\right)=a\oplus\left(x\land y\right)`, options: { visible: false } },
        { latex: R`\operatorname{gen}\left(f\right)`, options: { color: RED } },
      ],
    },
  ],
}
