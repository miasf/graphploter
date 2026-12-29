// 分布の見せ方のサンプル（文書 30 の DF1）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: '指数分布の標本平均（平均と中央値の差）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-1, 7, -4.4, 0.6] },
      items: [
        { latex: 'n=6', param: 'n', options: { slider: { min: 1, max: 40, step: 1, stepExpr: '1', complex: false, stack: false } } },
        { latex: String.raw`X_k\sim\operatorname{Exp}\left(1\right)`, options: hidden },
        { latex: String.raw`A=X_1`, options: { color: '#2d70b3', view: { show: 'rain', tall: 2 } } },
        { latex: String.raw`M=\frac{1}{n}\sum_{k=1}^{n}X_k`, options: { color: '#388c46', view: { show: 'violin', tall: 2 } } },
        { latex: String.raw`x=1`, options: { color: '#888888' } },
        { latex: String.raw`\operatorname{median}\left(M\right)`, options: { color: '#6042a6', visible: false } },
      ],
    },
  ],
  '物理': [
    {
      label: '経験分布関数と逆正弦分布（数列 sin(cn)）',
      flat: true,
      view: { dims: 3, half: 1.4, xy: [-1.6, 1.6, -0.3, 1.3] },
      items: [
        { latex: 'c=1', param: 'c', options: { slider: { min: 0.1, max: 3, step: 0.01, complex: false, stack: false } } },
        { latex: String.raw`a_n=\sin\left(cn\right)`, options: { color: '#2d70b3', view: { show: 'ecdf', terms: 40 } } },
        { latex: String.raw`y=\frac{1}{2}+\frac{\arcsin x}{\pi}`, options: { color: '#c74440' } },
      ],
    },
  ],
  '金融・生物・音・暗号': [
    {
      label: '正規 Q–Q プロット（分散が変動する分布の裾）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-6, 6, -6, 6] },
      items: [
        { latex: 'a=0.6', param: 'a', options: { slider: { min: 0, max: 1.2, step: 0.05, complex: false, stack: false } } },
        { latex: String.raw`X,W\sim N\left(0,1\right)`, options: hidden },
        { latex: String.raw`Y=Xe^{aW}`, options: { color: '#2d70b3', view: { show: 'qq' } } },
        { latex: String.raw`\operatorname{quantile}\left(Y,0.99\right)`, options: { color: '#6042a6', visible: false } },
      ],
    },
  ],
}
