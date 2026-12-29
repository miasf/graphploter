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
      label: '中心極限定理（一様分布の和の標準化）',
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
      label: '確率密度関数からの標本（X と ln X の分布）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-3, 9, -1, 2] },
      items: [
        { latex: String.raw`f\left(x\right)=x^2e^{-x}\mathbf{1}_{[0,\infty)}\left(x\right)`, options: hidden },
        { latex: String.raw`X\sim f`, options: { color: '#2d70b3' } },
        { latex: String.raw`Y=\ln X`, options: { color: '#c74440' } },
        { latex: String.raw`P\left(X\le2\right)`, options: { color: '#6042a6' } },
      ],
    },
    {
      label: 'AR(1) 過程（定常分散と初期値の影響）',
      flat: true,
      view: { dims: 3, half: 32, xy: [-5, 79, -20, 20] },
      items: [
        { latex: 'k=0.9', param: 'k', options: { slider: { min: 0, max: 1, step: 0.01, complex: false, stack: false } } },
        { latex: String.raw`\varepsilon_n\sim N\left(0,1\right)`, options: hidden },
        { latex: 'S_0=15', param: 'S0', options: { slider: { min: -20, max: 20, step: 1, complex: false, stack: false } } },
        { latex: String.raw`S_{n+1}=kS_n+\varepsilon_n`, options: { color: '#2d70b3', view: { steps: 55 } } },
        { latex: String.raw`y^2=\frac{1}{1-k^2}`, options: { color: '#888888' } },
      ],
    },
    {
      label: 'ギャンブラーの破産問題（所持金 10 と吸収壁 0）',
      flat: true,
      view: { dims: 3, half: 32, xy: [-6, 84, -6, 40] },
      items: [
        { latex: 'p=0.48', param: 'p', options: { slider: { min: 0.3, max: 0.7, step: 0.01, complex: false, stack: false } } },
        { latex: String.raw`U_n\sim U\left(0,1\right)`, options: hidden },
        { latex: 'S_0=10', param: 'S0', options: { slider: { min: 1, max: 30, step: 1, complex: false, stack: false } } },
        { latex: String.raw`S_{n+1}=\begin{cases}0&S_n\le0\\S_n+1&U_n<p\\S_n-1&\text{otherwise}\end{cases}`, options: { color: '#388c46', view: { steps: 60 } } },
        { latex: String.raw`P\left(S_{60}=0\right)`, options: { color: '#c74440' } },
      ],
    },
  ],
  '数値計算と信号': [
    {
      label: 'モンテカルロ法による円周率の推定',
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
      label: '乱数を係数とするフーリエ級数',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        whole('n', 20, 60),
        { latex: String.raw`X_k\sim N\left(0,1\right)`, options: hidden },
        { latex: String.raw`y=\sum_{k=1}^{n}\frac{X_k}{k}\sin\left(kx\right)`, options: { color: '#2d70b3', view: { copies: 4 } } },
      ],
    },
  ],
  '金融・生物・音・暗号': [
    {
      label: '対数正規過程（標本経路と期待値）',
      flat: true,
      view: { dims: 3, half: 32, xy: [-5, 71, -4, 44] },
      items: [
        { latex: 'a=0.08', param: 'a', options: { slider: { min: 0, max: 0.3, step: 0.01, complex: false, stack: false } } },
        { latex: String.raw`\varepsilon_n\sim N\left(0,1\right)`, options: hidden },
        { latex: 'S_0=10', param: 'S0', options: { slider: { min: 1, max: 20, step: 1, complex: false, stack: false } } },
        { latex: String.raw`S_{n+1}=S_ne^{0.01+a\varepsilon_n}`, options: { color: '#2d70b3', view: { steps: 50 } } },
        { latex: String.raw`y=S_0e^{\left(0.01+\frac{a^2}{2}\right)x}`, options: { color: '#c74440' } },
      ],
    },
  ],
  '物理': [
    {
      label: '2 次元ランダムウォーク（正規分布の歩幅）',
      flat: true,
      view: { dims: 3, half: 24 },
      items: [
        { latex: String.raw`X_n,Y_n\sim N\left(0,1\right)`, options: hidden },
        { latex: String.raw`P_0=\left(0,0\right)`, options: { color: '#888888' } },
        { latex: String.raw`P_{n+1}=P_n+\left(X_n,Y_n\right)`, options: { color: '#2d70b3', view: { steps: 100, copies: 6 } } },
        { latex: String.raw`x^2+y^2=200`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '長さ 1 のランダムウォーク（n 歩後の位置）',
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
      label: '負荷持続曲線（1 日の使用量と時間の割合）',
      flat: true,
      view: { dims: 3, half: 3.5, xy: [-1.5, 3, -0.5, 6.5] },
      items: [
        { latex: String.raw`U\sim U\left(0,24\right)`, options: hidden },
        { latex: String.raw`Y=3+2\sin\frac{\pi U}{12}+\cos\frac{\pi U}{3}`, options: { color: '#2d70b3', view: { show: 'sorted' } } },
      ],
    },
  ],
}
