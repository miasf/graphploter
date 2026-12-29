// 多値・t ノルム・随伴・α 切断・関係の合成・確率の区間のサンプル（文書 32 の BA7）。欄の題名ごとに書くと、その欄の終わりに足される
import { BLUE, GRAY, GREEN, ORANGE, PURPLE, RED, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: 't ノルム（0 と 1 の間の論理積）',
      openFolder: true,
      view: { dims: 3, half: 1.05, xy: [-0.15, 1.15, -0.15, 1.15] },
      items: [
        knob('a', 0, 0, 1, 0.05),
        { latex: R`T\left(x,y\right)=\max\left(0,\left(1-a\right)\left(x+y-1\right)+axy\right)`, options: hidden },
        { latex: R`z=T\left(x,y\right)`, options: { color: BLUE, view: { tnorm: true } } },
        { latex: R`T\left(\frac12,\frac12\right)`, options: hidden },
      ],
    },
    {
      label: 't ノルムの残余（多値論理の含意）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1, xy: [-0.25, 1.35, -0.2, 1.2] },
      items: [
        knob('a', 0.8, 0, 1, 0.05),
        knob('c', 0.3, 0, 1, 0.05),
        { latex: R`T\left(x,y\right)=\max\left(0,x+y-1\right)`, options: hidden },
        { latex: R`y=T\left(a,x\right),\ 0\le x\le1`, options: { color: BLUE } },
        { latex: R`y=c,\ 0\le x\le1`, options: { color: GRAY } },
        { latex: R`\left(a\Rightarrow_Tc,T\left(a,a\Rightarrow_Tc\right)\right)`, options: { color: RED } },
        { latex: R`\left(a\Rightarrow_Tc,0\right)`, options: { color: RED } },
        { latex: R`a\Rightarrow_Tc`, options: hidden },
        { latex: R`\forall a,b,c\in\left\{0,\frac14,\frac12,\frac34,1\right\}\left(T\left(a,b\right)\le c\Leftrightarrow b\le\left(a\Rightarrow_Tc\right)\right)` },
      ],
    },
    {
      label: 'ファジィ集合の α カット（帰属度による切断）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2.2, xy: [-2.4, 2.4, -0.6, 1.5] },
      items: [
        knob('h', 0.5, 0.05, 1, 0.05),
        { latex: R`\mu\left(x\right)=\max\left(0,1-\frac{\left|x\right|}2\right)`, options: { color: BLUE } },
        { latex: R`y=h`, options: { color: GRAY } },
        { latex: R`C=\left\{x\mid\mu\left(x\right)\ge h\right\}`, options: { color: RED } },
        { latex: R`\left(-2+2h,h\right)`, options: { color: RED } },
        { latex: R`\left(2-2h,h\right)`, options: { color: RED } },
      ],
    },
    {
      label: 'ファジィ関係の max–min 合成',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4.6, xy: [-1.6, 8.4, -7.4, 2] },
      items: [
        knob('s', 0.9, 0, 1, 0.05),
        { latex: R`R=\begin{pmatrix}0.4&s&0.3\\0.7&0.2&0.6\end{pmatrix}`, options: hidden },
        { latex: R`S=\begin{pmatrix}0.6&0.3\\0.5&0.8\\0.9&0.4\end{pmatrix}`, options: hidden },
        { latex: R`Q=R\circ_{\max,\min}S`, options: { color: PURPLE } },
      ],
    },
    {
      label: 'フレシェの不等式（積事象の確率の範囲）',
      openFolder: true,
      view: { dims: 3, half: 1.05, xy: [-0.15, 1.15, -0.15, 1.15] },
      items: [
        knob('p', 0.8, 0, 1, 0.05),
        knob('q', 0.5, 0, 1, 0.05),
        { latex: R`z=\min\left(x,y\right),\ 0\le x\le1,\ 0\le y\le1`, options: { color: ORANGE, opacity: 0.22 } },
        { latex: R`z=xy,\ 0\le x\le1,\ 0\le y\le1`, options: { color: GREEN, opacity: 0.35 } },
        { latex: R`z=\max\left(0,x+y-1\right),\ 0\le x\le1,\ 0\le y\le1`, options: { color: BLUE } },
        { latex: R`\left(p,q,\left(1-t\right)\max\left(0,p+q-1\right)+t\min\left(p,q\right)\right)`, options: { color: RED, ranges: { t: ['0', '1'] } } },
        { latex: R`\left(p,q,\max\left(0,p+q-1\right)\right)`, options: { color: RED } },
        { latex: R`\left(p,q,pq\right)`, options: { color: GREEN } },
        { latex: R`\left(p,q,\min\left(p,q\right)\right)`, options: { color: RED } },
        { latex: R`\left[\max\left(0,p+q-1\right),\min\left(p,q\right)\right]`, options: hidden },
      ],
    },
  ],
}
