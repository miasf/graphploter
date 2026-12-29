// 5 次元から 3 次元へ、2 段の透視で写す例（web/src/lib/ndStages.ts・core/src/equation.rs の World）。
// スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '多変数（媒介変数4つ以上）': [
    {
      // xw を 45° 回すと 2 点の x は 0、1 段目の奥行きは ±√2。b = 1 なら 2 段目の奥行き ∓√2 と打ち消し合い、どちらの倍率も 1 になる
      label: '2 段の透視投影で重なる 2 点（ℝ⁵ から ℝ³）',
      note: R`2 点（赤）と、原点からそこへの 2 本の線分（灰）を、奥行き $w$・$w_2$ の 2 段で透視する。世界を $xw$ 平面で 45° 回した今は 2 点も 2 本の線分も重なり、右上の角度か $b$ を変えると離れる。点を押すと、途中の像と段ごとの倍率が出る。`,
      openFolder: true,
      playFrames: false,
      view: { dims: 5, half: 2 },
      nd: { n: 5, turn: { '0.3': 45 }, second: 4, strength: 20, strength2: 20 },
      items: [
        { latex: 'b=1', param: 'b', options: { slider: { min: 0, max: 2, complex: false, stack: false, step: 0.05, stepExpr: '0.05' } } },
        { latex: R`\left[\left(1,1,\frac{1}{2},1,-\sqrt{2}b\right),\left(-1,1,\frac{1}{2},-1,\sqrt{2}b\right)\right]`, options: { color: '#c74440', lineWidth: 8 } },
        { latex: R`\left[\left(t,t,\frac{t}{2},t,-\sqrt{2}bt\right),\left(-t,t,\frac{t}{2},-t,\sqrt{2}bt\right)\right]`, options: { color: '#888888', lineWidth: 2, ranges: { t: ['0', '1'] } } },
      ],
    },
  ],
}
