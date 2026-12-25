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
      label: 'でたらめな数を 2 つ足すと、真ん中が出やすくなる — 平らな分布どうしの和は三角形。a を動かすと、和が a より小さい確率が下の行に出る',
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
      label: '足切りの点を上げると、残った人の平均はどこまで上がるか — 青い線は点 x を超えた人だけの平均。初めはほとんど動かず、やがて灰色の y = x のすぐ上を走る',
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
      label: 'お客さんは続けて来たり、ぱったり来なくなったり — 1 時間に平均 a 人の店の、来た人数の階段。▶ で時間を進め、a を増やすと階段が急になる',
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
      label: '一緒に揺れる 2 つの値段 — 横と縦の揺れがどれだけ似ているかを a で決める。a を 0.9 にすると道は右上がりの斜めに、−0.9 にすると右下がりに伸びる',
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
      label: '最大公約数が自分になる数は、約数だけ — 青い点が斜めの線（灰色）に乗る所は、a の約数。a を動かして、約数の多い数と少ない数を探す',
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
