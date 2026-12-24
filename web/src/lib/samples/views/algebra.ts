// 代数の行 K=(B,∧,∨,¬,0,1;E)・添字の演算・妥当と帰結の行のサンプル（文書 32 の BA2）。欄の題名ごとに書くと、その欄の終わりに足される
import { BLUE, GRAY, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '「x か、x でない」は、どの世界でも正しいか — 同じ式を、2 値・3 値・0 から 1 の数の 3 つの代数で調べる。曲線は x ∨ ¬x の値で、a を動かすと、真ん中で 1 から離れるのが見える',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1, xy: [-0.25, 1.25, -0.2, 1.3] },
      items: [
        knob('a', 0.5, 0, 1, 0.05),
        { latex: String.raw`B=\left(\left\{0,1\right\},\land,\lor,\lnot,0,1\right)`, options: { visible: false } },
        { latex: String.raw`B\models x\lor\lnot x` },
        { latex: String.raw`K=\left(\left\{0,\frac12,1\right\},\min,\max,x\mapsto1-x,0,1;\left\{1\right\}\right)`, options: { visible: false } },
        { latex: String.raw`K\models x\lor\lnot x` },
        { latex: String.raw`L=\left(\left[0,1\right],\min,\max,x\mapsto1-x,0,1\right)`, options: { visible: false } },
        { latex: String.raw`L\models x\lor\lnot x` },
        { latex: String.raw`\left(t,t\lor_L\lnot_Lt\right)`, options: { color: BLUE, ranges: { t: ['0', '1'] } } },
        { latex: String.raw`\left(a,a\lor_L\lnot_La\right)`, options: { color: RED } },
        { latex: String.raw`\left\{\left(x,y\right)\mid0\le x\le1,y=1\right\}`, options: { color: GRAY } },
      ],
    },
    {
      label: '約数がつくる代数 — n の約数の「かつ」は最大公約数、「または」は最小公倍数、「でない」は n/x。30 や 42 ならブール代数、12 や 36 のように同じ素数で 2 回割れると、2 の補元が無くなる。n を動かすと表も答えも変わる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-2, 10.5, -10.5, 2] },
      items: [
        knob('n', 30, 2, 48, 1),
        { latex: String.raw`D=\left\{d\in\mathbb{N}\mid d\mid n\right\}`, options: { visible: false } },
        { latex: String.raw`K=\left(D,\gcd,\operatorname{lcm},x\mapsto\frac{n}{x},1,n\right)` },
        { latex: String.raw`K\models x\lor\lnot x=1` },
        { latex: String.raw`K\models x\land\left(y\lor z\right)=\left(x\land y\right)\lor\left(x\land z\right)` },
      ],
    },
    {
      label: '自分で決める 3 値の「かつ」 — 偽 0・分からない 1・真 2 の表のうち、「分からない かつ 分からない」の答えを k で選ぶ。k = 1 なら x ∧ x = x、k = 0 なら崩れる。結合や分配がどうなるかは、代数の行の下に出る',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-1.5, 4, -4, 1.5] },
      items: [
        knob('k', 1, 0, 1, 1),
        { latex: String.raw`T=\begin{pmatrix}\land&0&1&2\\0&0&0&0\\1&0&k&1\\2&0&1&2\end{pmatrix}`, options: { visible: false } },
        { latex: String.raw`S=\begin{pmatrix}\lor&0&1&2\\0&0&1&2\\1&1&1&2\\2&2&2&2\end{pmatrix}`, options: { visible: false } },
        { latex: String.raw`K=\left(\left\{0,1,2\right\},T,S,x\mapsto2-x,0,2;\left\{2\right\}\right)` },
        { latex: String.raw`K\models x\land x=x` },
        { latex: String.raw`x\land\lnot x\models_K y` },
      ],
    },
  ],
}
