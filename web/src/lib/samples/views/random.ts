// 乱数の標本のサンプル（文書 25 の FV1）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で。足したら sampleTopics.test.ts の欄の数も直す。
// 乱数は種と番号で決まるので、いつ開いても同じ絵になる（宣言の行の「引き直す」で替わる）
import type { SampleItem } from '../../samples.ts'
import type { ViewSamples } from './index.ts'

const hidden = { visible: false }
/** 整数の数のスライダー */
const whole = (name: string, value: number, max: number): SampleItem => ({
  latex: `${name}=${value}`,
  param: name,
  options: { slider: { min: 1, max, step: 1, stepExpr: '1', complex: false, stack: false } },
})

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: '一様な数を n 個足して √n で割ると、鐘の形に近づく（n = 1 は平ら、n = 2 は三角。▶ で標本を増やす）',
      flat: true,
      view: { dims: 3, half: 2.5 },
      items: [
        whole('n', 12, 40),
        { latex: String.raw`X_k\sim U\left(-\sqrt{3},\sqrt{3}\right)`, options: hidden },
        { latex: String.raw`Z=\frac{1}{\sqrt{n}}\sum_{k=1}^{n}X_k`, options: { color: '#2d70b3', view: { n: 4000 } } },
        { latex: String.raw`y=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '自分で書いた密度 f から引いた X と、その対数 Y = ln X の分布（f を書き換えて試す）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-3, 9, -1, 2] },
      items: [
        { latex: String.raw`f\left(x\right)=x^2e^{-x}\mathbf{1}_{[0,\infty)}\left(x\right)`, options: hidden },
        { latex: String.raw`X\sim f`, options: { color: '#2d70b3' } },
        { latex: String.raw`Y=\ln X`, options: { color: '#c74440' } },
        { latex: String.raw`P\left(X\le2\right)`, options: { color: '#6042a6' } },
      ],
    },
  ],
  '数値計算と信号': [
    {
      label: '正方形に点をまいて π を見積もる（四分の一の円に入る割合の 4 倍。標本を増やすと ± の幅が縮む）',
      flat: true,
      view: { dims: 3, half: 0.7, xy: [-0.2, 1.2, -0.2, 1.2] },
      items: [
        { latex: String.raw`U,V\sim U\left(0,1\right)`, options: hidden },
        { latex: String.raw`\left(U,V\right)`, options: { color: '#2d70b3', view: { margins: false } } },
        { latex: String.raw`x^2+y^2=1`, options: { color: '#c74440' } },
        { latex: String.raw`4P\left(U^2+V^2\le1\right)`, options: { color: '#6042a6' } },
      ],
    },
    {
      label: '乱数を係数にした波の足し算（n を増やすと細かい波が足されるだけで、大きな形は変わらない。うすい線はほかの標本）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        whole('n', 20, 60),
        { latex: String.raw`X_k\sim N\left(0,1\right)`, options: hidden },
        { latex: String.raw`y=\sum_{k=1}^{n}\frac{X_k}{k}\sin\left(kx\right)`, options: { color: '#2d70b3', view: { copies: 4 } } },
      ],
    },
  ],
  '物理': [
    {
      label: 'でたらめな向きに 1 歩ずつ n 歩進んだ所（1000 人分。広がりは √n の円くらい）',
      flat: true,
      view: { dims: 3, half: 12 },
      items: [
        whole('n', 25, 100),
        { latex: String.raw`A_k\sim U\left(0,2\pi\right)`, options: hidden },
        { latex: String.raw`\left(\sum_{k=1}^{n}\cos A_k,\sum_{k=1}^{n}\sin A_k\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`x^2+y^2=n`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '1 日の使用量を大きい順に並べ替えた曲線（横は時間の割合。⚙ の見せ方で密度・累積にも）',
      flat: true,
      view: { dims: 3, half: 3.5, xy: [-1.5, 3, -0.5, 6.5] },
      items: [
        { latex: String.raw`U\sim U\left(0,24\right)`, options: hidden },
        { latex: String.raw`Y=3+2\sin\frac{\pi U}{12}+\cos\frac{\pi U}{3}`, options: { color: '#2d70b3', view: { show: 'sorted' } } },
      ],
    },
  ],
}
