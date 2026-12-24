// 集合だけで作る世界（文書 31 の LF7）のサンプル。欄の題名ごとに書くと、その欄の終わりに足される。題と式は自分たちのもの。
// ⚙ の draw は ∈ の図の見せ方（core/src/views/set_of_sets/universe.rs）。点を押すと、その元と、それを元に持つ集合が光る
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const PURPLE = '#6042a6'
const GRAY = '#9a9aa2'

const STAGES = [
  { latex: R`V_0=\varnothing`, options: { visible: false } },
  { latex: R`V_{n+1}=\mathcal{P}\left(V_n\right)`, options: { visible: false } },
]

export const SAMPLES: ViewSamples = {
  集合の書き方: [
    {
      label: '何も無い所から 65536 個 — 空集合だけから始めて「部分集合を全部集める」をくり返すと、0 個、1 個、2 個、4 個、16 個と集合が生まれる。矢印は「下の集合が、上の集合の元」。数に見えるものは数で書いた（n を ▶。点を押すと、中身と、それを入れている集合が光る）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 5, xy: [-7, 7, -4.6, 4.6] },
      items: [
        { latex: 'n=4', param: 'n', options: slider(0, 5, 1) },
        ...STAGES,
        { latex: 'V_n', options: { color: BLUE, lineWidth: 5, view: { draw: 'in' } } },
        { latex: R`\left|V_n\right|`, options: { color: GRAY } },
        { latex: R`\operatorname{rank}\left(V_n\right)`, options: { color: GRAY, visible: false } },
        { latex: R`\forall y\in V_n\left(y\subseteq V_n\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: '順番を、順番の無いもので作る — 集合 {a, b} には前も後ろも無い。それでも {{k}, {k, 2}} と書けば、どちらが 1 つ目かが中身から分かる。数 0, 1, 2 も空集合の入れ子なので、底まで掘ると空集合だけになる。k = 2 のときだけ (k, 2) = (2, k)（k を ▶）',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 5, xy: [-7, 7, -4.6, 4.6] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0, 4, 1) },
        { latex: R`0=\varnothing`, options: { visible: false } },
        { latex: R`p\left(a,b\right)=\left\{\left\{a\right\},\left\{a,b\right\}\right\}`, options: { visible: false, view: { line: true } } },
        { latex: R`p\left(k,2\right)`, options: { color: PURPLE, lineWidth: 5, view: { draw: 'nest' } } },
        { latex: R`\left\{\left\{k\right\},\left\{k,2\right\}\right\}=\left\{\left\{2\right\},\left\{2,k\right\}\right\}`, options: { color: GRAY, view: { line: true } } },
        { latex: R`\left\{k,2\right\}=\left\{2,k\right\}`, options: { color: GRAY, view: { line: true } } },
        { latex: '2\\in3', options: { color: GRAY } },
      ],
    },
    {
      label: '空集合だけで自然数を作る — 0 は何も無い集合、次の数は「今までの数を全部集めた集合」。だから 3 = {0, 1, 2} で、n にはちょうど n 個の元がある。小さい数から大きい数へ、いつも矢印が届く（フォン・ノイマンの構成。n を ▶）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 5, xy: [-7, 7, -4.6, 4.6] },
      items: [
        { latex: 'n=4', param: 'n', options: slider(0, 6, 1) },
        { latex: R`v_0=\varnothing`, options: { visible: false } },
        { latex: R`v_{n+1}=v_n\cup\left\{v_n\right\}`, options: { visible: false } },
        { latex: 'v_n', options: { color: BLUE, lineWidth: 5, view: { draw: 'in' } } },
        { latex: R`\left|v_n\right|`, options: { color: GRAY } },
        { latex: R`v_3=\left\{v_0,v_1,v_2\right\}`, options: { color: GRAY, view: { line: true } } },
        { latex: R`\forall i,j\in\mathbb{N}_0,\left(i<j\iff v_i\in v_j\right)`, options: { color: GRAY } },
        { latex: R`\omega=\left\{v_k\mid k\in\mathbb{N}_0\right\}`, options: { visible: false } },
        { latex: R`\forall x\in\omega,\ x\cup\left\{x\right\}\in\omega`, options: { color: GRAY } },
      ],
    },
  ],
  論理: [
    {
      label: '小さすぎる世界で壊れるもの — 集合が数個しか無い世界 M の中だけで、集合の決まりを 1 つずつ調べる。「2 つを組にした集合がある」と「部分集合を全部集めた集合がある」は、いちばん深い集合でいつも足りなくなる（光っている点が反例。n を ▶ しても直らない）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 5, xy: [-7, 7, -4.6, 4.6] },
      items: [
        { latex: 'n=3', param: 'n', options: slider(1, 4, 1) },
        ...STAGES,
        { latex: 'M=V_n', options: { color: BLUE, lineWidth: 5, view: { draw: 'in' } } },
        { latex: R`\forall a\in M\,\forall b\in M\,\exists p\in M\,\forall z\in M\left(z\in p\Leftrightarrow z=a\lor z=b\right)`, options: { color: RED } },
        { latex: R`\forall x\in M\,\exists p\in M\,\forall z\in M\left(z\in p\Leftrightarrow z\subseteq x\right)`, options: { color: ORANGE } },
        { latex: R`\forall x\in M\,\exists u\in M\,\forall z\in M\left(z\in u\Leftrightarrow\exists y\in M\left(y\in x\land z\in y\right)\right)`, options: { color: GREEN } },
        { latex: R`\forall x\in M\,\forall y\in M\left(\left(\forall z\in M\left(z\in x\Leftrightarrow z\in y\right)\right)\Rightarrow x=y\right)`, options: { color: GRAY } },
        { latex: R`\forall x\in M\left(x\ne\varnothing\Rightarrow\exists y\in x\ y\cap x=\varnothing\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: '中身が同じなのに、別のもの — ふつう、元が全部同じ集合は同じ集合。ところが間の 1 = {∅} が抜けた世界（○）では、∅ と {1} はどちらも「この世界の元を 1 つも持たない」のに別の点。k = 2 で 1 が加わると、見分けが付くようになる（k を ▶）',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 5, xy: [-7, 7, -4.6, 4.6] },
      items: [
        { latex: 'k=0', param: 'k', options: slider(0, 3, 1) },
        ...STAGES,
        { latex: R`M=\left\{\varnothing,\left\{\left\{\varnothing\right\}\right\}\right\}\cup V_k`, options: { color: BLUE, lineWidth: 5, view: { draw: 'in' } } },
        { latex: R`\forall x\in M\,\forall y\in M\left(\left(\forall z\in M\left(z\in x\Leftrightarrow z\in y\right)\right)\Rightarrow x=y\right)`, options: { color: RED } },
        { latex: R`\forall x\in M\left(x\subseteq M\right)`, options: { color: ORANGE } },
      ],
    },
  ],
}
