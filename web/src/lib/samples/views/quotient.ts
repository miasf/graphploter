// 商と数の集合のサンプル（群で割った商は文書 27 の NQ2、同一視で割った商は NQ3、点をつまむ・平らな距離・商の上の直線は NQ4、伸ばした集合・有理数の像・詰まった商は NQ5、比べるための 8 つは NQ6）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'

export const SAMPLES: ViewSamples = {
  '位相幾何': [
    {
      label: '商空間 ℝ/Lℤ と円周（区間の両端の同一視）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-1.4, 5.4, -2.2, 2.2] },
      items: [
        { latex: 'L=5', param: 'L', options: slider(1, 10, 0.1) },
        { latex: 'a=1', param: 'a', options: slider(-10, 10, 0.1) },
        { latex: String.raw`\mathbb{R}/L\mathbb{Z}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: String.raw`\left[a\right]_{\mathbb{R}/L\mathbb{Z}}`, options: { color: RED } },
      ],
    },
    {
      label: '商空間 ℝ²/ℤ² とトーラス（基本領域の辺）',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 'b=0.3', param: 'b', options: slider(0, 1) },
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: PURPLE } },
        { latex: String.raw`\left[\left(0,b\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: RED } },
      ],
    },
    {
      label: '平面の格子と同値類（斜交する基底）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 'a=0.2', param: 'a', options: slider(-2, 2) },
        { latex: String.raw`\mathbb{R}^2/\left\langle\left(2,0\right),\left(\frac12,\frac32\right)\right\rangle`, options: { color: BLUE, view: { view: 'cover' } } },
        { latex: String.raw`\left[\left(a,\frac{a}{2}\right)\right]_{\mathbb{R}^2/\left\langle\left(2,0\right),\left(\frac12,\frac32\right)\right\rangle}`, options: { color: RED } },
      ],
    },
    {
      label: '円柱（平面を 1 方向の平行移動で割った商空間）',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'c=1', param: 'c', options: slider(-3, 3, 0.1) },
        { latex: String.raw`\mathbb{R}^2/\left(6\mathbb{Z}\times\left\{0\right\}\right)`, options: { color: GREEN } },
        { latex: String.raw`\left[\left(0,c\right)\right]_{\mathbb{R}^2/\left(6\mathbb{Z}\times\left\{0\right\}\right)}`, options: { color: RED } },
      ],
    },
    {
      label: '円柱とメビウスの帯の比較（辺の同一視の向き）',
      view: { dims: 3, half: 3.4 },
      items: [
        { latex: 'k=-1', param: 'k', options: slider(-1, 1, 2) },
        { latex: 'b=0.6', param: 'b', options: slider(-1, 1) },
        { latex: String.raw`M=\left[0,1\right]\times\left[-1,1\right]/\left(\left(0,t\right)\sim\left(1,kt\right)\right)`, options: { color: GREEN } },
        { latex: String.raw`\left[\left(0,b\right)\right]_{M}`, options: { color: RED } },
      ],
    },
    {
      label: '商空間としてのクラインの壺（辺の点の同一視）',
      view: { dims: 3, half: 3.4 },
      items: [
        { latex: 'c=0.2', param: 'c', options: slider(0, 1) },
        { latex: String.raw`K=\left[0,1\right]^2/\left(\left(0,v\right)\sim\left(1,v\right),\left(u,0\right)\sim\left(1-u,1\right)\right)`, options: { color: PURPLE } },
        { latex: String.raw`\left[\left(c,0\right)\right]_{K}`, options: { color: RED } },
      ],
    },
    {
      label: '射影平面（球面の対蹠点の同一視）',
      view: { dims: 3, half: 2.6 },
      items: [
        { latex: 'c=0', param: 'c', options: slider(0, 1.5) },
        { latex: String.raw`P=S^2/\left(p\sim-p\right)`, options: { color: BLUE } },
        { latex: String.raw`\left[\left(0,\cos c,\sin c\right)\right]_{P}`, options: { color: RED } },
      ],
    },
    {
      label: '円板の商空間 D²/∂D²（球面との同相）',
      view: { dims: 3, half: 2.6 },
      items: [
        { latex: 'd=1', param: 'd', options: slider(0, 1) },
        { latex: String.raw`D^2/\partial D^2`, options: { color: GREEN } },
        { latex: String.raw`\left[\left(d,0\right)\right]_{D^2/\partial D^2}`, options: { color: RED } },
      ],
    },
    {
      label: '商空間 ℝ/(x ~ −x)（半直線との同相）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-4, 4, -1.6, 3.4] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3.5, 3.5) },
        { latex: String.raw`\mathbb{R}/\left(x\sim-x\right)`, options: { color: BLUE, lineWidth: 4, view: { view: 'cover' } } },
        { latex: String.raw`\left[a\right]_{\mathbb{R}/\left(x\sim-x\right)}`, options: { color: RED } },
      ],
    },
    {
      label: '実射影直線（円周の対蹠点の同一視）',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-1.6, 1.6, -1.25, 1.25] },
      items: [
        { latex: 'b=0.7', param: 'b', options: slider(0, 3.14) },
        { latex: String.raw`S^1/\left(p\sim-p\right)`, options: { color: PURPLE, lineWidth: 4 } },
        { latex: String.raw`\left[\left(\cos b,\sin b\right)\right]_{S^1/\left(p\sim-p\right)}`, options: { color: RED } },
      ],
    },
    {
      label: '円周の普遍被覆（数直線の点と円の点の対応）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -3.6, 3.6] },
      items: [
        { latex: 'a=1.2', param: 'a', options: slider(-12, 12, 0.1) },
        { latex: String.raw`\mathbb{R}/6\mathbb{Z}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: String.raw`\frac{\mathbb{R}}{6\mathbb{Z}}`, options: { color: GREEN, view: { view: 'cover' } } },
        { latex: String.raw`\left[a\right]_{\mathbb{R}/6\mathbb{Z}}`, options: { color: RED } },
      ],
    },
    {
      label: '円周上の距離（短い方の弧の長さ）',
      flat: true,
      view: { dims: 3, half: 1.6, xy: [-1.7, 1.7, -1.25, 1.25] },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(-6, 6, 0.1) },
        { latex: 'b=2.7', param: 'b', options: slider(-6, 6, 0.1) },
        { latex: String.raw`\mathbb{R}/6\mathbb{Z}`, options: { color: BLUE, lineWidth: 3 } },
        { latex: String.raw`d\left(\left[a\right]_{\mathbb{R}/6\mathbb{Z}},\left[b\right]_{\mathbb{R}/6\mathbb{Z}}\right)`, options: { color: RED } },
      ],
    },
    {
      label: '平坦トーラスの距離（最も遠い点と最短線の本数）',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.35, 1.35, -0.15, 1.15] },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(-1, 2, 0.05) },
        { latex: 'b=0.5', param: 'b', options: slider(-1, 2, 0.05) },
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: BLUE, view: { view: 'domain' } } },
        { latex: String.raw`d\left(\left[\left(a,b\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2},\left[\left(0,0\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}\right)`, options: { color: RED } },
      ],
    },
    {
      label: 'トーラスの閉曲線（有理数の傾き）',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 'k=1.5', param: 'k', options: slider(-3, 3, 0.25) },
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: PURPLE } },
        { latex: String.raw`\left[\left(t,kt\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: RED, lineWidth: 4 } },
      ],
    },
    {
      label: '平坦トーラスの閉じない直線（無理数の傾き）',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.35, 1.35, -0.15, 1.15] },
      items: [
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: BLUE, view: { view: 'domain' } } },
        { latex: String.raw`\left[\left(t,\sqrt2t\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: RED } },
        { latex: String.raw`\left[\left(t,\frac75t\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: GREEN } },
      ],
    },
    {
      label: '正方形の辺の同一視と閉曲面の種類',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'j=-1', param: 'j', options: slider(-1, 1, 2) },
        { latex: 'k=-1', param: 'k', options: slider(-1, 1, 2) },
        {
          latex: String.raw`\left[0,1\right]^2/\left(\left(0,v\right)\sim\left(1,\frac12+j\left(v-\frac12\right)\right),\left(u,0\right)\sim\left(\frac12+k\left(u-\frac12\right),1\right)\right)`,
          options: { color: ORANGE },
        },
      ],
    },
    {
      label: '格子の基底変換とトーラス',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 3, xy: [-3.2, 3.2, -2.3, 2.3] },
      items: [
        { latex: 'n=1', param: 'n', options: slider(-3, 3, 1) },
        { latex: 'a=0.3', param: 'a', options: slider(-1, 1) },
        { latex: 'b=0.4', param: 'b', options: slider(-1, 1) },
        { latex: String.raw`\mathbb{R}^2/\left\langle\left(1,0\right),\left(n,1\right)\right\rangle`, options: { color: BLUE, view: { view: 'cover' } } },
        { latex: String.raw`\left[\left(a,b\right)\right]_{\mathbb{R}^2/\left\langle\left(1,0\right),\left(n,1\right)\right\rangle}`, options: { color: RED } },
      ],
    },
    {
      label: 'トーラス上の閉曲線の交点の個数',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.35, 1.35, -0.15, 1.15] },
      items: [
        { latex: 'n=2', param: 'n', options: slider(0, 6, 1) },
        { latex: String.raw`\mathbb{R}^2/\mathbb{Z}^2`, options: { color: BLUE, view: { view: 'domain' } } },
        { latex: String.raw`\left[\left(t,nt\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: RED } },
        { latex: String.raw`\left[\left(t,-t\right)\right]_{\mathbb{R}^2/\mathbb{Z}^2}`, options: { color: GREEN } },
      ],
    },
    {
      label: '円柱上のらせん（展開図の直線）',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'k=0.2', param: 'k', options: slider(-1, 1, 0.05) },
        { latex: String.raw`\mathbb{R}^2/\left(6\mathbb{Z}\times\left\{0\right\}\right)`, options: { color: BLUE } },
        { latex: String.raw`\left[\left(t,kt\right)\right]_{\mathbb{R}^2/\left(6\mathbb{Z}\times\left\{0\right\}\right)}`, options: { color: RED, lineWidth: 4 } },
      ],
    },
    {
      label: '商群 ℝ/ℚ の稠密な同値類',
      flat: true,
      view: { dims: 3, half: 1, xy: [-1.1, 1.1, -0.8, 0.8] },
      items: [
        { latex: String.raw`\mathbb{R}/\mathbb{Q}`, options: { color: BLUE } },
        { latex: String.raw`\left[\sqrt2\right]_{\mathbb{R}/\mathbb{Q}}=\left[\frac12+\sqrt2\right]_{\mathbb{R}/\mathbb{Q}}`, options: { color: ORANGE } },
      ],
    },
  ],
  '点集合位相': [
    {
      label: 'ℤ + √2ℤ の稠密性（整数と無理数の整数倍の和）',
      flat: true,
      view: { dims: 3, half: 2, xy: [-2.1, 2.1, -1.4, 1.4] },
      items: [
        { latex: String.raw`\mathbb{Z}+\sqrt2\mathbb{Z}`, options: { color: PURPLE } },
        { latex: String.raw`\frac12\mathbb{Z}+\frac13\mathbb{Z}`, options: { color: RED } },
      ],
    },
  ],
  '数論と保型形式': [
    {
      label: '剰余類の軌道の分解（+4 の反復）',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 3, xy: [-3.4, 3.4, -3, 3] },
      items: [
        { latex: 'n=12', param: 'n', options: slider(6, 16, 1) },
        { latex: String.raw`\mathbb{Z}/n\mathbb{Z}`, options: { color: BLUE, view: { step: '4' } } },
      ],
    },
    {
      label: '12 を法とする加法（時計の時刻）',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 2.6, xy: [-3.2, 3.2, -2.4, 2.4] },
      items: [
        { latex: 'h=10', param: 'h', options: slider(0, 11, 1) },
        { latex: 'k=5', param: 'k', options: slider(0, 24, 1) },
        { latex: String.raw`\mathbb{R}/12\mathbb{Z}`, options: { color: '#aaaaaa' } },
        { latex: String.raw`\mathbb{Z}/12\mathbb{Z}`, options: { color: BLUE } },
        { latex: String.raw`\left[h\right]_{\mathbb{Z}/12\mathbb{Z}}`, options: { color: GREEN } },
        { latex: String.raw`\left[h+k\right]_{\mathbb{Z}/12\mathbb{Z}}`, options: { color: RED } },
      ],
    },
    {
      label: '剰余環の単元の配置（n と互いに素な余り）',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.8, 2.8] },
      items: [
        { latex: 'n=12', param: 'n', options: slider(6, 16, 1) },
        {
          latex: String.raw`\left\{\frac{0.85n}{2\pi}\left(\cos\frac{2\pi j}{n},\sin\frac{2\pi j}{n}\right)\mid j\in\mathbb{Z},1\le j\le n,\gcd\left(j,n\right)=1\right\}`,
          options: { color: RED },
        },
        { latex: String.raw`\mathbb{Z}/n\mathbb{Z}`, options: { color: BLUE } },
      ],
    },
    {
      label: '商群 ℚ/ℤ の元の位数',
      flat: true,
      view: { dims: 3, half: 0.22, xy: [-0.28, 0.28, -0.21, 0.21] },
      items: [
        { latex: 'p=1', param: 'p', options: slider(-12, 12, 1) },
        { latex: 'q=6', param: 'q', options: slider(1, 12, 1) },
        { latex: String.raw`\mathbb{Q}/\mathbb{Z}`, options: { color: BLUE, view: { q: 12 } } },
        { latex: String.raw`\left[\frac{p}{q}\right]_{\mathbb{Q}/\mathbb{Z}}`, options: { color: RED } },
      ],
    },
    {
      label: '格子の商群と基本領域（平行四辺形の面積）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-2.5, 6.5, -1, 5.5] },
      items: [
        { latex: 'm=3', param: 'm', options: slider(1, 5, 1) },
        { latex: String.raw`\mathbb{Z}^2/\left\langle\left(m,1\right),\left(0,3\right)\right\rangle`, options: { color: PURPLE, view: { view: 'domain' } } },
      ],
    },
    {
      label: '商群 ℝ/ℤ の同値類（差が整数かどうか）',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.3, 0.3, -0.24, 0.24] },
      items: [
        { latex: String.raw`\mathbb{R}/\mathbb{Z}`, options: { color: BLUE } },
        { latex: String.raw`\left[0\right]_{\mathbb{R}/\mathbb{Z}}=\left[10^{-20}\right]_{\mathbb{R}/\mathbb{Z}}`, options: { color: RED } },
        { latex: String.raw`\left[0.1+0.2\right]_{\mathbb{R}/\mathbb{Z}}=\left[1.3\right]_{\mathbb{R}/\mathbb{Z}}`, options: { color: GREEN } },
      ],
    },
    {
      label: '有限アーベル群 ℤ/4ℤ × ℤ/5ℤ（位数 20）',
      view: { dims: 3, half: 3.2 },
      items: [{ latex: String.raw`\mathbb{Z}/4\mathbb{Z}\times\mathbb{Z}/5\mathbb{Z}`, options: { color: PURPLE } }],
    },
    {
      label: '倍数の集合の共通部分と最小公倍数',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 26, xy: [-26, 26, -17, 17] },
      items: [
        { latex: 'a=6', param: 'a', options: slider(1, 12, 1) },
        // 重なった点は、上の行が手前に出る
        { latex: String.raw`a\mathbb{Z}\cap4\mathbb{Z}`, options: { color: RED, view: { line: true } } },
        { latex: String.raw`a\mathbb{Z}`, options: { color: BLUE } },
        { latex: String.raw`4\mathbb{Z}`, options: { color: GREEN } },
      ],
    },
    {
      label: '複素数で張る格子（ℤ + τℤ の周期性）',
      flat: true,
      play: 'p',
      view: { dims: 3, half: 3, xy: [-3.4, 3.4, -2.4, 2.4] },
      items: [
        { latex: 'p=0.5', param: 'p', options: slider(0, 1) },
        { latex: 'q=0.87', param: 'q', options: slider(0.2, 2) },
        { latex: String.raw`\mathbb{Z}+\left(p+qi\right)\mathbb{Z}`, options: { color: BLUE } },
      ],
    },
    {
      label: '円周の上の有理点（媒介変数表示）',
      flat: true,
      view: { dims: 3, half: 1.3, xy: [-1.8, 1.8, -1.25, 1.25] },
      items: [
        { latex: String.raw`\left\{\left(\frac{1-t^2}{1+t^2},\frac{2t}{1+t^2}\right)\mid t\in\mathbb{Q}\right\}`, options: { color: RED } },
      ],
    },
  ],
}
