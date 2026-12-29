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
      label: 'ケーリー・ハミルトンの定理（3 次の対称行列）',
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
      label: 'ベイカー・キャンベル・ハウスドルフの公式',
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
      label: 'マグヌス展開（回転軸が動く線形微分方程式）',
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
      label: 'B 級数と根付き木（y′ = y² の解の展開）',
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
      label: 'ホッジ分解（トーラス上のベクトル場）',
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
