// 不定積分は 1 つの関数でなく、微分すると中身になる関数の全部（core/src/antiderivatives.rs）。
// 曲線の族と C・区間ごとに別の C・1 次形式の不定積分を、1 つずつ。題名の頭の【 】は積分の種類（integrals.ts と同じ）
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const PURPLE = '#6042a6'
const BLACK = '#222222'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: '【不定積分】1 点を決めると、曲線が 1 本に決まる — 薄い線は、微分すると x になる関数の全部。黒い点 (a, b) をつかんで動かすと、そこを通る 1 本が太くなる',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -3, 7] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-3, 3, 0.1) },
        { latex: 'b=2', param: 'b', options: slider(-2, 6, 0.1) },
        { latex: R`F\left(x\right)=\int x\,dx`, options: { color: BLUE, view: { primSlopes: true } } },
        { latex: R`F\left(a\right)=b`, options: { visible: false } },
        { latex: R`\left(a,b\right)`, options: { color: BLACK } },
        { latex: R`F\left(2\right)`, options: { visible: false } },
        { latex: R`F\left(2\right)-F\left(0\right)=2`, options: { visible: false } },
      ],
    },
    {
      label: '【不定積分】0 の左と右で、定数は別々に選べる — 1/x は x = 0 で切れているので、左の曲線だけを上げ下げしても、微分はどちらも 1/x のまま（m が左、n が右）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -4, 4] },
      items: [
        { latex: 'm=2', param: 'm', options: slider(-3, 3, 0.1) },
        { latex: 'n=-1', param: 'n', options: slider(-3, 3, 0.1) },
        { latex: R`G\left(x\right)=\int\frac{1}{x}\,dx`, options: { color: RED } },
        { latex: R`G\left(-1\right)=m`, options: { visible: false } },
        { latex: R`G\left(1\right)=n`, options: { visible: false } },
        { latex: R`\left(-1,m\right)`, options: { color: BLACK } },
        { latex: R`\left(1,n\right)`, options: { color: BLACK } },
        { latex: R`\int\frac{1}{x}\,dx=\begin{cases}\ln x+n&x>0\\\ln\left(-x\right)+m&x<0\end{cases}`, options: { visible: false, view: { line: true } } },
      ],
    },
  ],
  積分定理: [
    {
      label: '【1 次形式の不定積分】微分すると ω になる曲面はある？ — k = 1 なら F = xy が見つかる。k をずらすと dω が 0 でなくなり、そのような関数は 1 つも無くなる',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'k=1', param: 'k', options: slider(-1, 2, 0.5) },
        { latex: R`\omega=y\,dx+k\,x\,dy`, options: { visible: false } },
        { latex: R`\int\omega`, options: { color: PURPLE } },
        { latex: R`\int y\,dx+x\,dy=xy+C`, options: { visible: false } },
        { latex: R`d\omega`, options: { visible: false } },
      ],
    },
  ],
}
