// 文書 26 の SN14: 欄「集合の書き方」。同じ集合を 2 通り以上の書き方で重ねるか、端・番号がスライダーで動くもの。
// 題と式は自分たちのもの。開いたときに ▶ を押せるスライダーが 1 つある
import type { SampleGroup } from '../samples'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const PURPLE = '#6042a6'
const GRAY = '#9a9aa2'

export const SET_WRITING_SAMPLES: SampleGroup = {
  title: '集合の書き方',
  field: '式と計算',
  samples: [
    {
      label: '半開区間を 3 通りに書く — 条件（青）・二乗の像（赤）・「ある p で」（緑）。どれも左端は入り、右端 c は入らない（c を ▶）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 4, xy: [-1.5, 7.5, -0.8, 4.2] },
      items: [
        { latex: 'c=4', param: 'c', options: slider(1, 6) },
        { latex: String.raw`A=\left\{x\mid0\le x<c\right\}`, options: { visible: false } },
        { latex: String.raw`B=\left\{p^2\mid p\in\left(-\sqrt{c},\sqrt{c}\right)\right\}`, options: { visible: false } },
        { latex: String.raw`E=\left\{x\mid\exists p\in\left(-\sqrt{c},\sqrt{c}\right),\ x=p^2\right\}`, options: { visible: false } },
        { latex: String.raw`\left\{\left(x,3\right)\mid x\in A\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: String.raw`\left\{\left(x,2\right)\mid x\in B\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`\left\{\left(x,1\right)\mid x\in E\right\}`, options: { color: GREEN, lineWidth: 5 } },
        { latex: 'x=c', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: 'A=B', options: { color: GRAY } },
      ],
    },
    {
      label: '像の端は、入力の端とは限らない — 入力 (−1, b) を二乗すると、b が 0 を過ぎた所で 0 が入り、1 を過ぎた所で上の端が入れ替わる（b を ▶）',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 3, xy: [-3, 3.6, -0.6, 3.6] },
      items: [
        { latex: 'b=0.6', param: 'b', options: slider(-0.9, 1.8) },
        { latex: String.raw`\left\{\left(p,p^2\right)\mid p\in\left(-1,b\right)\right\}`, options: { color: BLUE } },
        { latex: String.raw`\left\{\left(p,0\right)\mid p\in\left(-1,b\right)\right\}`, options: { color: ORANGE, lineWidth: 5 } },
        { latex: String.raw`\left\{\left(0,p^2\right)\mid p\in\left(-1,b\right)\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`\left(b,b^2\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: '円板の影と切り口 — 「ある y で入る」x を集めると影（緑）、高さ h で切ると切り口（赤）。影はいちばん長い切り口と同じ（h を ▶）',
      flat: true,
      openFolder: true,
      play: 'h',
      view: { dims: 3, half: 3, xy: [-2.6, 4.6, -2.6, 2.6] },
      items: [
        { latex: 'h=0.9', param: 'h', options: slider(-1.8, 1.8) },
        { latex: String.raw`\left(x-1\right)^2+y^2\le3`, options: { color: BLUE, opacity: 0.35 } },
        { latex: String.raw`\left\{\left(x,h\right)\mid\left(x-1\right)^2+h^2\le3\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`S=\left\{x\mid\exists y\in\mathbb{R},\ \left(x-1\right)^2+y^2\le3\right\}`, options: { visible: false } },
        { latex: String.raw`\left\{\left(x,-2.2\right)\mid x\in S\right\}`, options: { color: GREEN, lineWidth: 5 } },
      ],
    },
    {
      label: '傾きを動かした直線を全部集めると扇形 — 直線の族 {y = ax ∣ 1 ≤ a ≤ b} と、2 本の境目の直線（b を ▶）',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 4, xy: [-5, 5, -3.6, 3.6] },
      items: [
        { latex: 'b=3', param: 'b', options: slider(1, 6) },
        { latex: String.raw`\left\{y=ax\mid a\in\left[1,b\right]\right\}`, options: { color: BLUE } },
        { latex: 'y=x', options: { color: ORANGE } },
        { latex: 'y=bx', options: { color: RED } },
      ],
    },
    {
      label: 'ふくらみながら進む円を全部集める — 中心 (a, 0)・半径 a/2 の円の族は、2 本の直線の間をちょうど埋める（b を ▶）',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 4, xy: [-0.8, 8.2, -3.2, 3.2] },
      items: [
        { latex: 'b=3', param: 'b', options: slider(0.5, 5) },
        { latex: String.raw`\left\{\left(x-a\right)^2+y^2=\frac{a^2}{4}\mid a\in\left[0,b\right]\right\}`, options: { color: BLUE } },
        { latex: String.raw`\left(x-b\right)^2+y^2=\frac{b^2}{4}`, options: { color: RED } },
        { latex: String.raw`y=\frac{x}{\sqrt{3}}`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`y=-\frac{x}{\sqrt{3}}`, options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      label: '「どれかに入る」と「全部に入る」— 3 枚の円板の和（青）と共通部分（赤）。間を h だけあけると、共通部分が先に消える（h を ▶）',
      flat: true,
      openFolder: true,
      play: 'h',
      view: { dims: 3, half: 4, xy: [-4.6, 4.6, -3.2, 3.2] },
      items: [
        { latex: 'h=1.1', param: 'h', options: slider(0, 2.4) },
        { latex: String.raw`\left\{\left(x,y\right)\mid\exists k\in\left\{-1,0,1\right\},\ \left(x-kh\right)^2+y^2\le4\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: String.raw`\left\{\left(x,y\right)\mid\forall k\in\left\{-1,0,1\right\},\ \left(x-kh\right)^2+y^2\le4\right\}`, options: { color: RED, opacity: 0.6 } },
      ],
    },
    {
      label: '波が 0 になる所を 2 通りに書く — 条件 cos kx = 0（赤）と、番号 n で並べた点（緑）が同じ所に並ぶ（k を ▶）',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 5, xy: [-7, 7, -2.4, 2.4] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0.5, 3) },
        { latex: String.raw`y=\cos\left(kx\right)`, options: { color: BLUE } },
        { latex: String.raw`\left\{x\mid\cos\left(kx\right)=0\right\}`, options: { color: RED } },
        { latex: String.raw`\left\{\left(\frac{\left(2n+1\right)\pi}{2k},-1.5\right)\mid n\in\mathbb{Z}\right\}`, options: { color: GREEN } },
      ],
    },
    {
      label: '整数だけを拾う — 波が正の所（青い区間）と、そこにある整数（赤い点）。波を伸ばすと拾う整数がまとまって入れ替わる（a を ▶）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 6, xy: [-9.5, 9.5, -2.6, 2.6] },
      items: [
        { latex: 'a=1.4', param: 'a', options: slider(0.8, 3) },
        { latex: String.raw`y=\sin\frac{x}{a}`, options: { color: GRAY } },
        { latex: String.raw`\left\{\left(x,-1.5\right)\mid\sin\frac{x}{a}>0\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: String.raw`\left\{n\in\mathbb{Z}\mid\sin\frac{n}{a}>0\right\}`, options: { color: RED } },
      ],
    },
    {
      label: '円の中の格子点 — 半径 R の円板と、その中に入る整数の組。R が √1, √2, 2, √5 を過ぎるたびに、まとまって増える（R を ▶）',
      flat: true,
      openFolder: true,
      play: 'R',
      view: { dims: 3, half: 5, xy: [-6.6, 6.6, -4.7, 4.7] },
      items: [
        { latex: 'R=2.5', param: 'R', options: slider(0.5, 4.5) },
        { latex: 'x^2+y^2=R^2', options: { color: GRAY } },
        { latex: String.raw`\left\{\left(m,n\right)\in\mathbb{Z}^2\mid m^2+n^2\le R^2\right\}`, options: { color: RED } },
      ],
    },
    {
      label: '二乗の余りは飛び飛び — m で割った余りの表（青）と、縦の軸に集めた値の集合（赤）。出てこない余りがいつもある（m を ▶）',
      flat: true,
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 8, xy: [-2.5, 15.5, -1, 13] },
      items: [
        { latex: 'm=11', param: 'm', options: slider(3, 13, 1) },
        { latex: String.raw`\left\{\left(k,k^2\bmod m\right)\mid k\in\mathbb{Z},\ 0\le k<m\right\}`, options: { color: BLUE } },
        { latex: String.raw`\left\{\left(-1,k^2\bmod m\right)\mid k\in\mathbb{Z},\ 0\le k<m\right\}`, options: { color: RED } },
      ],
    },
    {
      label: '回すたびに増える点 — 単位円の上に n 等分の点を、回した番号 k の像で並べる。n を増やすと円に近づく（n を ▶）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.6, xy: [-2.2, 2.2, -1.5, 1.5] },
      items: [
        { latex: 'n=5', param: 'n', options: slider(1, 24, 1) },
        { latex: 'x^2+y^2=1', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`\left\{\left(\cos\frac{2\pi k}{n},\sin\frac{2\pi k}{n}\right)\mid k\in\mathbb{Z},\ 0\le k<n\right\}`, options: { color: RED } },
      ],
    },
    {
      label: 'どの接線よりも上にある所 — 接点 p を −b から b まで動かした接線の全部より上の点（紫）。b を広げると放物線の内側だけが残る（b を ▶）',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 3] },
      items: [
        { latex: 'b=1', param: 'b', options: slider(0.1, 2.5) },
        { latex: String.raw`\left\{\left(x,y\right)\mid\forall p\in\left[-b,b\right],\ y\ge2px-p^2\right\}`, options: { color: PURPLE, opacity: 0.35 } },
        { latex: 'y=x^2', options: { color: BLUE } },
        { latex: 'y=2bx-b^2', options: { color: ORANGE, lineWidth: 1.5 } },
        { latex: 'y=-2bx-b^2', options: { color: ORANGE, lineWidth: 1.5 } },
      ],
    },
  ],
}
