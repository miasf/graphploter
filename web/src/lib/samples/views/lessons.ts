// 教材の図のサンプル: 上端を動かす積分・縁と中の積分を並べる図・級数の収束する範囲（ボタンは views/lessonRow.ts）。
// 欄の題名（samples.ts の OLD_SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。どの欄に出るかは placement.ts
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const R = String.raw
const BLUE = '#2d70b3'
const GREEN = '#388c46'

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: '塗った面積の増え方が、そのまま接線の傾きになる — 右の端 a を動かすと、波の下の面積と、面積のグラフの点が一緒に動く。波が高い所では急に増え、波が軸より下に入ると減り始める。a を負にすると、右から左へ進むので足し引きが入れ替わる',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 7, xy: [-6.5, 7.5, -2, 3] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-6, 7, 0.1) },
        { latex: R`F\left(x\right)=\int_0^x\sin t\,dt`, options: { color: BLUE, view: { upto: true, upx: 2 }, fieldExprs: { 'view.upx': 'a' } } },
      ],
    },
  ],
  '積分定理': [
    {
      label: '穴のあいた円板を、縁で足しても中で足しても同じ — 外の縁は左回り、穴の縁は右回り。a で穴を広げると、2 つの値は一緒に減る。⚙ で向きを裏返すと、両方の符号が変わる',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.5, 2.5] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0.25, 1.75, 0.25) },
        { latex: R`F\left(x,y\right)=\left(-y,x\right)`, options: { visible: false } },
        { latex: R`D=\left\{\left(x,y\right)\mid a^2\le x^2+y^2\le4\right\}`, options: { visible: false } },
        { latex: R`\oint_{\partial D}F\cdot d\mathbf{r}=\iint_D\nabla\times F\,dA`, options: { color: GREEN, view: { sides: true } } },
      ],
    },
    {
      label: 'おわんをかぶせても、縁を回る量は変わらない — 半球の面を抜ける渦の量と、縁の円に沿って回った量。面はふくらんでいるのに、どちらも平らな円板と同じ 2π',
      flat: false,
      openFolder: true,
      view: { dims: 3, half: 1.8 },
      items: [
        { latex: R`F\left(x,y,z\right)=\left(-y,x,0\right)`, options: { visible: false } },
        { latex: R`S=\left\{\left(x,y,z\right)\mid x^2+y^2+z^2=1,z\ge0\right\}`, options: { visible: false } },
        { latex: R`\oint_{\partial S}F\cdot d\mathbf{r}`, options: { color: GREEN, view: { sides: true } } },
      ],
    },
  ],
  '極限': [
    {
      label: '左の端には着くのに、右の端には着かない — 帯の中だけで落ち着く足し算。N を増やすと、帯の外の曲線は暴れるだけ。左の端 −1 では足し引きが打ち消し合って −ln 2 に着き、右の端 1 ではどこまでも増える',
      flat: true,
      openFolder: true,
      play: 'N',
      view: { dims: 3, half: 2.5, xy: [-2.2, 2.2, -2, 4] },
      items: [
        { latex: 'N=4', param: 'N', options: slider(1, 24, 1) },
        { latex: R`\sum_{n=1}^{\infty}\frac{x^n}{n}`, options: { color: BLUE, view: { pscircle: true, psband: true, psdraw: 'both', psn: 4 }, fieldExprs: { 'view.psn': 'N' } } },
      ],
    },
  ],
}
