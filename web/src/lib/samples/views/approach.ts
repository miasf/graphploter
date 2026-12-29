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
      label: '経路による極限の違い（直線と放物線）',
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
      label: '2変数の ε–δ 論法（x² + y² の極限と円板）',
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
    {
      label: 'ε–δ 論法（言葉で書いた sin x/x の極限の定義）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-8, 8, -1, 2] },
      items: [
        { latex: String.raw`f\left(x\right)=\frac{\sin x}x`, options: { color: '#2d70b3' } },
        { latex: String.raw`\text{任意の }\varepsilon>0\text{ に対して、ある }\delta>0\text{ が存在して、}0<\left|x\right|<\delta\text{ ならば }\left|f\left(x\right)-1\right|<\varepsilon` },
        { latex: String.raw`\forall\varepsilon>0,\ \exists\delta>0,\ \forall x\in\mathbb R,\ 0<\left|x\right|<\delta\Rightarrow\left|f\left(x\right)-0.9\right|<\varepsilon` },
      ],
    },
  ],
}
