// 0・1 の状態の動き（固定点・周期・更新の順番・可逆か）のサンプル（文書 32 の BA8）。欄の題名ごとに書くと、その欄の終わりに足される
import { BLUE, GREEN, ORANGE, PURPLE, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '0・1 の写像をくり返すと、どの状態も固定点か周期に入る — 係数 a, b, c, k を 0 と 1 で切り替えると、矢印のつながり方が変わる。(a∧k)⊕(b∧c) が 1 のときだけ 1 対 1 で、○（二度と戻らない状態）が無い。点を押すと、▶ はそこから',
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
      label: '合図が来るたびに裏返る素子は、合図の 2 倍の周期で元に戻る — 点は今の値 Q、矢印の字は入力 T。T は n が q の倍数のときだけ 1。q を変えると、1 の矢印を通る間隔が変わる。▶ で時間を進める',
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
      label: '立方体の角を 1 辺ずつ歩く輪 — 最後の値を裏返して頭に入れる。8 つの角のうち 6 つは 1 回に 1 文字だけが変わる輪になり、残りの 2 つは立方体を貫いて往復する',
      flat: false,
      openFolder: true,
      view: { dims: 3, half: 1.1, xy: [-0.6, 1.6, -0.6, 1.6] },
      items: [{ latex: String.raw`\left(a,b,c\right)\mapsto\left(\lnot c,a,b\right)`, options: { color: GREEN } }],
    },
    {
      label: 'ずらすたびに 1 つを混ぜると、輪がつながる — 5 個の値を 1 つずつ右へずらし、端の値を頭へ戻す。s=0 なら長さ 5 の短い輪がばらばら、s=1 で 2 つ目の値も混ぜると、00000 のほかの 31 個が 1 本の輪になる',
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
      label: '⊕ だけの規則と、∨ を混ぜた規則 — 1 点から、左の升と自分で次の段を決める。s=0 は入れ子の三角形、s=1 で右の升も ∨ で混ぜると、でたらめに見える模様になる',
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
