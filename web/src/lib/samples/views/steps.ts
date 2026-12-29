// 反復の歩み・関数の列のサンプル（文書 25 の FV4）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '数値計算と信号': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  数値計算と信号: [
    {
      label: '勾配降下法と慣性項をもつ方法の比較',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -2.5, 2.5] },
      items: [
        { latex: String.raw`f(x,y)=\frac{x^2+10y^2}{2}`, options: { visible: false } },
        { latex: 'h=0.18', param: 'h', options: { slider: { min: 0.01, max: 0.25, step: 0.01, complex: false, stack: false } } },
        { latex: String.raw`\operatorname{descent}\left(f,\left(4,1\right),h,20\right)`, options: { color: '#c74440', view: { momentum: true, beta: 0.5 } } },
      ],
    },
    {
      label: 'ニュートン法が収束しない初期値（x³ − 5x）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-4, 4, -5, 5] },
      items: [
        { latex: String.raw`f(x)=x^3-5x`, options: { color: '#888888' } },
        { latex: String.raw`G(x)=x-\frac{f(x)}{f'(x)}`, options: { visible: false } },
        { latex: String.raw`\operatorname{orbit}\left(G,1,12\right)`, options: { color: '#c74440' } },
      ],
    },
  ],
  '連立方程式・不等式': [
    {
      label: '2 変数のニュートン法（円と双曲線の交点）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: String.raw`F(x,y)=\left(x^2+y^2-4,xy-1\right)`, options: { visible: false } },
        { latex: String.raw`x^2+y^2=4`, options: { color: '#888888' } },
        { latex: String.raw`xy=1`, options: { color: '#2d70b3' } },
        { latex: String.raw`\operatorname{orbit}\left(F,\left(2,1.2\right),8\right)`, options: { color: '#c74440', view: { method: 'newton' } } },
      ],
    },
  ],
  'ベクトル・行列': [
    {
      label: 'べき乗法による固有ベクトルの近似',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: String.raw`A=\begin{pmatrix}2&1\\1&2\end{pmatrix}`, options: { visible: false } },
        { latex: String.raw`G(x,y)=\frac{A(x,y)}{\left|A(x,y)\right|}`, options: { visible: false } },
        { latex: String.raw`y=x`, options: { color: '#888888' } },
        { latex: String.raw`\operatorname{orbit}\left(G,\left(1,-0.8\right),12\right)`, options: { color: '#6042a6' } },
      ],
    },
  ],
  数列: [
    {
      label: 'エノン写像の軌道（ストレンジアトラクター）',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-1.5, 1.5, -0.6, 0.6] },
      items: [
        { latex: String.raw`G(x,y)=\left(1-1.4x^2+y,0.3x\right)`, options: { visible: false } },
        { latex: String.raw`\operatorname{orbit}\left(G,\left(0,0\right),3000\right)`, options: { color: '#2d70b3', view: { numbers: false, links: false } } },
      ],
    },
  ],
  '確率・統計・情報': [
    {
      label: '勾配降下法（直線の当てはめの損失関数）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-1, 3, -2, 2] },
      items: [
        { latex: String.raw`L(a,b)=\left(a+b-1\right)^2+\left(2a+b-3\right)^2+\left(3a+b-4\right)^2`, options: { visible: false } },
        { latex: String.raw`\operatorname{descent}\left(L,\left(0,0\right),0.03,200\right)`, options: { color: '#388c46', view: { numbers: false } } },
      ],
    },
    {
      label: '移動平均の反復（矩形関数から正規分布の形へ）',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-2.2, 2.2, -0.5, 1.3] },
      items: [
        { latex: String.raw`F_0\left(x\right)=\mathbf{1}_{[-\frac12,\frac12]}(x)`, options: { visible: false } },
        { latex: String.raw`F_{n+1}\left(x\right)=\int_{x-\frac12}^{x+\frac12}F_n\left(s\right)ds`, options: { color: '#2d70b3', view: { stages: 6 } } },
        { latex: String.raw`y=\sqrt{\frac{6}{7\pi}}e^{-\frac{6x^2}{7}}`, options: { color: '#888888' } },
      ],
    },
  ],
  常微分方程式: [
    {
      label: 'ピカールの逐次近似（指数関数への収束）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-6, 6, -3, 7] },
      items: [
        { latex: String.raw`y=e^x`, options: { color: '#888888' } },
        { latex: String.raw`F_0\left(x\right)=1`, options: { visible: false } },
        { latex: String.raw`F_{n+1}\left(x\right)=1+\int_0^xF_n\left(s\right)ds`, options: { color: '#c74440', view: { stages: 8 } } },
      ],
    },
  ],
  極限: [
    {
      label: '高木関数と放物線（関数の漸化式）',
      flat: true,
      view: { dims: 3, half: 0.8, xy: [-0.3, 1.3, -0.3, 1] },
      items: [
        { latex: 'a=0.5', param: 'a', options: { slider: { min: 0, max: 0.8, step: 0.01, complex: false, stack: false } } },
        { latex: String.raw`F_0\left(x\right)=0`, options: { visible: false } },
        { latex: String.raw`F_{n+1}\left(x\right)=\left|x-\operatorname{round}(x)\right|+aF_n\left(2x\right)`, options: { color: '#6042a6', view: { stages: 10 } } },
      ],
    },
  ],
}
