// もう 1 つの図（小窓）のサンプル（文書 25 の FV14a）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 本体の図と小窓のグラフが、同じスライダーの ▶ で一緒に動く。小窓に出す行は place: 'pane'、小窓の範囲・大きさは小窓の最初の行の pane に書く
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: '【断面積の積分】花びんに水を入れる — 深さ h まで入れた水の量が、小窓の緑の線を登る。びんが太い所ほど（橙の線 = 水面の広さ）、水の量は速く増える。びんの底は z = −1。f(z)（底からの高さ z での半径）を書き換えると、自分の形のびんになる',
      flat: false,
      view: { dims: 3, half: 1.1 },
      play: 'h',
      items: [
        { latex: 'h=0.8', param: 'h', options: slider(0, 2) },
        { latex: R`f(z)=\frac{2+\sin3z}{4}`, options: { visible: false } },
        { latex: R`x^2+y^2\le f\left(z+1\right)^2,-1\le z\le h-1`, options: { color: '#2d70b3' } },
        { latex: R`\left(f\left(v\right)\cos u,f\left(v\right)\sin u,v-1\right)`, options: { color: '#888888', opacity: 0.2, ranges: { u: ['0', R`2\pi`], v: ['0', '2'] } } },
        { latex: R`y=\pi\int_{0}^{x}f\left(r\right)^2dr\left\{0\le x\le2\right\}`, options: { color: '#388c46', place: 'pane', pane: { range: ['-0.3', '2.3', '-0.2', '2'], size: 'm' } } },
        { latex: R`y=\pi f\left(x\right)^2\left\{0\le x\le2\right\}`, options: { color: '#fa7e19', lineWidth: 2, place: 'pane' } },
        { latex: R`\left(h,\pi\int_{0}^{h}f\left(r\right)^2dr\right)`, options: { color: '#c74440', lineWidth: 4, place: 'pane' } },
        { latex: R`\left(h,\pi f\left(h\right)^2\right)`, options: { color: '#c74440', lineWidth: 4, place: 'pane' } },
      ],
    },
  ],
  物理: [
    {
      label: '光の揺れ方を球の上の 1 点で表す — 点が赤道にあれば揺れはまっすぐ、北極と南極では円、間では楕円（小窓が、光の来る方から見た揺れ）。a で経線の上を回り、b で楕円の傾きが変わる',
      flat: false,
      view: { dims: 3, half: 1.3 },
      play: 'a',
      items: [
        { latex: 'a=0.7', param: 'a', options: slider(0, 6.283) },
        { latex: 'b=0.8', param: 'b', options: slider(0, 6.283) },
        { latex: 'x^2+y^2+z^2=1', options: { color: '#2d70b3', opacity: 0.25 } },
        { latex: R`\left(\cos t,\sin t,0\right)`, options: { color: '#888888', lineWidth: 2 } },
        { latex: R`\left(\cos t\cos b,\cos t\sin b,\sin t\right)`, options: { color: '#388c46', lineWidth: 2 } },
        { latex: R`\left(\cos a\cos b,\cos a\sin b,\sin a\right)`, options: { color: '#c74440', lineWidth: 5 } },
        {
          latex: R`\left(\cos\frac{a}{2}\cos\frac{b}{2}\cos t-\sin\frac{a}{2}\sin\frac{b}{2}\sin t,\cos\frac{a}{2}\sin\frac{b}{2}\cos t+\sin\frac{a}{2}\cos\frac{b}{2}\sin t\right)`,
          options: { color: '#c74440', place: 'pane', pane: { range: ['-1.6', '1.6', '-1.2', '1.2'] } },
        },
      ],
    },
  ],
  座標系: [
    {
      label: 'まっすぐ進んでも、地図では波になる — 球をまっすぐ 1 周する道を、横が経度・縦が緯度の地図（小窓）に写すと、赤道をまたぐ波の形。s が経度、k が道の傾き（k を 1.5 に近づけると、極のそばで急に曲がる）',
      flat: false,
      view: { dims: 3, half: 1.3 },
      play: 's',
      items: [
        { latex: 's=0.6', param: 's', options: slider(-3.1416, 3.1416) },
        { latex: 'k=0.9', param: 'k', options: slider(0, 1.55) },
        { latex: R`g(x)=\arctan\left(\tan k\sin x\right)`, options: { visible: false } },
        { latex: 'x^2+y^2+z^2=1', options: { color: '#2d70b3', opacity: 0.4 } },
        { latex: R`\left(\cos t,\sin t,0\right)`, options: { color: '#888888', lineWidth: 2 } },
        { latex: R`\left(\cos g\left(t\right)\cos t,\cos g\left(t\right)\sin t,\sin g\left(t\right)\right)`, options: { color: '#fa7e19' } },
        { latex: R`\left(\cos g\left(s\right)\cos s,\cos g\left(s\right)\sin s,\sin g\left(s\right)\right)`, options: { color: '#c74440', lineWidth: 5 } },
        { latex: R`y=g\left(x\right)\left\{-\pi\le x\le\pi\right\}`, options: { color: '#fa7e19', place: 'pane', pane: { range: ['-3.3', '3.3', '-2.2', '2.2'], size: 'm' } } },
        { latex: R`\left(s,g\left(s\right)\right)`, options: { color: '#c74440', lineWidth: 5, place: 'pane' } },
      ],
    },
  ],
  '確率・統計・情報': [
    {
      label: '境目をどこに引くか — 2 つの山（左が当てたくない方、右が当てたい方）を境目 c で分ける。右の山を多く拾うほど、左の山もまちがって拾う。小窓は、横がまちがって拾う割合・縦が正しく拾う割合（山の離れ方 d を大きくすると、線が左上の角に近づく）',
      flat: true,
      view: { dims: 3, half: 1.2, xy: [-0.7, 2.5, -0.3, 2.3] },
      play: 'c',
      items: [
        { latex: 'c=0.3', param: 'c', options: slider(-0.6, 1.2) },
        { latex: 'd=0.4', param: 'd', options: slider(0, 1) },
        { latex: R`p(x)=\frac{5}{\sqrt{2\pi}}e^{-\frac{25x^2}{2}}`, options: { visible: false } },
        { latex: R`G(x)=\frac{1}{2}\operatorname{erfc}\left(\frac{5x}{\sqrt2}\right)`, options: { visible: false } },
        { latex: R`y=p\left(x\right)`, options: { color: '#888888' } },
        { latex: R`y=p\left(x-d\right)`, options: { color: '#2d70b3' } },
        { latex: R`0\le y\le p\left(x\right),x\ge c`, options: { color: '#888888', opacity: 0.4 } },
        { latex: R`0\le y\le p\left(x-d\right),x\ge c`, options: { color: '#2d70b3', opacity: 0.4 } },
        { latex: 'x=c', options: { color: '#c74440', lineWidth: 2 } },
        { latex: R`\left(G\left(t\right),G\left(t-d\right)\right)`, options: { color: '#2d70b3', ranges: { t: ['-1', '2'] }, place: 'pane', pane: { range: ['-0.25', '1.25', '-0.1', '1.1'], size: 'm' } } },
        { latex: R`y=x\left\{0\le x\le1\right\}`, options: { color: '#888888', lineWidth: 1, place: 'pane' } },
        { latex: R`\left(G\left(c\right),G\left(c-d\right)\right)`, options: { color: '#c74440', lineWidth: 5, place: 'pane' } },
      ],
    },
  ],
}
