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
      label: '半開区間の 3 通りの定義（条件・像・存在）',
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
      label: '開区間の像と端点（x² による像）',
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
      label: '円板の射影と断面（存在条件と固定した y）',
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
      label: '直線の族の和集合（傾き 1 から b まで）',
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
      label: '円の族の和集合（共通の接線）',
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
      label: '存在と全称で表す和集合・共通部分（3 枚の円板）',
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
      label: '余弦関数の零点の集合（条件と番号による表示）',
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
      label: '実数の解集合と整数の解集合（sin(x/a) > 0）',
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
      label: '円板の中の格子点の個数',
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
      label: '平方剰余（k² を m で割った余り）',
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
      label: '円周の n 等分点の集合',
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
      label: '接線の上側の共通部分（放物線と半平面）',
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
