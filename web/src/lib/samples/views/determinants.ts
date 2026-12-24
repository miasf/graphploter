// 行列式の定理のサンプル（文書 35 の DT2）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 図は、行列式だけの行（列が張る平行四辺形）・点の並び・陰関数。∀ の行は、行列の全部で成り立つかの答え（core/src/judge/matrices.rs）
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GRAY = '#888888'
const BLACK = '#000000'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })

/** 対角が c、その隣が −1 の n 次の行列の行列式 */
const chain = (n: number) =>
  R`\det\begin{pmatrix}${Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? 'c' : Math.abs(i - j) === 1 ? '-1' : '0')).join('&')).join(R`\\`)}\end{pmatrix}`

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: 'かける順を変えると形は変わるのに、面積は同じ — 青は AB、赤は BA の列が張る平行四辺形。a を動かすと別々に傾くが、行列式はいつもそろう。下の 2 行は、行列の全部での答え（面積のほうは真、AB = BA は反例つきで偽）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 5, xy: [-3, 7, -3, 5] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-1.5, 1.5) },
        { latex: R`A=\begin{pmatrix}2&a\\0&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`B=\begin{pmatrix}1&0\\1&2\end{pmatrix}`, options: { visible: false } },
        { latex: R`\det\left(AB\right)`, options: { color: BLUE, opacity: 0.55 } },
        { latex: R`\det\left(BA\right)`, options: { color: RED, opacity: 0.55 } },
        { latex: R`\forall A,B\in\mathbb{R}^{2\times2}\left(\det\left(AB\right)=\det\left(BA\right)\right)` },
        { latex: R`\forall A,B\in\mathbb{R}^{2\times2}\left(AB=BA\right)` },
      ],
    },
    {
      label: 'ずらしても、面積は変わらない — 2 本目の列 q に 1 本目の列 p の k 倍を足すと、平行四辺形は上の辺が灰色の直線の上をすべるだけ。k を動かしても行列式は 5 のまま',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 5, xy: [-5.5, 8.5, -2.5, 5.5] },
      items: [
        { latex: 'k=0.5', param: 'k', options: slider(-1.5, 1) },
        { latex: R`p=\left(3,1\right)`, options: { visible: false } },
        { latex: R`q=\left(1,2\right)`, options: { visible: false } },
        { latex: R`y-2=\frac{x-1}{3}`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`\det\left(p,q\right)`, options: { color: GRAY, opacity: 0.55 } },
        { latex: R`\det\left(p,q+kp\right)`, options: { color: BLUE, opacity: 0.55 } },
        { latex: R`\forall k\in\mathbb{R}\,\forall p,q\in\mathbb{R}^2\left(\det\left(p,q+kp\right)=\det\left(p,q\right)\right)` },
      ],
    },
    {
      label: '3 点を通る円は、行列式 1 つで書ける — 黒い点 (a, b) をつかんで動かすと、4 次の行列式 = 0 の曲線が、いつも 3 点を通る円になる。3 点を一直線に並べると、円は直線に変わる',
      flat: true,
      view: { dims: 3, half: 5, xy: [-6, 6, -4.5, 4.5] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-4, 4) },
        { latex: 'b=3', param: 'b', options: slider(-3, 4) },
        { latex: R`\det\begin{pmatrix}x^2+y^2&x&y&1\\a^2+b^2&a&b&1\\5&-2&-1&1\\5&2&-1&1\end{pmatrix}=0`, options: { color: BLUE, lineWidth: 3 } },
        { latex: R`\left[\left(-2,-1\right),\left(2,-1\right)\right]`, options: { color: RED } },
        { latex: R`\left(a,b\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: '大きくなる行列の行列式が、波に乗る — 対角が c、隣が −1 の n 次の行列。赤い点は n = 1〜6 の行列式をそのまま計算した値、青い線は公式 sin((n+1)θ)/sin θ（c = 2cos θ）。c を 2 に近づけると波が伸びて、灰色の直線 n + 1 に重なっていく',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 7, xy: [-0.8, 7.5, -3, 8] },
      items: [
        { latex: 'c=1.6', param: 'c', options: slider(0.2, 1.99) },
        { latex: 'y=x+1', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`y=\frac{\sin\left(\left(x+1\right)\arccos\frac{c}{2}\right)}{\sin\left(\arccos\frac{c}{2}\right)}\left\{0\le x\le7\right\}`, options: { color: BLUE } },
        { latex: R`\left[\left(1,c\right),${[2, 3, 4, 5, 6].map((n) => R`\left(${n},${chain(n)}\right)`).join(',')}\right]`, options: { color: RED } },
      ],
    },
  ],
}
