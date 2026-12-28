// 行列と流れの展開のサンプル（core/src/views/expansion.rs）。1 題に 1 個。どれも、下の「展開」の欄で、元・1 項・足した所まで・差を切り替える
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const RED = '#c74440'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '何乗しても、3 つの行列の足し算に戻る — 対称な行列 S を 3 乗しても 4 乗しても、I と S と S² に数を掛けて足したもの。主軸ごとに、色の違う 3 本の線がつながって矢印の先に届く。a を 1 にすると 2 つの伸びがそろい、掛ける数は 1 通りでなくなるのに、答えの形は変わらない',
      view: { dims: 3, half: 30 },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3, 3, 0.1) },
        { latex: R`S=\begin{pmatrix}2&1&0\\1&2&0\\0&0&a\end{pmatrix}`, options: { visible: false } },
        { latex: R`F\left(X\right)=X^3`, options: { visible: false } },
        { latex: R`F\left(S\right)`, options: { color: BLUE, view: { exp: true, exshow: 'sum', exk: 2 } } },
        { latex: R`S^3=\operatorname{tr}\left(S\right)S^2-\frac{\operatorname{tr}\left(S\right)^2-\operatorname{tr}\left(S^2\right)}{2}S+\det\left(S\right)I` },
        { latex: R`Q^{\mathsf T}Q=I` },
        { latex: R`F\left(QSQ^{\mathsf T}\right)=QF\left(S\right)Q^{\mathsf T}` },
      ],
    },
    {
      label: '順番のずれを、指数の中に書きためる — 2 つの動きを続けてすると、逆の順とは別の所に着く。そのずれを交換子で 1 次・2 次・3 次と指数の中に足していくと、近似の道の終わりが本当の終わりに寄っていく。黒い点をつまんでも動く',
      flat: true,
      view: { dims: 3, half: 2, xy: [-1.9, 2.3, -0.9, 2.3] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0.1, 1.5, 0.05) },
        { latex: R`A=\begin{pmatrix}0&-1\\1&0\end{pmatrix}`, options: { visible: false } },
        { latex: R`B=\begin{pmatrix}\frac12&0\\0&-\frac12\end{pmatrix}`, options: { visible: false } },
        { latex: R`e^{kA}e^{kB}`, options: { color: GREEN, view: { exp: true, exshow: 'sum', exk: 2 } } },
        { latex: R`\lim_{t\to0}\frac{e^{tA}e^{tB}-e^{tB}e^{tA}}{t^2}=\left[A,B\right]` },
        { latex: R`\lim_{t\to0}\frac{e^{tA}e^{tB}-e^{t\left(A+B\right)}}{t^2}=\frac12\left[A,B\right]` },
      ],
    },
    {
      label: '回る向きが動いていく回転 — 回す軸が時間で傾いていくと、角度をただ足しただけでは着く所がずれる。指数の中で足せば、途中で止めてもいつも回転のまま。⚙ で「直接足す」に替えると、点が球の外へはみ出す',
      view: { dims: 3, half: 1.7 },
      items: [
        { latex: 'k=2', param: 'k', options: slider(0, 3, 0.1) },
        { latex: R`A\left(t\right)=\begin{pmatrix}0&-1&0\\1&0&-kt\\0&kt&0\end{pmatrix}`, options: { visible: false } },
        { latex: R`U'=A\left(t\right)U,U\left(0\right)=I`, options: { color: PURPLE, view: { exp: true, exshow: 'sum', exk: 2, exlen: 1.5, expx: 1, expy: 0, expz: 0 } } },
        { latex: 'x^2+y^2+z^2=1', options: { color: '#888888', opacity: 0.12 } },
      ],
    },
  ],
  '常微分方程式': [
    {
      label: '解の級数は、木の数だけ項がある — y の変わり方が y の 2 乗のとき、解の級数の項は、根のある木 1 本ずつに分かれる。棒を右へ動かすと木が 1 本ずつ増え、同じ点の数の木がそろった所で、曲線が一段ぴったりになる',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-1, 1, -0.2, 3] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0.2, 1.4, 0.05) },
        { latex: R`y'=y^2,y\left(0\right)=a`, options: { color: BLUE, view: { exp: true, exshow: 'sum', exk: 4, exlen: 0.6 } } },
        { latex: R`A=\begin{pmatrix}0&0&0&0\\\frac12&0&0&0\\0&\frac12&0&0\\0&0&1&0\end{pmatrix}`, options: { visible: false } },
        { latex: R`b=\left(\frac16,\frac13,\frac13,\frac16\right)`, options: { visible: false } },
        { latex: R`\operatorname{rkorder}\left(A,b\right)` },
      ],
    },
  ],
  '流れの絵': [
    {
      label: 'どの流れも、3 つの流れの足し算 — 右の端が左につながり、上の端が下につながる正方形の上の流れを、わき出すだけの流れ・回るだけの流れ・どこも同じ向きの流れに分ける。3 つ目は、わき出しも回りも 0 なので、その 2 つを測っても見つからない。つながった面の穴 2 つの分だけ残る',
      flat: true,
      view: { dims: 3, half: 4, xy: [-0.8, 7.1, -0.6, 6.9] },
      items: [
        { latex: 'c=2', param: 'c', options: slider(-3, 3, 0.1) },
        { latex: R`F\left(x,y\right)=\left(c+\cos x+\sin y,\cos x-1\right)`, options: { color: RED, view: { exp: true, exshow: 'term', exk: 1 } } },
        { latex: R`\operatorname{div}F=-\sin x` },
        { latex: R`K=\left[\left(1,2,4\right),\left(2,5,4\right),\left(2,3,5\right),\left(3,6,5\right),\left(3,1,6\right),\left(1,4,6\right)\right]`, options: { visible: false } },
        { latex: R`12-\operatorname{rank}\left(\operatorname{incidence}\left(K,1\right)\right)-\operatorname{rank}\left(\operatorname{incidence}\left(K,2\right)\right)=1` },
      ],
    },
  ],
}
