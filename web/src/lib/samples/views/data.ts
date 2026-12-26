// データの点と当てはめのサンプル（文書 25 の FV2）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '数値計算と信号': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

const pair = (p: (number | string)[]) => String.raw`\left(${p.join(',')}\right)`
/** 5 成分の中の、向き (1, 1, 0, −1, 1) と (0, 1, 2, 1, 0) の格子。向き (1, 0, 0, 0, −1) に、1 つおきに s だけずらす */
const BOARD = [-2.5, -1.5, -0.5, 0.5, 1.5, 2.5].flatMap((u, i) =>
  [-1.2, -0.6, 0, 0.6, 1.2].map((v, j) => {
    const [up, down] = (i + j) % 2 === 0 ? ['+', '-'] : ['-', '+']
    const at = (x: number) => Number(x.toFixed(1))
    return pair([`${at(u)}${up}s`, at(u + v), at(2 * v), at(v - u), `${at(u)}${down}s`])
  }),
)
/** 渦巻きの向き (1, 1, 1, 1)・(1, 1, −1, −1) に、ほかの 2 つの向きのでたらめな揺れを足した点 */
const SPIRAL = [
  [-0.44, 1, -2.1, 1.85], [1.1, -0.51, 0.79, -1.2], [1.42, -0.86, -1.17, 0.57], [1.63, -1.15, -0.59, -0.2], [-0.19, 0.54, 0.32, -1.28], [-0.55, 0.7, -2.19, 1.07],
  [0.43, -0.51, -0.56, -0.67], [-0.4, 0.04, -1.28, -0.01], [-0.92, 0.26, 1.55, -2.83], [-0.8, -0.17, -2.12, 0.92], [-0.01, -1.26, 0.88, -1.93], [-0.89, -0.66, -2.22, 1.4],
  [-0.55, -1.23, -1.39, 0.87], [-0.49, -1.47, 1.03, -1.19], [-1.12, -0.92, -0.08, 0.34], [-1.78, -0.27, 1.34, -0.65], [-1.12, -0.83, 1.01, 0.14], [-0.16, -1.6, 1.81, -0.21],
  [-0.81, -0.65, 3.01, -1.01], [0.25, -1.32, 0.61, 1.74], [-1.76, 1.16, 1.23, 1.39], [-0.17, 0.11, 2.01, 0.78], [0.17, 0.36, 3, -0.16], [0.48, 0.65, -0.44, 3.22],
  [1.85, -0.13, 1.92, 0.65], [2.14, 0.14, 0.14, 2.1], [1.35, 1.43, 2.11, -0.31], [1.4, 1.78, 0.21, 1.02], [3.42, 0.04, 0.62, -0.03], [0.6, 3.02, -0.37, 0.24],
  [1.55, 2.07, -1.36, 0.48], [1.35, 2.1, -0.34, -1.31], [1.21, 1.93, -1.5, -0.87], [1.92, 0.73, -1.48, -1.56], [0.79, 1.25, -2.43, -1.17], [0.57, 0.73, -1.18, -2.86],
  [0.7, -0.23, -2.39, -1.93], [1.54, -1.96, -1.79, -2.64], [-1.98, 0.64, -0.97, -3.38], [-1.66, -0.59, -3.97, -0.11], [-1.89, -1.19, -0.72, -2.9], [-2.82, -1.01, 0.35, -3.34],
  [-3.27, -1.18, 0.08, -2.28], [-2.16, -2.75, -2.28, 1.01], [-3.32, -1.85, -0.2, -0.06], [-2.37, -2.84, -0.28, 1.08], [-0.77, -4.27, 0.09, 1.79], [-3.42, -1.22, 0.17, 2.74],
  [-0.99, -3.04, 0.18, 3.69], [-1.39, -1.84, 1.97, 2.71], [-1.06, -1.19, 4.08, 1.26], [-0.23, -0.92, 4.37, 1.41], [0.45, -0.4, 3.4, 2.6], [-0.44, 1.73, 2.94, 3.03],
  [-0.54, 3.04, 2.39, 3.29], [1.65, 2.02, 2.11, 3.03],
]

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
    {
      label: '5 つの数が 1 組の点を、ななめから見ると 1 枚の板 — 点 30 個を、いちばん広がった 3 つの向きから。s = 0 では平らな格子、s を大きくすると厚みが出て、行の説明の割合も変わる。点を押すと、元の 5 つの数が出る',
      play: 's',
      view: { dims: 3, half: 6 },
      items: [
        { latex: 's=0.4', param: 's', options: { slider: { min: 0, max: 1.2, step: 0.05, complex: false, stack: false } } },
        { latex: String.raw`P=\left[${BOARD.join(',')}\right]`, options: { color: '#2d70b3', view: { linalg: 'spread' } } },
      ],
    },
    {
      label: '4 つの数の表に隠れた渦巻き — どの 2 つの数を横と縦に取っても散らばった点にしか見えない 56 個が、広がりの大きい 2 つの向きからは 1 本の渦になる（⚙「見せ方」で切り替え）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-6, 6, -5, 5] },
      items: [
        { latex: String.raw`P=\left[${SPIRAL.map(pair).join(',')}\right]`, options: { color: '#c74440', view: { linalg: 'spread' } } },
        { latex: String.raw`C=\operatorname{cov}\left(P\right)`, options: { visible: false } },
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
