// 多変数の極限の「自分の経路」と、自分で選ぶ δ の円板（issue 127）のサンプル。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
/** 経路の並びの ⚙: 計算エンジンの文と、欄に出す LaTeX */
const paths = (...list: [text: string, latex: string][]) => ({ paths: list.map((p) => p[0]).join(';;'), 'panel.paths': list.map((p) => p[1]).join('\n') })

export const SAMPLES: ViewSamples = {
  '極限': [
    {
      label: 'どの直線で近づいても 0 なのに、極限は無い — x²y/(x⁴ + y²) に自分で道を置く。▶ で点を歩かせると、放物線 y = x² の上だけ 1/2 のまま（傾き m を変えても、直線の行き先は 0）',
      openFolder: true,
      view: { dims: 3, half: 1 },
      items: [
        { latex: 'm=0.5', param: 'm', options: slider(-2, 2) },
        {
          latex: String.raw`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{x^2y}{x^4+y^2}`,
          options: { color: BLUE, view: paths(['y=m x', 'y=mx'], ['(t,t^(2))', String.raw`\left(t,t^2\right)`], ['x=0', 'x=0']) },
        },
      ],
    },
    {
      label: 'どんなに薄い帯でも、円板を選べば中に収まる — x² + y² を 0 ± ε の帯に入れる円板。半径を δ = √ε と決めておけば、ε をいくら小さくしても間に合う（⚙ の「選ぶ δ」を 2√ε にすると外れる点が出る）',
      openFolder: true,
      play: 'varepsilon',
      view: { dims: 3, half: 1.6 },
      items: [
        { latex: String.raw`\varepsilon=0.6`, param: 'varepsilon', options: slider(0.1, 1.2) },
        {
          latex: String.raw`\lim_{\left(x,y\right)\to\left(0,0\right)}\left(x^2+y^2\right)`,
          options: {
            color: RED,
            view: { nbhd: true, nbeps: 0.6, nbdel: 0.774596669 },
            fieldExprs: { 'view.nbeps': String.raw`\varepsilon`, 'view.nbdel': String.raw`\sqrt{\varepsilon}` },
          },
        },
      ],
    },
  ],
}
