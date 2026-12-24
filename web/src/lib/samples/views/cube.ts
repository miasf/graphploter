// ブール関数の立方体・ブール微分・影響度・代数標準形・点を選んだ展開のサンプル（文書 32 の BA3）。欄の題名ごとに書くと、その欄の終わりに足される。
// ⚙ の鍵は core/src/views/cube.rs の頭
import { BLUE, ORANGE, PURPLE, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
const BOX: [number, number, number, number] = [-0.4, 1.4, -0.4, 1.4]

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: 'スイッチを切り替えて、結果が変わるのはどこか — 立方体の角は 3 つの 0・1 の組、● が 1、○ が 0。a, b, c を 1 にした変数を同時に反転したとき、値の変わる 2 つの角が光る線で結ばれる。a だけなら ∂f/∂x、c だけなら光る線は 3 本',
      openFolder: true,
      view: { dims: 3, half: 1, xy: BOX },
      items: [
        knob('a', 0, 0, 1, 1),
        knob('b', 0, 0, 1, 1),
        knob('c', 1, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(x\land\lnot y\right)\lor z`, options: { color: BLUE } },
        { latex: R`D_{\left(a,b,c\right)}f`, options: { color: RED } },
      ],
    },
    {
      label: '2 回微分すると、線でなく面が光る — D_xD_yf は、x と y を動かす 4 つの角の値を全部 ⊕ したもの。奇数個だけ 1 の面を塗る。a は床の面と天井の面を、b は左の面と右の面を入れ替える（足した項の 2 階微分が 1 になるので）',
      openFolder: true,
      view: { dims: 3, half: 1, xy: BOX },
      items: [
        knob('a', 0, 0, 1, 1),
        knob('b', 1, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(x\land y\land z\right)\oplus\left(a\land x\land y\right)\oplus\left(b\land y\land z\right)`, options: { color: BLUE } },
        { latex: R`D_xD_yf`, options: { color: ORANGE } },
        { latex: R`D_yD_zf`, options: { color: PURPLE } },
      ],
    },
    {
      label: '1 つの角から、ほかの角の値を言い当てる — 角 (1, 0, 0) での微分だけを使って、x, y, z を 1 つずつ反転した先の値を求める（0・1 の世界のテイラー展開）。▶ で 1 歩ずつ進み、下に「増える項」が出る。角をたたくと、そこからの展開に替わる。a を 0 にすると、使う項も変わる',
      openFolder: true,
      view: { dims: 3, half: 1, xy: BOX },
      items: [
        knob('a', 1, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(x\land\lnot y\right)\lor\left(a\land z\right)`, options: { color: BLUE, view: { cubeplay: true, cubeat: 4 } } },
      ],
    },
    {
      label: '4 つのスイッチは、立方体の中の立方体 — 外の 8 個の角が w = 0、内の 8 個が w = 1。光る辺は、1 つだけ反転すると値が変わる所。a が 0 の間は z と w を反転しても何も変わらない。a を 1 にすると、4 つとも同じだけ効くようになる（式の下の影響度が 1/2 にそろう）',
      openFolder: true,
      view: { dims: 3, half: 1, xy: BOX },
      items: [
        knob('a', 0, 0, 1, 1),
        { latex: R`g\left(x,y,z,w\right)=\left(x\land y\right)\oplus\left(a\land z\land w\right)`, options: { color: BLUE, view: { cubelit: 'all' } } },
      ],
    },
  ],
}
