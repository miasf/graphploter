// 微分形式のサンプル（文書 39 の WF0〜WF2b）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 引き戻しで出る面積の倍率・ベクトルを入れた値・自分で決めた演算を、1 つずつ。どれも点をつかむかスライダーで動く
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const BLACK = '#222222'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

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
        { latex: R`\left(a+hu,b+hv\right)\left\{0\le u\le1,0\le v\le1\right\}`, options: { color: BLUE, opacity: 0.6 } },
        { latex: R`\left(\left(a+hu\right)^2-\left(b+hv\right)^2,2\left(a+hu\right)\left(b+hv\right)\right)\left\{0\le u\le1,0\le v\le1\right\}`, options: { color: RED, opacity: 0.6 } },
        { latex: R`\left(a,b\right)`, options: { color: BLACK } },
        { latex: R`F^{\ast}\left(dx\wedge dy\right)`, options: { visible: false } },
        { latex: R`\left(F^{\ast}\left(dx\wedge dy\right)\right)_{\left(a,b\right)}\left(\left(h,0\right),\left(0,h\right)\right)`, options: { visible: false } },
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
        { latex: R`\left(as+mt,bs+nt\right)\left\{0\le s\le1,0\le t\le1\right\}`, options: { color: PURPLE, opacity: 0.35 } },
        { latex: R`\left(as,bs\right)\left\{0\le s\le1\right\}`, options: { color: RED, lineWidth: 4 } },
        { latex: R`\left(ms,ns\right)\left\{0\le s\le1\right\}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`\left(a,b\right)`, options: { color: RED } },
        { latex: R`\left(m,n\right)`, options: { color: BLUE } },
        { latex: R`\left(dx\wedge dy\right)\left(\left(a,b\right),\left(m,n\right)\right)`, options: { visible: false } },
        { latex: R`\left(dx\wedge dy\right)\left(\left(m,n\right),\left(a,b\right)\right)`, options: { visible: false } },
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
        { latex: R`K\left(P,Q\right)\left(0,0\right)`, options: { visible: false } },
        { latex: R`dA=K\left(P,Q\right)\left(x,y\right)\,dx\wedge dy` },
        { latex: R`\oint_{\partial D}A`, options: { visible: false, color: GREEN } },
      ],
    },
  ],
}
