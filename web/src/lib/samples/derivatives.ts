// 微分の種類（文書 41 の CG2）のサンプル。旧い欄「極限」の終わりに入り、placement.ts で新しい欄「微分とテイラー展開」へ行く
import type { Sample } from '../samples'
import { BLACK, BLUE, GRAY, GREEN, ORANGE, RED, knob } from './live.ts'

const R = String.raw

export const DERIVATIVE_SAMPLES: Sample[] = [
  {
    label: 'とがった点を、下から支える直線は何本ある？ — 傾き s の直線が折れ線を突き抜けなければ「真」。支えられる傾きの全部が、劣微分 [−1, 2]（s を ▶）',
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
    label: '四角い谷の底を、1 枚の板で支える — 板の縁の点をつかんで傾ける。どちらの向きの傾きも −1 から 1 までなら谷の下に収まり、越えると谷を突き抜ける（p と q を動かす）',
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
    label: 'X³ の微分は 3X²H にならない — X が行列だと、掛ける順が残って X²H + XHX + HX²。h を 0 に近づけると、青い矢印（差の商）は緑に重なり、灰色の 3X²H には重ならない（h を ▶）',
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
    label: '曲がった写像も、拡大すればただの行列 — 点 p のまわりの小さな格子を写して n 倍に拡大すると、青い網が橙の平行四辺形（1 次の写像 DF(p)）にぴったり重なっていく（n を ▶）',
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
    label: '微分も積分も、自分で決めてみる — L は「差を h で割って h → 0」、J は「0 から x まで足す」。この 2 行だけで、L が J を打ち消すことが確かめられる（h を ▶ で小さく）',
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
    label: '張った膜は、いちばんむだの無い形で落ち着く — ふくらみ s を付けると、傾きの 2 乗を集めた J が増える。J がいちばん小さい s = 0 でだけ、δJ/δu が 0 になる（s を ▶）',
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
