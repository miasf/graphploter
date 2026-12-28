// 構造定数で決める積（計算エンジンの core/src/products.rs）と、対称性での分け方（core/src/views/symmetry.rs）のサンプル。
// スライダーの名前に w・x・y・z・t・r を使わない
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
      label: '「2 乗すると s になる数」を 1 つ足す — 青は、掛けて 0 になってしまう数の並ぶ線。s が負なら原点だけで、どの数でも割れる（複素数）。0 で 1 本の線が現れ、正にすると 2 本に分かれる。矢印の先を線に乗せると、赤い積が 0 になる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-4, 4, -3.2, 3.2] },
      items: [
        { latex: 's=1', param: 's', options: slider(-2, 2, 0.5) },
        { latex: 'a=2', param: 'a', options: slider(-3, 3, 0.5) },
        { latex: 'b=1', param: 'b', options: slider(-3, 3, 0.5) },
        { latex: 'e^2=s', options: { color: BLUE, lineWidth: 3 } },
        { latex: 'p=a+be', options: { color: GREEN } },
        { latex: 'q=a-be', options: { color: PURPLE } },
        { latex: 'pq', options: { color: RED } },
        { latex: 'pq=a^2-sb^2', options: { color: RED } },
      ],
    },
    {
      label: '掛け算の表を、番号の式 1 つで作る — 6 つの元を、番号を足して 6 で割った余りで掛ける。c を 1 から変えると、囲んだ所で「左右を入れ替えても同じ」が壊れる。それでも c が 3 と 4 のときは、3 つを掛けるまとめ方だけは変えてよい',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-2.5, 8, -7, 1.5] },
      items: [
        { latex: 'c=1', param: 'c', options: slider(1, 5, 1) },
        { latex: R`e_ie_j=\sum_kC^k_{ij}e_k`, options: { color: BLUE } },
        { latex: R`C^k_{ij}=\left[k\equiv i+cj\pmod 6\right],\ 0\le i,j,k\le5` },
        { latex: R`\sum_lC^l_{ij}C^m_{lk}=\sum_lC^m_{il}C^l_{jk}`, options: { color: RED } },
        { latex: R`C^k_{ij}=C^k_{ji}`, options: { color: RED } },
        { latex: R`\left(e_0+2e_1\right)\left(e_0+3e_5\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '3 つの部分は、回しても混ざらない — 表 T を、対角の平均・裏返すと符号の変わる分・残りの対称な分に分けた。s で座標を回すと、数はそれぞれの中だけで動き、部分ごとの大きさ（2 乗の和）は変わらない',
      flat: true,
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 8, xy: [-1, 16, -5.5, 2.5] },
      items: [
        { latex: 's=0.6', param: 's', options: slider(0, 6.2, 0.1) },
        { latex: R`T=\begin{pmatrix}4 & 3 & 0\\ -1 & 1 & 2\\ 0 & 2 & 1\end{pmatrix}`, options: hidden },
        { latex: R`Q=\begin{pmatrix}\cos s & -\sin s & 0\\ \sin s & \cos s & 0\\ 0 & 0 & 1\end{pmatrix}`, options: hidden },
        { latex: R`M=QTQ^{\top}`, options: hidden },
        { latex: R`\operatorname{parts}\left(M\right)`, options: { color: BLUE } },
        { latex: R`\operatorname{tr}\left(M\right)=\operatorname{tr}\left(T\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '量子ビットの行列は、4 つの行列の混ぜ具合 — どの 2 次の行列も、I, X, Y, Z を何倍かして足したものにちょうど 1 通りで書ける。矢印は X, Y, Z の倍率。b を 0 にすると、虚数の要る Y の分だけが消える',
      openFolder: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-2, 2, 0.5) },
        { latex: 'b=1', param: 'b', options: slider(-2, 2, 0.5) },
        { latex: 'c=1', param: 'c', options: slider(-2, 2, 0.5) },
        { latex: R`A=\begin{pmatrix}2+c & a-bi\\ a+bi & 2-c\end{pmatrix}`, options: hidden },
        { latex: R`\operatorname{pauli}\left(A\right)`, options: { color: BLUE } },
        { latex: R`X=\begin{pmatrix}0 & 1\\ 1 & 0\end{pmatrix}`, options: hidden },
        { latex: R`Z=\begin{pmatrix}1 & 0\\ 0 & -1\end{pmatrix}`, options: hidden },
        { latex: R`XZ=ZX`, options: { color: RED } },
        { latex: R`\left(X\otimes X\right)\left(Z\otimes Z\right)=\left(Z\otimes Z\right)\left(X\otimes X\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '何度も掛けると、伸びながらずれていく — 表 A を、同じ倍率 k の伸びと、横へずらす N に分けた。四角を A で 0〜5 回写すと、伸びは k のべきで、ずれは回数に比例して効く。N² が 0 なので、式は 2 項で終わる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-1, 9, -1, 5] },
      items: [
        { latex: 'k=1.2', param: 'k', options: slider(0.5, 1.5, 0.1) },
        { latex: R`N=\begin{pmatrix}0 & 1\\ 0 & 0\end{pmatrix}`, options: hidden },
        { latex: 'A=kI+N', options: hidden },
        { latex: 'N^2=0', options: { color: GREEN } },
        { latex: 'A^n', options: { color: BLUE } },
        { latex: 'A^n=k^nI+nk^{n-1}N', options: { color: RED } },
      ],
    },
    {
      label: '3 乗を何個足せば、この式になるか — 青は式が 1 になる曲線。s が正だと実数の 3 乗は 3 個要るのに、複素数を許せば 2 個で足りる。s を負にすると、実数でも 2 個で書けるようになる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 's=1', param: 's', options: slider(-2, 2, 0.5) },
        { latex: 'x^3-3sxy^2=1', options: { color: BLUE, lineWidth: 3 } },
        { latex: R`\operatorname{powersum}\left(x^3-3sxy^2\right)`, options: { color: RED } },
        { latex: R`\operatorname{powersum}\left(6x^2y\right)`, options: { color: GREEN } },
        { latex: R`6x^2y=\left(x+y\right)^3-\left(x-y\right)^3-2y^3`, options: { color: GREEN } },
      ],
    },
  ],
}
