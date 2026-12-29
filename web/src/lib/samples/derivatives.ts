// 微分の種類（文書 41 の CG2）のサンプル。旧い欄「極限」の終わりに入り、placement.ts で新しい欄「微分とテイラー展開」へ行く
import type { Sample } from '../samples'
import { BLACK, BLUE, GRAY, GREEN, ORANGE, RED, knob } from './live.ts'

const R = String.raw

export const DERIVATIVE_SAMPLES: Sample[] = [
  {
    label: '劣微分と支持直線（折れ線関数の原点）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 3, xy: [-3, 3, -2, 3.4] },
    items: [
      knob('s', 0.5, -2, 3, 0.05),
      { latex: R`f\left(x\right)=\max\left(2x,-x\right)`, options: { color: BLUE } },
      { latex: R`y=s\,x`, options: { color: RED } },
      { latex: R`s\in\partial f\left(0\right)`, options: { color: RED } },
      { latex: R`\partial f\left(0\right)=\left[D_{-}f\left(0\right),D_{+}f\left(0\right)\right]`, options: { color: GRAY } },
      { latex: R`\left(0,0\right)`, options: { color: BLACK } },
    ],
  },
  {
    label: '劣微分と支持平面（|x| + |y| の原点）',
    openFolder: true,
    play: 'p',
    view: { dims: 3, half: 3 },
    items: [
      knob('p', 0.6, -1.6, 1.6, 0.05),
      knob('q', 0.3, -1.6, 1.6, 0.05),
      { latex: R`f\left(x,y\right)=\left|x\right|+\left|y\right|`, options: { color: BLUE, opacity: 0.55 } },
      { latex: R`\partial f\left(0,0\right)`, options: { color: RED, fieldExprs: { 'view.slope': 'p', 'view.slope2': 'q' }, view: { slope: 0.6, slope2: 0.3 } } },
      { latex: R`\left(p,q\right)\in\partial f\left(0,0\right)`, options: { color: GRAY } },
    ],
  },
  {
    label: '行列の3乗のフレシェ微分（X³ の微分と 3X²H の比較）',
    flat: true,
    openFolder: true,
    play: 'h',
    view: { dims: 3, half: 6, xy: [-3, 8, -1.5, 7] },
    items: [
      knob('h', 1.6, 0.02, 1.6, 0.02),
      { latex: R`X=\begin{pmatrix}1&1\\0&1\end{pmatrix}`, options: { visible: false } },
      { latex: R`H=\begin{pmatrix}0&0\\1&0\end{pmatrix}`, options: { visible: false } },
      { latex: R`f\left(X\right)=X^3`, options: { visible: false } },
      { latex: R`3X^2H`, options: { color: GRAY } },
      { latex: R`Df\left(X\right)\left[H\right]`, options: { color: GREEN } },
      { latex: R`\frac{f\left(X+hH\right)-f\left(X\right)}{h}`, options: { color: BLUE } },
      { latex: R`Df\left(X\right)\left[H\right]=X^2H+XHX+HX^2`, options: { color: GREEN } },
    ],
  },
  {
    label: '平面の写像の微分（ヤコビ行列による1次近似）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 4, xy: [-4.2, 4.8, -2.8, 3.6] },
    items: [
      knob('n', 1, 1, 20, 0.5),
      { latex: R`F\left(x,y\right)=\left(x^2-y,xy\right)`, options: { visible: false } },
      { latex: R`p=\left(1,1\right)`, options: { visible: false } },
      { latex: R`L=DF\left(p\right)`, options: { visible: false } },
      { latex: R`\left\{L\left(u,v\right)\mid-1\le u\le1,-1\le v\le1\right\}`, options: { color: ORANGE, opacity: 0.35 } },
      { latex: R`\left\{\frac{F\left(p+\frac1n\left(\frac k2,t\right)\right)-F\left(p\right)}{\frac1n}\mid k\in\{-2,\ldots,2\},-1\le t\le1\right\}`, options: { color: BLUE } },
      { latex: R`\left\{\frac{F\left(p+\frac1n\left(t,\frac k2\right)\right)-F\left(p\right)}{\frac1n}\mid k\in\{-2,\ldots,2\},-1\le t\le1\right\}`, options: { color: BLUE } },
      { latex: R`\lim_{\mathbf h\to\mathbf 0}\frac{\left\|F\left(p+\mathbf h\right)-F\left(p\right)-L\mathbf h\right\|}{\left\|\mathbf h\right\|}=0`, options: { color: GRAY } },
    ],
  },
  {
    label: '微分積分学の基本定理（微分と積分を作用素として定義）',
    flat: true,
    openFolder: true,
    play: 'h',
    view: { dims: 3, half: 5, xy: [-6, 6, -2.4, 2.4] },
    items: [
      knob('h', 2, 0.02, 2, 0.02),
      { latex: R`L\left(f\right)\left(x\right)=\lim_{k\to0}\frac{f\left(x+k\right)-f\left(x\right)}{k}`, options: { visible: false } },
      { latex: R`J\left(f\right)\left(x\right)=\int_{0}^{x}f\left(t\right)dt`, options: { visible: false } },
      { latex: R`p\left(x\right)=\sin x`, options: { color: BLUE } },
      { latex: R`y=L\left(p\right)\left(x\right)`, options: { color: GRAY } },
      { latex: R`y=\frac{p\left(x+h\right)-p\left(x\right)}{h}`, options: { color: ORANGE } },
      { latex: R`L\left(J\left(p\right)\right)\left(x\right)=p\left(x\right)`, options: { color: GREEN } },
      { latex: R`J\left(L\left(p\right)\right)\left(x\right)=p\left(x\right)-p\left(0\right)`, options: { color: GREEN } },
    ],
  },
  // 2 変数の関数の汎関数（文書 41 の CG9）
  {
    label: '変分法とディリクレエネルギーの最小化',
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 1.3, xy: [-0.3, 1.3, -0.3, 1.3] },
    items: [
      knob('s', 0.8, -1, 1, 0.1),
      { latex: R`u\left(x,y\right)=x^2-y^2+s\sin\left(\pi x\right)\sin\left(\pi y\right)`, options: { visible: false } },
      { latex: R`z=u\left(x,y\right)\left\{0\le x\le1,0\le y\le1\right\}`, options: { color: BLUE, heightColor: 'signed' } },
      { latex: R`J\left(u\right)=\iint_{\left[0,1\right]\times\left[0,1\right]}\left|\nabla u\right|^2\,dA`, options: { visible: false } },
      { latex: R`\frac{\delta J}{\delta u}=0`, options: { color: RED } },
      { latex: R`\frac{\delta J}{\delta u}=-2\Delta u`, options: { color: GRAY } },
      // 値が分数になると高さが変わるので、最後（ほかの行が動かないように）
      { latex: R`\iint_{\left[0,1\right]\times\left[0,1\right]}\left|\nabla u\right|^2\,dA`, options: { color: BLUE } },
    ],
  },
]
