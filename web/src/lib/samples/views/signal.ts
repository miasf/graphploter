// 畳み込みとスペクトルのサンプル（文書 25 の FV8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '数値計算と信号': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  数値計算と信号: [
    {
      label: '一次遅れ系の応答（パルス入力の畳み込み）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 11, -0.4, 1.6] },
      items: [
        { latex: String.raw`f(x)=\mathbf{1}_{\left[0,2\right]}(x)+\mathbf{1}_{\left[4,5\right]}(x)`, options: { visible: false } },
        { latex: 'c=0.8', param: 'c', options: { slider: { min: 0.1, max: 3, step: 0.1, complex: false, stack: false } } },
        { latex: String.raw`k(x)=\frac{1}{c}e^{-\frac{x}{c}}\mathbf{1}_{\left[0,\infty\right)}(x)`, options: { visible: false } },
        { latex: String.raw`y=\left(f\ast k\right)\left(x\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '移動平均による平滑化（窓関数との畳み込み）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-6, 6, -2.5, 2.5] },
      items: [
        { latex: String.raw`f(x)=\sin x+0.4\sin\left(9x\right)`, options: { color: '#888888' } },
        { latex: 'b=0.7', param: 'b', options: { slider: { min: 0.1, max: 3, step: 0.05, complex: false, stack: false } } },
        { latex: String.raw`g(x)=\frac{1}{b}\mathbf{1}_{\left[-\frac{b}{2},\frac{b}{2}\right]}(x)`, options: { visible: false } },
        { latex: String.raw`y=\left(f\ast g\right)\left(x\right)`, options: { color: '#c74440', view: { sweep: false } } },
      ],
    },
    {
      label: '標本数の不足によるスペクトルの誤り',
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
      label: '密度関数の畳み込み（一様分布の 3 つの和）',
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
      label: 'スペクトルの周波数分解能と区間の長さ',
      flat: true,
      view: { dims: 3, half: 5, xy: [-0.5, 9, -0.2, 1.3] },
      items: [
        { latex: String.raw`h(x)=\sin\left(2\pi\cdot5x\right)+\sin\left(2\pi\cdot5.5x\right)`, options: { visible: false } },
        { latex: String.raw`\operatorname{spectrum}\left(h\right)`, options: { color: '#6042a6', view: { from: 0, to: 8 } } },
      ],
    },
    {
      label: 'スペクトログラム（振動数が増える波）',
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
