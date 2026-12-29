// 条件つきの平均・分布・確率微分方程式のサンプル（文書 36 の RG1）。書き方の決まりは random.ts の頭と同じ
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
      label: '条件付き期待値（さいころ 2 個の和と 1 個目の目）',
      flat: true,
      view: { dims: 3, half: 7, xy: [-1, 13, -1, 7.5] },
      items: [
        { latex: String.raw`D,F\sim U\left\{1,2,3,4,5,6\right\}`, options: hidden },
        { latex: 'S=D+F', options: hidden },
        { latex: String.raw`E\left[D\mid S\right]`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=\frac{x}{2}`, options: { color: '#888888' } },
        { latex: String.raw`E\left[D\mid S\ge10\right]`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '平均への回帰（相関係数 a の正規分布）',
      flat: true,
      view: { dims: 3, half: 3.6 },
      items: [
        slider('a', 0.6, -0.95, 0.95, 0.05),
        { latex: String.raw`X,Z\sim N\left(0,1\right)`, options: hidden },
        { latex: String.raw`Y=aX+\sqrt{1-a^2}Z`, options: hidden },
        { latex: String.raw`E\left[Y\mid X\right]`, options: { color: '#2d70b3' } },
        { latex: 'y=x', options: { color: '#888888' } },
        { latex: String.raw`\rho\left(X,Y\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '幾何分布の無記憶性（ポアソン分布との比較）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1.5, 14.5, -1, 9.5] },
      items: [
        slider('p', 0.15, 0.11, 0.6, 0.01),
        { latex: String.raw`G\sim\operatorname{Geom}\left(p\right)`, options: hidden },
        { latex: String.raw`B\sim\operatorname{Poisson}\left(8\right)`, options: hidden },
        { latex: String.raw`a_n=E\left[G\mid G>n\right]-n`, options: { color: '#2d70b3' } },
        { latex: String.raw`b_n=E\left[B\mid B>n\right]-n`, options: { color: '#c74440' } },
        { latex: String.raw`y=\frac{1}{p}`, options: { color: '#888888' } },
      ],
    },
    // 道に沿った積分（文書 41 の CG5）
    {
      label: '伊藤積分とストラトノヴィッチ積分（∫ 2W dW）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-0.4, 4.4, -3.2, 3.2] },
      items: [
        slider('T', 2, 0.5, 4, 0.25),
        { latex: String.raw`W_t\sim\operatorname{Brown}`, options: { visible: false, view: { seed: 3 } } },
        { latex: String.raw`\int_0^T2W_t\,dW_t`, options: { color: '#2d70b3' } },
        { latex: String.raw`\int_0^T2W_t\,dW_t=W_T^2-T`, options: { color: '#6042a6' } },
        { latex: String.raw`\int_0^T2W_t\circ dW_t=W_T^2`, options: { color: '#fa7e19' } },
      ],
    },
    {
      label: '伊藤積分のマルチンゲール性（∫ W dW の平均）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-0.8, 8.6, -7, 16] },
      items: [
        { latex: String.raw`W_t\sim\operatorname{Brown}`, options: hidden },
        { latex: String.raw`\int_0^tW_s\,dW_s`, options: { color: '#2d70b3', view: { until: 8 } } },
        { latex: String.raw`\int_0^tW_s\circ dW_s`, options: { visible: false, color: '#388c46', view: { until: 8 } } },
        { latex: String.raw`E\left[\int_0^4W_s\,dW_s\right]`, options: { color: '#c74440' } },
        { latex: String.raw`E\left[\int_0^4W_s\circ dW_s\right]`, options: { color: '#fa7e19' } },
      ],
    },
    {
      label: 'ウィーナー積分の分布（∫₀ᵃ t dW）',
      flat: true,
      view: { dims: 3, half: 2.4, xy: [-2.6, 2.6, -0.5, 2.1] },
      items: [
        slider('a', 1, 0.5, 1.6, 0.05),
        { latex: String.raw`W_t\sim\operatorname{Brown}`, options: hidden },
        { latex: String.raw`I=\int_0^at\,dW_t`, options: hidden },
        { latex: String.raw`y=\sqrt{\frac{3}{2\pi a^3}}e^{-\frac{3x^2}{2a^3}}`, options: { color: '#c74440' } },
        { latex: String.raw`E\left[I^2\right]=\frac{a^3}{3}`, options: { color: '#6042a6' } },
        { latex: 'I', options: { color: '#2d70b3' } },
      ],
    },
    // 相関のある 2 つのブラウン運動（文書 41 の CG9）
    {
      label: '相関のあるブラウン運動の積の公式（補正項 cT）',
      flat: true,
      view: { dims: 3, half: 3.4 },
      items: [
        slider('c', 0.8, -1, 1, 0.1),
        { latex: String.raw`\left(W_t,B_t\right)\sim\operatorname{Brown}\left(c\right)`, options: hidden },
        { latex: String.raw`\left(W_t,B_t\right)`, options: { color: '#2d70b3', view: { until: 4, copies: 3 } } },
        { latex: String.raw`E\left[W_2B_2\right]`, options: { color: '#c74440' } },
        { latex: String.raw`\int_0^TB_t\,dW_t+\int_0^TW_t\,dB_t=W_TB_T-cT`, options: { color: '#6042a6' } },
      ],
    },
  ],
  '金融・生物・音・暗号': [
    {
      label: '幾何ブラウン運動の平均と中央値',
      flat: true,
      view: { dims: 3, half: 6, xy: [-0.8, 11, -0.6, 6] },
      items: [
        slider('b', 0.5, 0, 0.8, 0.05),
        slider('S_0', 1, 0.5, 3, 0.1),
        { latex: String.raw`dS_t=0.08S_t\,dt+bS_t\,dW_t`, options: { color: '#2d70b3', view: { until: 10 } } },
        { latex: String.raw`y=S_0e^{0.08x}`, options: { color: '#c74440' } },
        { latex: String.raw`y=S_0e^{\left(0.08-\frac{b^2}{2}\right)x}`, options: { color: '#388c46' } },
        { latex: String.raw`P\left(S_{10}<S_0\right)`, options: { color: '#6042a6' } },
      ],
    },
  ],
  '物理': [
    {
      label: '確率微分方程式の軌道（らせんとノイズ）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        slider('b', 0.35, 0, 1, 0.05),
        slider('X_0', 2.5, -3, 3, 0.1),
        slider('Y_0', 0, -3, 3, 0.1),
        { latex: String.raw`dX_t=\left(-\frac{X_t}{5}-2Y_t\right)dt+b\,dW_t`, options: hidden },
        { latex: String.raw`dY_t=\left(2X_t-\frac{Y_t}{5}\right)dt+b\,dB_t`, options: hidden },
        { latex: String.raw`\left(X_t,Y_t\right)`, options: { color: '#2d70b3', view: { until: 16, copies: 4 } } },
      ],
    },
  ],
}
