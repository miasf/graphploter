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
      label: '曲面を、次数ごとの部品に分ける — 1/(1 − x − y) を点 (a, b) のまわりの多項式でまねる。⚙ の「見せるもの」で、元の式・選んだ 1 項・足した所まで・差を切り替える。赤い点をつかむと中心が動く。線の外では、N を増やしても近づかない',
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
          options: { color: RED, view: { exrange: true, excenter: true } },
        },
      ],
    },
    {
      label: 'どの直線で切っても谷底なのに、谷底ではない — (y − x²)(y − 3x²) の原点。直線 y = mx の上ではいつも正（傾き m を動かす）。ところが赤い曲線 y = cx² の上は、c が 1 と 3 の間だけ負になる',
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
      label: 'x ではなく eˣ − 1 で割り出す目盛り — 直線 y = x を、u = eˣ − 1 の冪 u − u²/2 + u³/3 − ⋯ でまねる。N を ▶ で増やすと、緑の範囲（x < ln 2）の中だけ直線に重なる。⚙ の「横の軸」を u にすると、同じ範囲が −1 < u < 1 になる',
      flat: true,
      openFolder: true,
      play: 'N',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'N=5', param: 'N', options: slider(1, 16, 1) },
        { latex: 'y=x', options: { color: '#888888' } },
        { latex: R`y=\operatorname{Taylor}\left(x,e^{x},0,N\right)`, options: { color: RED, view: { exrange: true } } },
      ],
    },
    {
      label: '関数を動かしても、行列を動かしても、同じ形に展開できる — 青は、線 u(t) = t を x だけ持ち上げたときの J。赤は N 次の項まで足したもので、3 次でちょうど重なる。行列の (X + H)³ も同じだが、掛ける順が残るので 3X²H とは書けない',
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
