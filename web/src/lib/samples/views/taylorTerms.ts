// テイラー展開の見せ方・2 次で決まらない停留点・別の関数の冪での展開のサンプル。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })

export const SAMPLES: ViewSamples = {
  '極限': [
    {
      label: '2変数のテイラー多項式と収束域（1/(1 − x − y)）',
      openFolder: true,
      flat: false,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: 'N=3', param: 'N', options: slider(0, 8, 1) },
        { latex: 'a=0', param: 'a', options: slider(-0.8, 0.4) },
        { latex: 'b=0', param: 'b', options: slider(-0.8, 0.4) },
        { latex: R`f\left(x,y\right)=\frac{1}{1-x-y}`, options: { color: BLUE, opacity: 0.3 } },
        {
          latex: R`z=\operatorname{Taylor}\left(f,\left(x,y\right),\left(a,b\right),N\right)`,
          options: { color: RED, view: { tyrange: true, tycenter: true } },
        },
      ],
    },
    {
      label: '停留点と極小点の違い（どの直線上でも極小になる例）',
      openFolder: true,
      view: { dims: 3, half: 1 },
      items: [
        { latex: 'c=2', param: 'c', options: slider(0, 4, 0.05) },
        { latex: 'm=0.5', param: 'm', options: slider(-3, 3) },
        { latex: R`f\left(x,y\right)=\left(y-x^2\right)\left(y-3x^2\right)`, options: { color: BLUE, opacity: 0.3 } },
        { latex: R`\left(t,c\,t^2,f\left(t,c\,t^2\right)\right)`, options: { color: RED, lineWidth: 5, ranges: { t: ['-1', '1'] } } },
        { latex: R`\left(t,m\,t,f\left(t,m\,t\right)\right)`, options: { color: GREEN, lineWidth: 5, ranges: { t: ['-1', '1'] } } },
        { latex: R`\operatorname{crit}f` },
        { latex: R`f\text{ は }\left(0,0\right)\text{ で極小}` },
      ],
    },
    {
      label: 'eˣ − 1 のべきによる x の級数展開',
      flat: true,
      openFolder: true,
      play: 'N',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'N=5', param: 'N', options: slider(1, 16, 1) },
        { latex: 'y=x', options: { color: '#888888' } },
        { latex: R`y=\operatorname{Taylor}\left(x,e^{x},0,N\right)`, options: { color: RED, view: { tyrange: true } } },
      ],
    },
    {
      label: '汎関数のテイラー展開（3 次の項までのフレシェ微分）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'N=1', param: 'N', options: slider(0, 4, 1) },
        { latex: R`F\left(x\right)=\int_{0}^{1}\left(t+x\right)^3dt`, options: { color: BLUE } },
        { latex: R`y=\operatorname{Taylor}\left(F,x,0,N\right)`, options: { color: RED } },
        { latex: R`J\left(u\right)=\int_{0}^{1}u\left(x\right)^3dx`, options: { visible: false } },
        { latex: R`J\left(u+h\right)=J\left(u\right)+DJ\left(u\right)\left[h\right]+\frac{1}{2!}D^2J\left(u\right)\left[h,h\right]+\frac{1}{3!}D^3J\left(u\right)\left[h,h,h\right]` },
        { latex: R`g\left(X\right)=X^3`, options: { visible: false } },
        { latex: R`Dg\left(X\right)\left[H\right]=HX^2+XHX+X^2H` },
        { latex: R`g\left(X+H\right)=g\left(X\right)+Dg\left(X\right)\left[H\right]+\frac{1}{2!}D^2g\left(X\right)\left[H,H\right]+\frac{1}{3!}D^3g\left(X\right)\left[H,H,H\right]` },
        { latex: R`Dg\left(X\right)\left[H\right]=3X^2H` },
      ],
    },
  ],
}
