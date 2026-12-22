// データの点と当てはめのサンプル（文書 25 の FV2）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '数値計算と信号': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: '点に直線を当てはめる — 灰色の縦の線（点と直線のずれ）の 2 乗の和がいちばん小さい a と b が決まる。右の式を ax² + bx + c など自分の式に替えてもよい',
      flat: true,
      view: { dims: 3, half: 5, xy: [-1, 7, -1, 8] },
      items: [
        { latex: String.raw`P=\left[\left(0,1\right),\left(1,2\right),\left(2,1.5\right),\left(3,3.5\right),\left(4,3\right),\left(5,5.5\right),\left(6,5\right)\right]`, options: { visible: false } },
        { latex: 'P', options: { color: '#2d70b3' } },
        { latex: String.raw`f(x)=\operatorname{fit}\left(P,ax+b\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '2 つの量から 3 つ目を決める平面の当てはめ — 点 (x, y, z) の高さ z に、平面 ax + by + c を当てはめる（縦の線が点ごとのずれ）',
      view: { dims: 3, half: 4 },
      items: [
        {
          latex: String.raw`P=\left[\left(0,0,1\right),\left(3,0,2.5\right),\left(0,3,-1\right),\left(3,3,1.5\right),\left(-3,1,-1.5\right),\left(1,-3,3\right),\left(-2,-2,1\right)\right]`,
          options: { visible: false },
        },
        { latex: 'P', options: { color: '#2d70b3' } },
        { latex: String.raw`g(x,y)=\operatorname{fit}\left(P,ax+by+c\right)`, options: { color: '#c74440', opacity: 0.25 } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '等間隔の 11 点を通す 2 つの曲線 — 1 つの多項式（赤）は両端で暴れ、区間ごとの 3 次式（緑）は暴れない（f を自分の関数に替えて試せる）',
      flat: true,
      view: { dims: 3, half: 1.2, xy: [-1.2, 1.2, -0.6, 2.1] },
      items: [
        { latex: String.raw`f(x)=\frac{1}{1+25x^2}`, options: { color: '#888888' } },
        {
          latex: String.raw`P=\left[${[-1, -0.8, -0.6, -0.4, -0.2, 0, 0.2, 0.4, 0.6, 0.8, 1].map((x) => String.raw`\left(${x},f(${x})\right)`).join(',')}\right]`,
          options: { visible: false },
        },
        { latex: 'P', options: { color: '#2d70b3' } },
        // 点の外では急に立ち上がって線の点が 13 万個になるので、点の並ぶ範囲だけを描く
        { latex: String.raw`p(x)=\operatorname{interp}\left(P\right)`, options: { visible: false } },
        { latex: String.raw`y=p(x)\left\{-1\le x\le1\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`s(x)=\operatorname{spline}\left(P\right)`, options: { color: '#388c46' } },
      ],
    },
  ],
  '曲面・曲線': [
    {
      label: 'ベジエ曲線 — 制御点を結ぶ折れ線に引かれて曲がり、両端の点だけを通る（s を動かすと、曲線の上の点と、そこでの速度の向きが進む）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-1, 7, -2, 5] },
      items: [
        { latex: String.raw`P=\left[\left(0,0\right),\left(1,4\right),\left(5,4\right),\left(6,0\right)\right]`, options: { visible: false } },
        { latex: 'P', options: { color: '#2d70b3' } },
        { latex: String.raw`B(t)=\operatorname{bezier}\left(P\right)`, options: { color: '#c74440', lineWidth: 3 } },
        { latex: 's=0.3', param: 's', options: { slider: { min: 0, max: 1, step: 0.01, complex: false, stack: false } } },
        { latex: String.raw`B(s)`, options: { color: '#000000' } },
        { latex: String.raw`B(s)+0.2tB'(s)`, options: { color: '#fa7e19', ranges: { t: ['0', '1'] } } },
      ],
    },
  ],
  物理: [
    {
      label: 'ばねの揺れの記録から周期を読む — 揺れの幅 A・速さ ω・ずれ φ・中心 c を、点から 1 度に決める（周期は 2π/ω）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-0.5, 6.5, -2, 3.5] },
      items: [
        {
          latex: String.raw`P=\left[\left(0,1.9\right),\left(0.5,2.6\right),\left(1,2\right),\left(1.5,0.4\right),\left(2,-0.8\right),\left(2.5,-0.7\right),\left(3,0.6\right),\left(3.5,2.1\right),\left(4,2.6\right),\left(4.5,1.7\right),\left(5,0.1\right),\left(5.5,-0.9\right),\left(6,-0.5\right)\right]`,
          options: { visible: false },
        },
        { latex: 'P', options: { color: '#2d70b3' } },
        { latex: String.raw`f(x)=\operatorname{fit}\left(P,A\sin\left(\omega x+\phi\right)+c\right)`, options: { color: '#c74440' } },
      ],
    },
  ],
  '金融・生物・音・暗号': [
    {
      label: '薬の濃さの減り方 — 測った点に ae^{bx} + c を当てはめ、点の無い先の時刻まで延ばす（c のスライダーを足すと、c をその値に止めて残りを決める）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 11, -1, 9] },
      items: [
        {
          latex: String.raw`P=\left[\left(0,8.1\right),\left(1,5.8\right),\left(2,4.5\right),\left(3,3.4\right),\left(4,2.8\right),\left(5,2.3\right),\left(6,2.1\right)\right]`,
          options: { visible: false },
        },
        { latex: 'P', options: { color: '#2d70b3' } },
        { latex: String.raw`f(x)=\operatorname{fit}\left(P,ae^{bx}+c\right)`, options: { color: '#c74440' } },
        { latex: String.raw`\left(10,f(10)\right)`, options: { color: '#6042a6' } },
      ],
    },
  ],
}
