// 0・1 の関数の 4 つの展開を並べて見るサンプル。欄の題名ごとに書くと、その欄の終わりに足される。⚙ の鍵は core/src/views/truth_forms.rs の頭
import { BLUE, PURPLE, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
const BOX: [number, number, number, number] = [-0.4, 6.1, -1.6, 2.9]

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '1 つの表を、4 通りの足し算で作る — 右の 4 列は、同じ 0・1 の表を「x で 2 つに割る」「⊕ の多項式」「ふつうの足し引きの多項式」「+1 と −1 の波」で書いたときの係数。マスをたたくと、その項が効く角が立方体と表の両方で囲まれる。式の下の欄で「ここまで」「元との差」に替えて、番号を動かす。a = 0 は 3 人の多数決、a = 1 は「1 の数が奇数」',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: BOX },
      items: [
        knob('a', 0, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(\left(1-a\right)\land\operatorname{maj}\left(x,y,z\right)\right)\lor\left(a\land\left(x\oplus y\oplus z\right)\right)`, options: { color: BLUE, view: { tf: true, tfpick: 26 } } },
      ],
    },
    {
      label: '「決めていない」は 0 ではない — x が 1 のときの答えだけを y と決めた表。x = 0 の行は ×（決めていない）で、その値が要る係数は「?」のまま。a を 1 にすると x = 0 の行を b に決める。b = 1 なら「x ならば y」、b = 0 なら「x かつ y」で、係数の列はまったく違う',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: BOX },
      items: [
        knob('a', 0, 0, 1, 1),
        knob('b', 1, 0, 1, 1),
        { latex: R`f\left(x,y\right)=\begin{cases}y&x=1\\b&x<a\end{cases}`, options: { color: PURPLE, view: { tf: true, tfpick: 13, tfshow: 'whole' } } },
      ],
    },
  ],
}
