// 微分形式のサンプル（文書 39 の WF0〜WF4）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 引き戻しで出る面積の倍率・ベクトルを入れた値・自分で決めた演算・流れに沿った変化・計量で変わる勾配・星・縁の片ごとの寄与（円環・4 次元の箱・同じ縁の 2 枚の面）を、1 つずつ。どれも点をつかむかスライダーで動く
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const BLACK = '#222222'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

/** 図を、ほかの行の式で描いてあるサンプルの行（文書 39 の WF5 の図を重ねない） */
const DRAWN = { view: { formpic: 'none' } }

export const SAMPLES: ViewSamples = {
  積分定理: [
    {
      label: '引き戻すと、面積の倍率が出る — 青い小さな四角を写すと赤い四角。黒い点 (a, b) をつかんで原点から離すと、赤だけが大きくなる',
      flat: true,
      view: { dims: 3, half: 5, xy: [-4.5, 6.5, -2.2, 5.2] },
      items: [
        { latex: 'a=1.2', param: 'a', options: slider(-2, 2, 0.1) },
        { latex: 'b=0.6', param: 'b', options: slider(0, 1.4, 0.1) },
        { latex: 'h=0.5', param: 'h', options: slider(0.1, 1, 0.05) },
        { latex: R`F\left(x,y\right)=\left(x^2-y^2,2xy\right)`, options: { visible: false } },
        { latex: R`F^{\ast}\left(dx\wedge dy\right)=4\left(x^2+y^2\right)\,dx\wedge dy` },
        { latex: R`\left(F^{\ast}\left(dx\wedge dy\right)\right)_{\left(a,b\right)}\left(\left(h,0\right),\left(0,h\right)\right)`, options: DRAWN },
        { latex: R`\left(a+hu,b+hv\right)\left\{0\le u\le1,0\le v\le1\right\}`, options: { color: BLUE, opacity: 0.6 } },
        { latex: R`\left(\left(a+hu\right)^2-\left(b+hv\right)^2,2\left(a+hu\right)\left(b+hv\right)\right)\left\{0\le u\le1,0\le v\le1\right\}`, options: { color: RED, opacity: 0.6 } },
        { latex: R`\left(a,b\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: '2 本のベクトルを入れると、面積に符号が付く — 赤と青の矢先をつかんで動かす。青が赤の左から右へ回ると、値の符号が変わる',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -2.8, 2.8] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3, 3, 0.1) },
        { latex: 'b=0.5', param: 'b', options: slider(-2.4, 2.4, 0.1) },
        { latex: 'm=0.5', param: 'm', options: slider(-3, 3, 0.1) },
        { latex: 'n=1.5', param: 'n', options: slider(-2.4, 2.4, 0.1) },
        { latex: R`\left(dx\wedge dy\right)\left(\left(a,b\right),\left(m,n\right)\right)`, options: DRAWN },
        { latex: R`\left(dx\wedge dy\right)\left(\left(m,n\right),\left(a,b\right)\right)`, options: DRAWN },
        { latex: R`\left(as+mt,bs+nt\right)\left\{0\le s\le1,0\le t\le1\right\}`, options: { color: PURPLE, opacity: 0.35 } },
        { latex: R`\left(as,bs\right)\left\{0\le s\le1\right\}`, options: { color: RED, lineWidth: 4 } },
        { latex: R`\left(ms,ns\right)\left\{0\le s\le1\right\}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`\left(a,b\right)`, options: { color: RED } },
        { latex: R`\left(m,n\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: '流れに乗せた四角は、いつ広がる？ — ▶ で青い四角が赤まで流される。k を −1 にすると、細長くなっても面積は変わらない',
      flat: true,
      play: 's',
      view: { dims: 3, half: 4, xy: [-1.6, 5.6, -0.8, 4] },
      items: [
        { latex: 's=0.6', param: 's', options: slider(0, 1.2, 0.02) },
        { latex: 'k=-0.5', param: 'k', options: slider(-1, 1, 0.1) },
        { latex: R`X\left(x,y\right)=\left(x,ky\right)`, options: { color: PURPLE, opacity: 0.45 } },
        { latex: R`F\left(x,y\right)=\left(xe^s,ye^{ks}\right)`, options: { visible: false } },
        { latex: R`\mathcal{L}_X\left(dx\wedge dy\right)` },
        { latex: R`F^{\ast}\left(dx\wedge dy\right)`, options: DRAWN },
        { latex: R`\left(0.4+0.8u,0.4+0.8v\right)\left\{0\le u\le1,0\le v\le1\right\}`, options: { color: BLUE, opacity: 0.6 } },
        { latex: R`\left(\left(0.4+0.8u\right)e^s,\left(0.4+0.8v\right)e^{ks}\right)\left\{0\le u\le1,0\le v\le1\right\}`, options: { color: RED, opacity: 0.6 } },
      ],
    },
    {
      label: '長さの測り方を変えると、いちばん急な向きも変わる — b を動かすと緑の「等距離の輪」がゆがみ、赤い矢印が等高線に直角でなくなる',
      flat: true,
      play: 'b',
      view: { dims: 3, half: 4, xy: [-4.2, 4.2, -2.8, 2.8] },
      items: [
        { latex: 'b=0.5', param: 'b', options: slider(-0.8, 0.8, 0.05) },
        { latex: 'p=1.5', param: 'p', options: slider(-3, 3, 0.1) },
        { latex: 'q=0.8', param: 'q', options: slider(-2, 2, 0.1) },
        { latex: R`f\left(x,y\right)=\frac{x^2}{4}+\frac{y^2}{2}`, options: { visible: false } },
        { latex: R`g=dx^2+2b\,dx\,dy+dy^2`, options: DRAWN },
        { latex: R`V=\left(df\right)^{\sharp}`, options: { color: PURPLE, opacity: 0.4 } },
        { latex: R`\frac{x^2}{4}+\frac{y^2}{2}=\frac{p^2}{4}+\frac{q^2}{2}`, options: { color: BLUE } },
        { latex: R`\left(x-p\right)^2+2b\left(x-p\right)\left(y-q\right)+\left(y-q\right)^2=0.5`, options: { color: GREEN } },
        { latex: R`\left(p+u\frac{\frac{p}{2}-bq}{1-b^2},q+u\frac{q-\frac{bp}{2}}{1-b^2}\right)\left\{0\le u\le1\right\}`, options: { color: RED, lineWidth: 4 } },
        { latex: R`\left(p,q\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: '星 ⋆ は、矢印を「直角な面」に替える — ▶ で矢印を回すと、面も直角のまま付いてくる。h で矢印を伸ばすと、円板の面積も同じだけ増える',
      play: 'm',
      view: { dims: 3, half: 2 },
      items: [
        { latex: 'm=0.6', param: 'm', options: slider(0, 6.28, 0.04) },
        { latex: 'h=1.8', param: 'h', options: slider(0.2, 2.4, 0.1) },
        { latex: R`\alpha=0.8h\cos m\,dx+0.8h\sin m\,dy+0.6h\,dz`, options: { visible: false } },
        { latex: R`g=dx^2+dy^2+dz^2`, options: { visible: false } },
        { latex: R`\star\alpha` },
        { latex: R`\left\lVert\alpha\right\rVert` },
        { latex: R`\left(0.8hu\cos m,0.8hu\sin m,0.6hu\right)\left\{0\le u\le1\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: R`\left(\sqrt{\frac{h}{\pi}}u\left(0.6\cos m\cos v-\sin m\sin v\right),\sqrt{\frac{h}{\pi}}u\left(0.6\sin m\cos v+\cos m\sin v\right),-0.8\sqrt{\frac{h}{\pi}}u\cos v\right)\left\{0\le u\le1,0\le v\le2\pi\right\}`, options: { color: BLUE, opacity: 0.6, grid: { enabled: false, x: 1, y: 1, z: 0, u: 24, v: 12, w: 3, width: 1 } } },
      ],
    },
    {
      label: '穴のあいた円板には、縁が 2 本ある — a を動かすと、赤い内の縁の分だけが変わり、縁の合計と中の合計はいつも同じ。a を 0 にすると、内の縁は消える',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0, 1.8, 0.1) },
        { latex: R`\omega=x\,dy`, options: { visible: false } },
        { latex: R`M=\left\{\left(x,y\right)\mid a^2\le x^2+y^2\le4\right\}`, options: { visible: false } },
        { latex: R`\oint_{\partial M}\omega=\int_Md\omega`, options: DRAWN },
        { latex: R`\left(u\cos v,u\sin v\right)\left\{a\le u\le2,0\le v\le2\pi\right\}`, options: { color: BLUE, opacity: 0.35, grid: { enabled: false, x: 1, y: 1, z: 0, u: 1, v: 1, w: 1, width: 1 } } },
        { latex: R`\left(2\cos t,2\sin t\right)`, options: { color: GREEN, lineWidth: 5 } },
        { latex: R`\left(a\cos t,a\sin t\right)`, options: { color: RED, lineWidth: 5 } },
      ],
    },
    {
      label: '4 次元の箱には、立方体の面が 8 つある — s を ▶ で、赤い立方体が 7 つめの面から 8 つめの面へ動く。c を 1 にすると、2 つの面の分が打ち消し合って合計 0',
      flat: false,
      play: 's',
      view: { dims: 3, half: 1.9 },
      items: [
        { latex: 's=0.5', param: 's', options: slider(0, 1, 0.05) },
        { latex: 'c=0.5', param: 'c', options: slider(-1, 2, 0.1) },
        { latex: R`\omega=x_1\,dx_2\wedge dx_3\wedge dx_4+cx_4\,dx_1\wedge dx_2\wedge dx_3`, options: { visible: false } },
        { latex: R`\int_{\partial\left[0,1\right]^4}\omega=\int_{\left[0,1\right]^4}d\omega`, options: DRAWN },
        { latex: R`\partial\left(\partial\left[0,1\right]^4\right)=0` },
        { latex: R`\max\left(\left|x\right|,\left|y\right|,\left|z\right|\right)=0.6+0.8s`, options: { color: RED, opacity: 0.25 } },
        { latex: R`\max\left(\left|x\right|,\left|y\right|,\left|z\right|\right)=1.4`, options: { color: BLUE, opacity: 0.12 } },
        { latex: R`\max\left(\left|x\right|,\left|y\right|,\left|z\right|\right)=0.6`, options: { color: GREEN, opacity: 0.8 } },
      ],
    },
    {
      label: '面をふくらませても、通り抜ける量は縁だけで決まる — h を動かすと青いドームがふくらむが、同じ縁を持つ平らな円板と、いつも同じ値',
      flat: false,
      play: 'h',
      view: { dims: 3, half: 1.8 },
      items: [
        { latex: 'h=1', param: 'h', options: slider(-1.5, 1.5, 0.1) },
        { latex: R`\omega=x\,dy+z^2\,dx`, options: { visible: false } },
        { latex: R`S=\left\{\left(x,y,z\right)\mid z=h\left(1-x^2-y^2\right),x^2+y^2\le1\right\}`, options: { color: BLUE, opacity: 0.5 } },
        { latex: R`T=\left\{\left(x,y,z\right)\mid z=0,x^2+y^2\le1\right\}`, options: { color: GREEN, opacity: 0.5 } },
        { latex: R`\int_{\partial S}\omega=\int_Sd\omega`, options: DRAWN },
        { latex: R`\int_{\partial S}\omega=\int_Td\omega`, options: DRAWN },
        { latex: R`\partial\left(S-T\right)=0` },
        { latex: R`\left(\cos t,\sin t,0\right)`, options: { color: RED, lineWidth: 4 } },
      ],
    },
  ],
  '関数や集合を渡す定義': [
    {
      label: '自分で決めた「渦の強さ」K — 矢印の場の 2 つの成分を渡すと、回る強さが返る。k を −1 にすると渦が消え、縁をひと回りした和も 0 になる',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(-1, 2, 0.1) },
        { latex: R`K\left(P,Q\right)\left(x,y\right)=\frac{\partial Q}{\partial x}-\frac{\partial P}{\partial y}`, options: { visible: false } },
        { latex: R`P\left(x,y\right)=-y`, options: { visible: false } },
        { latex: R`Q\left(x,y\right)=kx`, options: { visible: false } },
        { latex: R`A=P\,dx+Q\,dy`, options: { color: PURPLE, opacity: 0.8 } },
        { latex: R`D=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`K\left(P,Q\right)\left(0,0\right)` },
        { latex: R`\oint_{\partial D}A`, options: { color: GREEN } },
        { latex: R`dA=K\left(P,Q\right)\left(x,y\right)\,dx\wedge dy` },
      ],
    },
  ],
}
