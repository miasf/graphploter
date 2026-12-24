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
      label: '曲線にいちばんぴったり合う円 — a を動かすと、楕円の端では小さく、平らな所では大きくなる。円の中心の跡（縮閉線）は、とがった星の形。γ(t) を書き換えると、自分の曲線で見られる',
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
      label: 'ばねを引き伸ばすと、曲がりとねじれはどう変わるか — c（1 周で上がる高さ）を大きくすると、曲率 κ は減り、捩率 τ は増える（c = 2π をこえると、τ も減り始める）。どの c でも、グラフは水平（らせんはどこも同じ形）',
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
      label: 'ハンドルを切る速さ — まっすぐな道から半径 1 のカーブへ。車を a で走らせると、下の曲率のグラフがハンドルの角度になる。k を大きくすると、つなぎ目で急に切ることになり、横向きの力 aN がいきなり出る',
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
      label: 'ばねでつないだ玉 — 楕円の上を回る玉の加速度 a は、いつも真ん中を向く。それを進む向き aT（速さを変える分）と横向き aN（道を曲げる分）に分けると、遠い所から近づく間は aT が前向きで速くなる',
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
      label: '結び目に沿って 3 本の矢印を運ぶ — T は進む向き、N は曲がる側、B は残りの向き。捩率 τ のグラフが 0 を通る所で、ねじれの向きが右ねじと左ねじで入れ替わる',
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
      label: 'ドーナツの内側と外側 — 外側はお椀の形（2 本の円弧が同じ側へ曲がる）、内側は鞍の形（反対側へ曲がる）、てっぺんは片方がまっすぐ。b で 1 周すると、ガウス曲率 K の符号が変わる',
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
