// 微分形式の図のサンプル（文書 39 の WF5）: 矢印が横切る線の本数・小さい四角の縁の打ち消し・4 次元の箱の 8 つの面。
// どれも形式の行そのものの図（⚙「見せ方」）で、絵のために書いた式の行は無い
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const PURPLE = '#6042a6'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

export const SAMPLES: ViewSamples = {
  積分定理: [
    {
      label: '矢印は何本の線を横切る？ — 矢先をつかんで動かすと、横切った本数が値になる。k を 1 にすると、ばらばらの線がひと続きに並ぶ',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4.2, 4.2, -2.8, 2.8] },
      items: [
        { latex: 'k=0', param: 'k', options: slider(-1, 1, 0.1) },
        { latex: R`\omega=ky\,dx+x\,dy`, options: { color: BLUE, view: { formpic: 'lines', fp0: 2, fp1: -1, fv0: 0.5, fv1: 2 } } },
        { latex: R`d\omega`, options: { visible: false } },
      ],
    },
    {
      label: 'となりどうしの縁は、くっつけると消える — ▶ で小さい四角を寄せると、中の辺は打ち消し合い、外の縁だけが残る。a で上の辺を傾けても同じ',
      flat: true,
      view: { dims: 3, half: 4, xy: [-0.6, 6.8, -1.4, 3.4] },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(-0.4, 1, 0.1) },
        { latex: R`\omega=x\,dy-y\,dx`, options: { visible: false } },
        { latex: R`M=\left\{\left(x,y\right)\mid0\le x\le2,0\le y\le1+ax\right\}`, options: { visible: false } },
        { latex: R`\oint_{\partial M}\omega=\int_Md\omega`, options: { color: PURPLE } },
      ],
    },
    {
      label: '描けない 4 次元の箱の縁を、8 枚のカードで見る — ▶ で面を 1 枚ずつ足すと、合計が中の積分と同じになる。c を動かすと、右上のカードの色が変わる',
      flat: true,
      view: { dims: 3, half: 8, xy: [-8.4, 8.4, -5.4, 5.4] },
      items: [
        { latex: 'c=0.5', param: 'c', options: slider(-1, 1, 0.1) },
        { latex: R`\omega=x_1\,dx_2\wedge dx_3\wedge dx_4+cx_4\,dx_1\wedge dx_2\wedge dx_3`, options: { visible: false } },
        { latex: R`\int_{\partial\left[0,1\right]^4}\omega=\int_{\left[0,1\right]^4}d\omega` },
      ],
    },
  ],
}
