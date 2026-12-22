// 畳み込みとスペクトルのサンプル（文書 25 の FV8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '数値計算と信号': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  数値計算と信号: [
    {
      label: '遅れて追いかける応答 — 2 回のパルス f を、一度にもらった刺激が時定数 r で薄れる系 k に入れた出力は f ∗ k（▶ で裏返した k が動き、塗った面積が出力の高さ。r を大きくすると、なまって尾が残る）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 11, -0.4, 1.6] },
      items: [
        { latex: String.raw`f(x)=\mathbf{1}_{\left[0,2\right]}(x)+\mathbf{1}_{\left[4,5\right]}(x)`, options: { visible: false } },
        { latex: 'r=0.8', param: 'r', options: { slider: { min: 0.1, max: 3, step: 0.1, complex: false, stack: false } } },
        { latex: String.raw`k(x)=\frac{1}{r}e^{-\frac{x}{r}}\mathbf{1}_{\left[0,\infty\right)}(x)`, options: { visible: false } },
        { latex: String.raw`y=\left(f\ast k\right)\left(x\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '自分の関数をならす — f を幅 w の移動平均の窓 g と畳み込むと、細かい揺れが消えて大きな動きが残る（f の式を自分のものに替えて、w を動かす）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-6, 6, -2.5, 2.5] },
      items: [
        { latex: String.raw`f(x)=\sin x+0.4\sin\left(9x\right)`, options: { color: '#888888' } },
        { latex: 'w=0.7', param: 'w', options: { slider: { min: 0.1, max: 3, step: 0.05, complex: false, stack: false } } },
        { latex: String.raw`g(x)=\frac{1}{w}\mathbf{1}_{\left[-\frac{w}{2},\frac{w}{2}\right]}(x)`, options: { visible: false } },
        { latex: String.raw`y=\left(f\ast g\right)\left(x\right)`, options: { color: '#c74440', view: { sweep: false } } },
      ],
    },
    {
      label: '標本が粗いと別の周波数に見える — 5 の波を 1 あたり 8 個だけ取ると、山が 8 − 5 = 3 に立つ（⚙ の標本の数を 0（自動）にすると 5 に戻る）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-0.5, 8, -0.2, 1.3] },
      items: [
        { latex: String.raw`h(x)=\sin\left(2\pi\cdot5x\right)`, options: { visible: false } },
        { latex: String.raw`\operatorname{spectrum}\left(h\right)`, options: { color: '#2d70b3', view: { from: 0, to: 10, rate: 8 } } },
      ],
    },
  ],
  '確率・統計・情報': [
    {
      label: '一様な分布を足すと鐘の形へ — 0〜1 の一様な密度 f を 2 回・3 回重ねた密度は、三角、なめらかな山になり、3 回でもう同じ平均・分散の正規分布（灰色）に近い',
      flat: true,
      view: { dims: 3, half: 2, xy: [-0.5, 3.5, -0.3, 1.3] },
      items: [
        { latex: String.raw`f(x)=\mathbf{1}_{\left[0,1\right]}(x)`, options: { color: '#2d70b3' } },
        { latex: String.raw`h=f\ast f`, options: { color: '#388c46', view: { sweep: false } } },
        { latex: String.raw`y=\left(f\ast f\ast f\right)\left(x\right)`, options: { color: '#c74440' } },
        { latex: String.raw`y=\sqrt{\frac{2}{\pi}}e^{-2\left(x-\frac{3}{2}\right)^2}`, options: { color: '#888888' } },
      ],
    },
  ],
  フーリエ: [
    {
      label: '近い 2 つの音が 1 つの山になる — 周波数 5 と 5.5 の波。区間 8 では 2 本の山に分かれるが、⚙ で区間を 0〜1 に短くすると 1 つの山にまとまる',
      flat: true,
      view: { dims: 3, half: 5, xy: [-0.5, 9, -0.2, 1.3] },
      items: [
        { latex: String.raw`h(x)=\sin\left(2\pi\cdot5x\right)+\sin\left(2\pi\cdot5.5x\right)`, options: { visible: false } },
        { latex: String.raw`\operatorname{spectrum}\left(h\right)`, options: { color: '#6042a6', view: { from: 0, to: 8 } } },
      ],
    },
    {
      label: 'だんだん高くなる音の、時間ごとのスペクトル — 横が時刻、縦が周波数の色の図。sin(2πx²) の瞬間の周波数 2x（直線）に沿って明るくなる',
      flat: true,
      view: { dims: 3, half: 5, xy: [0, 10, 0, 20] },
      items: [
        { latex: String.raw`h(x)=\sin\left(2\pi x^2\right)`, options: { visible: false } },
        { latex: String.raw`\operatorname{spectrum}\left(h\right)`, options: { view: { from: 0, to: 10, map: true, span: 1 } } },
        { latex: String.raw`y=2x`, options: { color: '#ffffff' } },
      ],
    },
  ],
}
