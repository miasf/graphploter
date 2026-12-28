// 順序と履歴を忘れない展開のサンプル（core/src/views/histories.rs）。1 題につき 1 個
import { BLUE, GREEN, ORANGE, PURPLE, RED, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '着く所は同じでも、通る順で変わる数 — 青は、始点と終点をまっすぐ結んだ線と道が囲む、符号つきの面積。初めの角 (a, b) を動かすと、増え（1 次）は変わらずに、2 次の値だけが変わる。▶ で道を進む',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-0.8, 1.8, -0.6, 1.6] },
      items: [
        knob('a', 1, -0.5, 1.5, 0.05),
        knob('b', 0, -0.5, 1.5, 0.05),
        { latex: R`X=\left[\left(0,0\right),\left(a,b\right),\left(\frac{2}{5},\frac{3}{5}\right),\left(1,1\right)\right]`, options: hidden },
        { latex: R`\int_{s<t}dX^1_s\,dX^2_t`, options: { color: BLUE } },
      ],
    },
    {
      label: '時刻の順を忘れると、違う所に着く — 回しながら伸び縮みさせる行列 A(s) を、時刻の順に積む。⚙ の項の番号を上げると、足した所まで（濃い線）が本当の道すじに近づく。薄い線は、順を忘れて先に足した行列の指数',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2.5, xy: [-2.6, 2.6, -1.6, 2.2] },
      items: [
        knob('c', 1, 0, 2, 0.05),
        { latex: R`A\left(s\right)=\begin{pmatrix}cs&-1\\1&-cs\end{pmatrix}`, options: hidden },
        { latex: R`\mathcal{T}\exp\left(\int_0^{\frac{3}{2}}A\left(s\right)\,ds\right)`, options: { color: PURPLE, lineWidth: 3, view: { exopen: true, exshow: 'sum', exn: 3 } } },
      ],
    },
    {
      label: '足しても近づかないのに、逆行列はある — 点は I + λK + λ²K² + … を途中まで足した行列の行き先、矢印の先が逆行列の行き先。λ を √2 より大きくすると、点は離れていくが、逆行列は残る',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-2.6, 3.4, -1.6, 2.8] },
      items: [
        knob('l', 0.8, -2.5, 2.5, 0.05),
        { latex: R`K=\begin{pmatrix}0&1\\\frac{1}{2}&0\end{pmatrix}`, options: hidden },
        { latex: R`\left(I-lK\right)^{-1}`, options: { color: RED, lineWidth: 3, view: { exopen: true, exshow: 'sum', exn: 8 } } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '今の出力に、昔のどの 2 つの組が効いたか — マスの (i, j) は、i 歩前と j 歩前の入力を掛けた項。⚙ で時刻と、1 次・2 次を選ぶ。h を変えると (1, 2) と (2, 1) の係数の片方だけが変わる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-0.6, 4.6, -0.6, 3.6] },
      items: [
        knob('h', 3, -4, 4, 0.5),
        { latex: R`U=\left[1,2,-1,3,1,2,-2,1\right]`, options: hidden },
        { latex: R`H=\begin{pmatrix}1&h&0\\1&2&-1\\0&-1&\frac{1}{2}\end{pmatrix}`, options: hidden },
        { latex: R`y_t=\sum_{i=1}^{3}\frac{1}{i}U_{t-i}+\sum_{i=1}^{3}\sum_{j=1}^{3}H_{ij}U_{t-i}U_{t-j}`, options: { color: GREEN, view: { exopen: true, exshow: 'term', exn: 2, exat: 7 } } },
      ],
    },
  ],
  物理: [
    {
      label: '離れて見ると、電荷の集まりは単純になる — 2 つの電荷の作る値を、単極・双極・四重極の順に足す。⚙ の項の番号を上げると、赤い円の外では元の値に近づき、中では離れる。q を −1 にすると、単極が消えて双極から始まる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-2.2, 2.2, -1.8, 1.8] },
      items: [
        knob('q', 1, -2, 2, 0.1),
        { latex: R`z=\frac{1}{\sqrt{\left(x-\frac{1}{2}\right)^2+y^2}}+\frac{q}{\sqrt{\left(x+\frac{1}{2}\right)^2+y^2}}`, options: { color: ORANGE, view: { exopen: true, exshow: 'sum', exn: 2 } } },
      ],
    },
  ],
}
