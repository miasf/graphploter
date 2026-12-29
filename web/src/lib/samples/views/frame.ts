// 動く標構のサンプル（文書 25 の FV10）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 曲線の行の範囲（options.ranges）が、式の下の κ・τ のグラフの範囲になる。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const GRAY = '#888888'

export const SAMPLES: ViewSamples = {
  '名前のある曲線（媒介変数・極）': [
    {
      label: '曲率円と縮閉線（楕円）',
      flat: true,
      view: { dims: 3, half: 2.4, xy: [-3.3, 3.3, -2.5, 2.5] },
      play: 'a',
      items: [
        { latex: 'a=0.6', param: 'a', options: slider(0, 6.283) },
        { latex: R`\gamma\left(t\right)=\left(2\cos t,1.3\sin t\right)`, options: { color: BLUE } },
        { latex: R`\operatorname{frame}\left(\gamma,a\right)`, options: { color: RED, view: { evolute: true } } },
      ],
    },
  ],
  '曲面・曲線': [
    {
      label: '円らせんの曲率と捩率',
      view: { dims: 3, half: 2.1 },
      play: 'c',
      items: [
        { latex: 'c=0.3', param: 'c', options: slider(0, 2) },
        { latex: 'a=3', param: 'a', options: slider(0, 12.566) },
        { latex: R`\operatorname{frame}\left(\gamma,a\right)`, options: { color: RED } },
        {
          latex: R`\gamma\left(t\right)=\left(\cos t,\sin t,c\left(\frac{t}{2\pi}-1\right)\right)`,
          options: { color: BLUE, ranges: { t: ['0', R`4\pi`] } },
        },
      ],
    },
  ],
  物理: [
    {
      label: '曲線の曲率とハンドルの角度（直線から円弧へ）',
      flat: true,
      view: { dims: 3, half: 1.8, xy: [-3.2, 1.7, -0.9, 2.7] },
      play: 'a',
      items: [
        { latex: 'a=-1', param: 'a', options: slider(-3, 4) },
        { latex: 'k=3', param: 'k', options: slider(1, 20, 0.1) },
        { latex: R`\operatorname{frame}\left(\gamma,a\right)`, options: { color: RED, view: { arrows: 'motion', circle: false } } },
        { latex: R`h\left(s\right)=\frac{\ln\left(1+e^{ks}\right)}{k}`, options: { visible: false } },
        {
          latex: R`\gamma\left(t\right)=\left(\int_0^t\cos h\left(s\right)ds,\int_0^t\sin h\left(s\right)ds\right)`,
          options: { color: GRAY, lineWidth: 5, ranges: { t: ['-3', '4'] } },
        },
      ],
    },
    {
      label: '楕円軌道の加速度の分解（接線方向と法線方向）',
      flat: true,
      view: { dims: 3, half: 2, xy: [-3, 3, -2.2, 2.2] },
      play: 'a',
      items: [
        { latex: 'a=0.7', param: 'a', options: slider(0, 6.283) },
        { latex: R`\operatorname{frame}\left(p,a\right)`, options: { color: RED, view: { arrows: 'motion', circle: false } } },
        { latex: R`p\left(t\right)=\left(2.4\cos t,1.4\sin t\right)`, options: { color: BLUE } },
        { latex: R`\left(0,0\right)`, options: { color: GRAY } },
      ],
    },
  ],
  結び目と絡み目: [
    {
      label: '三葉結び目のフレネ標構と捩率',
      view: { dims: 3, half: 3.2 },
      play: 'a',
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(0, 6.283) },
        {
          latex: R`\gamma\left(t\right)=\left(\sin t+2\sin2t,\cos t-2\cos2t,-1.2\sin3t\right)`,
          options: { color: BLUE },
        },
        { latex: R`\operatorname{frame}\left(\gamma,a\right)`, options: { color: RED, view: { circle: false } } },
      ],
    },
  ],
  名前のある曲面: [
    {
      label: 'トーラスのガウス曲率と主方向',
      view: { dims: 3, half: 3.2 },
      play: 'b',
      items: [
        { latex: 'a=-0.8', param: 'a', options: slider(-3.142, 3.142) },
        { latex: 'b=0.4', param: 'b', options: slider(0, 6.283) },
        { latex: R`\operatorname{frame}\left(S,\left(a,b\right)\right)`, options: { color: RED } },
        {
          latex: R`S\left(u,v\right)=\left(\left(2+\cos v\right)\cos u,\left(2+\cos v\right)\sin u,\sin v\right)`,
          options: { color: BLUE, opacity: 0.3 },
        },
      ],
    },
  ],
}
