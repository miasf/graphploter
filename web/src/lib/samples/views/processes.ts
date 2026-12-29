// 2 つの乱数の和・切り取った平均・ポアソン過程・相関のあるブラウン運動・整数の等式のサンプル（文書 36 の RG9）。書き方の決まりは random.ts の頭と同じ
import type { SampleItem } from '../../samples.ts'
import type { ViewSamples } from './index.ts'

const hidden = { visible: false }
const slider = (name: string, value: number, min: number, max: number, step: number): SampleItem => ({
  latex: `${name}=${value}`,
  param: name.replace('_', ''),
  options: { slider: { min, max, step, complex: false, stack: false } },
})

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: '一様分布の和（三角分布と確率）',
      flat: true,
      view: { dims: 3, half: 1.3, xy: [-0.3, 2.3, -0.35, 1.35] },
      items: [
        slider('a', 0.8, 0, 2, 0.05),
        { latex: String.raw`X,Y\sim U\left(0,1\right)`, options: hidden },
        { latex: 'X+Y', options: { color: '#2d70b3' } },
        { latex: 'x=a', options: { color: '#c74440' } },
        { latex: String.raw`P\left(X+Y\le a\right)`, options: { color: '#6042a6' } },
      ],
    },
    {
      label: '切断正規分布の平均（条件 Z > x）',
      flat: true,
      view: { dims: 3, half: 3.4 },
      items: [
        slider('a', 1, -3, 3, 0.1),
        { latex: String.raw`Z\sim N\left(0,1\right)`, options: hidden },
        { latex: String.raw`y=E\left[Z\mid Z>x\right]`, options: { color: '#2d70b3' } },
        { latex: 'y=x', options: { color: '#888888' } },
        { latex: 'x=a', options: { color: '#c74440' } },
        { latex: String.raw`E\left[Z\mid Z>a\right]`, options: { color: '#6042a6' } },
      ],
    },
    {
      label: 'ポアソン過程（来客数と平均 at）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-0.8, 10.4, -2, 26] },
      items: [
        slider('a', 1.5, 0.2, 2.5, 0.1),
        { latex: String.raw`N\sim\operatorname{PP}\left(a\right)`, options: { color: '#2d70b3', view: { until: 10, copies: 8 } } },
        { latex: 'y=ax', options: { color: '#888888' } },
        { latex: String.raw`P\left(N_1=0\right)`, options: { color: '#c74440' } },
        { latex: String.raw`\operatorname{Cov}\left(N_1,N_3\right)`, options: { color: '#6042a6' } },
      ],
    },
    {
      label: '相関のあるブラウン運動（相関係数 a）',
      flat: true,
      view: { dims: 3, half: 7 },
      items: [
        slider('a', 0.8, -0.95, 0.95, 0.05),
        { latex: String.raw`dW_t\,dB_t=a\,dt`, options: { color: '#2d70b3', view: { until: 5, copies: 12 } } },
        { latex: String.raw`\operatorname{Cov}\left(W_1,B_3\right)`, options: { color: '#6042a6' } },
        { latex: String.raw`P\left(W_1>0,B_1>0\right)`, options: { color: '#c74440' } },
      ],
    },
  ],
  '数論と保型形式': [
    {
      label: '最大公約数と約数の関係（gcd(n, a) = n）',
      flat: true,
      view: { dims: 3, half: 8, xy: [-1.5, 26, -2, 25] },
      items: [
        slider('a', 12, 1, 24, 1),
        { latex: String.raw`b_n=\gcd\left(n,a\right)`, options: { color: '#2d70b3' } },
        { latex: 'y=x', options: { color: '#888888' } },
        { latex: String.raw`\gcd\left(n,a\right)=n`, options: { color: '#c74440' } },
        { latex: String.raw`\forall n\in\mathbb{N},\ \gcd\left(n,12\right)=\gcd\left(n+12,12\right)`, options: { color: '#6042a6' } },
      ],
    },
  ],
}
