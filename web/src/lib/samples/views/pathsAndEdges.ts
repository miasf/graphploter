// 教材の図（担当 ef2）: 経路ごとの極限の値の表・ε と δ の円板・縁の開閉。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const R = String.raw

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
/** 経路の並び: 計算エンジンの文と、欄に出す LaTeX */
const paths = (...list: [text: string, latex: string][]) => ({ paths: list.map((p) => p[0]).join(';;'), 'panel.paths': list.map((p) => p[1]).join('\n') })

export const SAMPLES: ViewSamples = {
  '極限': [
    {
      label: '2変数の極限と直線の傾き（xy/(x² + y²)）',
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 1 },
      items: [
        { latex: 'm=0.5', param: 'm', options: slider(-3, 3) },
        {
          latex: R`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{xy}{x^2+y^2}`,
          options: { color: BLUE, view: paths(['(t,0)', R`\left(t,0\right)`], ['(t,t)', R`\left(t,t\right)`], ['(t,m t)', R`\left(t,mt\right)`]) },
        },
      ],
    },
    {
      label: '2変数の ε–δ 論法（x²y²/(x² + y²) の円板）',
      openFolder: true,
      flat: true,
      play: 'varepsilon',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: R`\varepsilon=0.5`, param: 'varepsilon', options: slider(0.05, 1) },
        {
          latex: R`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{x^2y^2}{x^2+y^2}`,
          options: { color: RED, view: { nbhd: true, nbeps: 0.5 }, fieldExprs: { 'view.nbeps': R`\varepsilon` } },
        },
      ],
    },
  ],
  '点集合位相': [
    {
      label: '集合の演算と縁の開閉（円板の差・和・半開の長方形）',
      openFolder: true,
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-4, 4, -3.2, 3.2] },
      items: [
        { latex: 'a=0.75', param: 'a', options: slider(0, 1.5) },
        { latex: R`A=\left\{\left(x,y\right)\mid\left(x+2\right)^2+\left(y-1.2\right)^2\le2.25\right\}`, options: { visible: false } },
        { latex: R`B=\left\{\left(x,y\right)\mid\left(x+2-a\right)^2+\left(y-1.2\right)^2\le1\right\}`, options: { visible: false } },
        { latex: R`A\setminus B`, options: { color: RED } },
        { latex: R`\left\{\left(x,y\right)\mid\left(x-2\right)^2+\left(y-1.2\right)^2\lt1\right\}\cup\left\{\left(x,y\right)\mid\left(x-2-a\right)^2+\left(y-1.2\right)^2\le1\right\}`, options: { color: BLUE } },
        { latex: R`\left[-1,1+a\right)\times\left[-2.5,-1\right]`, options: { color: GREEN, view: { line: true } } },
      ],
    },
  ],
}
