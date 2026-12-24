// 外積代数のサンプル（文書 40 の EA1〜EA3。計算エンジンの core/src/exterior.rs）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const hidden = { visible: false }
/** 図を、ほかの行の式で描いてあるサンプルの行（EA5 の図を重ねない） */
const DRAWN = { view: { extpic: 'none' } }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行列式は、外積 1 行で書ける — 2 本の矢印が囲む形は、灰色の正方形の何枚分か。▶ で 4 枚に分けると、2 枚がつぶれ、1 枚が裏返り、残りが 1 枚にまとまる。矢印の先はつかんで動かせる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-2, 6.5, -2.2, 4.6] },
      items: [
        { latex: 'a=3', param: 'a', options: slider(-4, 4, 0.1) },
        { latex: 'b=1', param: 'b', options: slider(-4, 4, 0.1) },
        { latex: 'c=1', param: 'c', options: slider(-4, 4, 0.1) },
        { latex: 'd=2', param: 'd', options: slider(-4, 4, 0.1) },
        { latex: R`A=\begin{pmatrix}a & b\\ c & d\end{pmatrix}`, options: hidden },
        { latex: R`T\left(x\right)=Ax`, options: hidden },
        { latex: R`T\left(e_1\right)\wedge T\left(e_2\right)=D\left(T\right)\,e_1\wedge e_2`, options: { color: BLUE } },
        { latex: R`D\left(T\right)=ad-bc`, options: { color: GREEN } },
      ],
    },
    {
      label: '3 本の外積から、3 次の行列式の 6 つの項が出る — 27 個に分けたうち 21 個はつぶれて 0。▶ で、残る 6 つの箱を 1 つずつ足し引きする。s を −1 にすると、斜めの箱がぺしゃんこになって 0',
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 's=1', param: 's', options: slider(-2, 2, 0.25) },
        { latex: R`A=\begin{pmatrix}2 & 1 & 1\\ 1 & 2 & -1\\ 1 & s & 2\end{pmatrix}`, options: hidden },
        { latex: R`Ae_1\wedge Ae_2\wedge Ae_3=D\left(A\right)\,e_1\wedge e_2\wedge e_3`, options: { color: BLUE, opacity: 0.6 } },
        { latex: R`D\left(A\right)=\det\left(A\right)`, options: { color: GREEN } },
        { latex: R`Ae_2\wedge Ae_1\wedge Ae_3=-D\left(A\right)\,e_1\wedge e_2\wedge e_3`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '入れ替えると符号が変わる約束だけから、外積で行列式が出る — 決めたのは上の 3 行だけ。k を動かしても、その約束で測った値と行列式はいつも同じ。内積（赤）は約束を破るので、外積からは測れない',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-2, 6, -2.2, 5] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(-3, 3, 0.5) },
        { latex: R`D\left(au+bv,w\right)=a\,D\left(u,w\right)+b\,D\left(v,w\right)` },
        { latex: R`D\left(u,v\right)=-D\left(v,u\right)` },
        { latex: R`D\left(e_1,e_2\right)=1`, options: { color: BLUE } },
        { latex: R`A=\begin{pmatrix}3 & k\\ 1 & 2\end{pmatrix}`, options: hidden },
        { latex: R`\overline{D}\left(Ae_1\wedge Ae_2\right)=\det\left(A\right)`, options: { color: GREEN } },
        { latex: R`f\left(u,v\right)=u_1v_1+u_2v_2`, options: hidden },
        { latex: R`\overline{f}\left(u\wedge v\right)=f\left(u,v\right)`, options: { color: RED } },
      ],
    },
    {
      label: '1 + 1 = 0 の世界の外積 — 0 と 1 だけの体では、入れ替えても同じ値なのに、同じものどうしは 0。マス目は、矢印どうしの外積を全部並べた表。p を 3 にすると、斜めの線の両側で色が変わる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 6, xy: [-1, 12, -9.8, 1] },
      items: [
        { latex: 'p=2', param: 'p', options: slider(2, 3, 1) },
        { latex: R`c\left(i,j\right)=\operatorname{mod}\left(\left\lfloor\frac{i}{p}\right\rfloor j-i\left\lfloor\frac{j}{p}\right\rfloor,p\right)`, options: hidden },
        { latex: R`\operatorname{table}\left(c,p^2,p^2\right)` },
        { latex: R`V=\mathbb F_2^3` },
        { latex: R`\forall u\in V,\ \forall v\in V,\ u\wedge v=v\wedge u`, options: { color: GREEN } },
        { latex: R`\forall u\in V,\ u\wedge u=0`, options: { color: PURPLE } },
        { latex: R`e_1\wedge e_2=0`, options: { color: RED } },
      ],
    },
    {
      label: '斜めの板の面積は、3 枚の壁に落ちる影でわかる — 影の面積を 2 乗して足すと、板の面積の 2 乗。a・b・c を動かして板を立てると、床の影がやせて、壁の影が太る',
      openFolder: true,
      view: { dims: 3, half: 4.5 },
      items: [
        { latex: 'a=0', param: 'a', options: slider(-1, 2, 0.25) },
        { latex: 'b=0.5', param: 'b', options: slider(-1, 2, 0.25) },
        { latex: 'c=1.5', param: 'c', options: slider(-1, 2, 0.25) },
        { latex: R`A=\begin{pmatrix}2 & b\\ a & 2\\ 1 & c\end{pmatrix}`, options: hidden },
        { latex: R`\left(2s+bt,as+2t,s+ct\right)\left\{0\le s\le1,0\le t\le1\right\}`, options: { color: BLUE, opacity: 0.8 } },
        { latex: R`\left(2s+bt,as+2t,-2\right)\left\{0\le s\le1,0\le t\le1\right\}`, options: { color: GREEN, opacity: 0.5 } },
        { latex: R`\left(2s+bt,4.4,s+ct\right)\left\{0\le s\le1,0\le t\le1\right\}`, options: { color: RED, opacity: 0.5 } },
        { latex: R`\left(-2,as+2t,s+ct\right)\left\{0\le s\le1,0\le t\le1\right\}`, options: { color: PURPLE, opacity: 0.5 } },
        { latex: R`B=\Lambda^2A`, options: DRAWN },
        { latex: R`\det\left(A^{\mathsf T}A\right)=\operatorname{tr}\left(B^{\mathsf T}B\right)` },
      ],
    },
    {
      label: '1 枚の平面に戻せる組み合わせは、曲線の上だけ — 4 次元の 2 つの面を足したものが、2 本の矢印の外積 1 つに戻るのは、点が赤い曲線に乗ったときだけ。点をつかんで曲線に乗せると、下の行が真に変わる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'k=2', param: 'k', options: slider(-4, 4, 0.5) },
        { latex: 'p=2.5', param: 'p', options: slider(-4, 4, 0.5) },
        { latex: 'q=2', param: 'q', options: slider(-4, 4, 0.5) },
        { latex: R`\xi=e_1\wedge e_2+p\,e_1\wedge e_3+q\,e_2\wedge e_4+k\,e_3\wedge e_4`, options: DRAWN },
        { latex: 'xy=k', options: { color: RED, lineWidth: 3 } },
        { latex: R`\left(p,q\right)`, options: { color: BLUE } },
        { latex: R`\exists u,v\in\mathbb R^4,\ \xi=u\wedge v`, options: { color: GREEN } },
        { latex: R`\xi\wedge\xi=0`, options: { color: PURPLE } },
      ],
    },
    {
      label: '行列式のグラフが、横軸を決して突き抜けない — 折り返すと符号が変わる 4 × 4 の表では、行列式はいつも、ある数の 2 乗。緑の直線を 2 乗したのが青い放物線。k を動かすと、触れる場所だけがすべる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'k=1', param: 'k', options: slider(-2, 2, 0.25) },
        { latex: R`M\left(s\right)=\begin{pmatrix}0 & s & 1 & k\\ -s & 0 & 2 & 1\\ -1 & -2 & 0 & 1\\ -k & -1 & -1 & 0\end{pmatrix}`, options: hidden },
        { latex: R`y=\det\left(M\left(x\right)\right)`, options: { color: BLUE, lineWidth: 3 } },
        { latex: R`y=\operatorname{Pf}\left(M\left(x\right)\right)`, options: { color: GREEN, lineWidth: 3 } },
        { latex: R`\left(1-2k,0\right)`, options: { color: RED } },
        { latex: R`\forall s\in\mathbb R,\ \operatorname{Pf}\left(M\left(s\right)\right)^2=\det\left(M\left(s\right)\right)`, options: { color: PURPLE } },
      ],
    },
  ],
}
