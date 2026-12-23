// 3 つの断面のサンプル（文書 30 の DF12）。行の ⚙「3 つの断面」（options.view）で開く。十字の位置の欄をスライダーに結んだ例もある
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。題は自分たちの言葉で
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'

export const SAMPLES: ViewSamples = {
  '連立方程式・不等式': [
    {
      label: '丸い棒を 2 本、直角に重ねた所の形 — zx の切り口（右）は、どこで切っても正方形。1 辺は 2√(1 − s²) で、s を ±1 に近づけると小さくなって消える。xy と yz の切り口は円の両側を切り落とした形。小窓の十字を引くと、ほかの 2 つと立体の中の 3 枚の面が一緒に動く',
      view: { dims: 3, half: 1.4 },
      items: [
        { latex: 's=0.4', param: 's', options: slider(-1, 1) },
        {
          latex: R`\left\{\left(x,y,z\right)\mid x^2+y^2\le1,\ y^2+z^2\le1\right\}`,
          options: {
            color: BLUE,
            opacity: 0.5,
            view: { 'panel.slices': true, 'panel.sliceX': 0.3, 'panel.sliceY': 0.4, 'panel.sliceZ': 0.6 },
            fieldExprs: { 'view.panel.sliceY': 's' },
          },
        },
      ],
    },
  ],
  物理: [
    {
      label: '2 つの電子の雲が重なる所 — a は 2 つの中心の、真ん中からの距離。離れていれば xy の切り口の明るい所は 2 つ、a を 0.7 より小さくすると 1 つの山にまとまる。十字を真ん中に置くと、その点の濃さ（下の数）は 2e^(−a²)',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'a=1.2', param: 'a', options: slider(0, 2) },
        {
          latex: R`e^{-\left(\left(x-a\right)^2+y^2+z^2\right)}+e^{-\left(\left(x+a\right)^2+y^2+z^2\right)}`,
          options: { color: RED, view: { 'panel.slices': true, 'panel.sliceX': 0, 'panel.sliceY': 0, 'panel.sliceZ': 0 } },
        },
      ],
    },
  ],
  名前のある曲面: [
    {
      label: '同じ形がくり返す面を、3 つの向きから切る — 3 つの切り口は、x・y・z を入れ替えても同じ式なので、十字を同じ値にすれば同じ模様になる。c を 0 から動かして 1 を越えると、つながっていた管が切れて、離れた玉になる',
      view: { dims: 3, half: 6.3 },
      items: [
        { latex: 'c=0', param: 'c', options: slider(-2.5, 2.5) },
        {
          latex: R`\cos x+\cos y+\cos z=c`,
          options: { color: BLUE, opacity: 0.7, view: { 'panel.slices': true, 'panel.sliceX': 1, 'panel.sliceY': 1, 'panel.sliceZ': 1 } },
        },
      ],
    },
  ],
}
