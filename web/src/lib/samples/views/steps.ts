// 反復の歩み・関数の列のサンプル（文書 25 の FV4）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '数値計算と信号': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  数値計算と信号: [
    {
      label: '細長い谷の勾配降下と慣性つき — 歩幅 h = 0.18 では谷を横切ってジグザグに下りる。h が 0.2 を超えると発散する（h のスライダーと、f の式を自分のものに替えて試せる）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -2.5, 2.5] },
      items: [
        { latex: String.raw`f(x,y)=\frac{x^2+10y^2}{2}`, options: { visible: false } },
        { latex: 'h=0.18', param: 'h', options: { slider: { min: 0.01, max: 0.25, step: 0.01, complex: false, stack: false } } },
        { latex: String.raw`\operatorname{descent}\left(f,\left(4,1\right),h,20\right)`, options: { color: '#c74440', view: { momentum: true, beta: 0.5 } } },
      ],
    },
    {
      label: '着かないニュートン法 — x³ − 5x の根を 1 から探すと、1 と −1 を行き来し続ける（初めの点をつかんで動かすと、根に着く）',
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
      label: '2 つの曲線の交点へ跳ぶ歩み（2 変数のニュートン法）— (2, 1.2) から 5 歩ほどで円と双曲線の交点に着く。F に自分の連立方程式を入れてもよい',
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
      label: '固有方向へ向く歩み — 行列で写しては長さを 1 に戻すと、いちばん大きい固有値の向き（灰色の線）へ寄っていく',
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
      label: 'エノン写像の歩み — 初めの点から先が、折り重なった曲線の上を飛び回る（収束も周期も発散も見つからない）',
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
      label: '直線を当てはめる学習の歩み — 3 点 (1, 1), (2, 3), (3, 4) とのずれの 2 乗の和 L(a, b) を下りて、傾き a と切片 b の決まる所（横が a、縦が b）へ着く',
      flat: true,
      view: { dims: 3, half: 3, xy: [-1, 3, -2, 2] },
      items: [
        { latex: String.raw`L(a,b)=\left(a+b-1\right)^2+\left(2a+b-3\right)^2+\left(3a+b-4\right)^2`, options: { visible: false } },
        { latex: String.raw`\operatorname{descent}\left(L,\left(0,0\right),0.03,200\right)`, options: { color: '#388c46', view: { numbers: false } } },
      ],
    },
  ],
  常微分方程式: [
    {
      label: 'y′ = y の解を、まちがった曲線 y = 1 から作る — 積分しては入れ直すたびに、灰色の eˣ に重なる範囲が広がる（▶ で段を進める。右辺を自分の式に替えてよい）',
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
      label: '半分に縮めた山を足し続ける曲線 — 段を進めるほど細かくなる。a = 0.5 で切れ目なくぎざぎざ、a = 0.25 ではちょうど放物線になる',
      flat: true,
      view: { dims: 3, half: 0.8, xy: [-0.3, 1.3, -0.3, 1] },
      items: [
        { latex: 'a=0.5', param: 'a', options: { slider: { min: 0, max: 0.8, step: 0.01, complex: false, stack: false } } },
        { latex: String.raw`F_0\left(x\right)=0`, options: { visible: false } },
        { latex: String.raw`F_{n+1}\left(x\right)=\left|x-\operatorname{round}(x)\right|+aF_n\left(2x\right)`, options: { color: '#6042a6', view: { stages: 10 } } },
      ],
    },
  ],
  測度とルベーグ積分: [
    {
      label: '四角い箱が鐘の形になるまで — 幅 1 の窓の中で平均をとるたびに、角が取れて広がる。下のグラフで、段ごとの動きが小さくなる',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-2.2, 2.2, -0.5, 1.3] },
      items: [
        { latex: String.raw`F_0\left(x\right)=\mathbf{1}_{[-\frac12,\frac12]}(x)`, options: { visible: false } },
        { latex: String.raw`F_{n+1}\left(x\right)=\int_{x-\frac12}^{x+\frac12}F_n\left(s\right)ds`, options: { color: '#2d70b3', view: { stages: 6 } } },
        { latex: String.raw`y=\sqrt{\frac{6}{7\pi}}e^{-\frac{6x^2}{7}}`, options: { color: '#888888' } },
      ],
    },
  ],
}
