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
      label: 'さいころ 2 つの和だけを教わったら、1 つ目の目はいくつと思えばよいか — 和 S の値ごとの平均は、いつも S の半分',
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
      label: '背の高い親の子は、親ほどは高くない — 似ている度合い a を動かすと、平均の線が灰色の y = x から横に倒れていく',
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
      label: 'もう n 回もはずれたのだから、次こそ当たる？ — くじは覚えていないので、あと何回で当たるかの平均（青）はずっと同じ。8 分ほどで来るバスなら、待った分だけ残り（赤）が減る',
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
  ],
  '金融・生物・音・暗号': [
    {
      label: '平均は増えるのに、たいていの人は減っていく値段 — 揺れ b を大きくすると、真ん中の人の線（緑）が下がり、一握りの大当たりが平均（赤）を支える',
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
      label: 'うずを巻いて止まるはずの粒が、揺さぶられて回り続ける — 揺れ b を 0 にすると、きれいなうずになって真ん中で止まる',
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
