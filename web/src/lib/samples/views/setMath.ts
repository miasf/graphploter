// 集合の計算（文書 26 の SN18: A + B・点と集合の距離・conv・p ノルム）のサンプル。欄の題名ごとに書くと、その欄の終わりに足される。
// 題と式は自分たちのもの。どれも開いたときに ▶ を押せるスライダーが 1 つある
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  集合の書き方: [
    {
      label: 'ミンコフスキー和（区間と 3 点の集合）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 5, xy: [-1, 9, -1.2, 5] },
      items: [
        { latex: 'a=1.2', param: 'a', options: slider(0.2, 3.5, 0.1) },
        { latex: R`A=\left\{x\mid0\le x<a\right\}`, options: { visible: false } },
        { latex: R`B=\left\{x\mid x\in\left\{0,2,5\right\}\right\}`, options: { visible: false } },
        { latex: R`\left\{\left(x,3\right)\mid x\in A\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: R`\left\{\left(x,2\right)\mid x\in B\right\}`, options: { color: GREEN, lineWidth: 5 } },
        { latex: R`\left\{\left(x,1\right)\mid x\in A+B\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: R`3\in A+B`, options: { color: GRAY } },
      ],
    },
  ],
  凸と不等式: [
    {
      label: 'ミンコフスキー和（四角形と円板）',
      flat: true,
      openFolder: true,
      play: 'r0',
      view: { dims: 3, half: 3.4, xy: [-4.2, 4.2, -3.2, 3.4] },
      items: [
        { latex: 'r_0=0.8', param: 'r0', options: slider(0.3, 1.4, 0.05) },
        { latex: R`P=\left[\left(-2,-1.5\right),\left(1.5,-1.2\right),\left(2.2,0.6\right),\left(-0.6,1.7\right)\right]`, options: { visible: false } },
        { latex: R`K=\operatorname{conv}P`, options: { color: ORANGE, opacity: 0.55 } },
        { latex: R`D=\left\{\left(x,y\right)\mid x^2+y^2\le r_0^2\right\}`, options: { visible: false } },
        { latex: 'K+D', options: { color: BLUE, opacity: 0.3 } },
        { latex: R`\operatorname{dist}\left(\left(x,y\right),K\right)=r_0`, options: { color: RED, lineWidth: 7 } },
      ],
    },
    {
      label: 'p ノルムの単位閉球（ひし形・円板・正方形）',
      flat: true,
      openFolder: true,
      play: 'p',
      view: { dims: 3, half: 1.3, xy: [-1.7, 1.7, -1.3, 1.3] },
      items: [
        { latex: 'p=1.5', param: 'p', options: slider(1, 8, 0.1) },
        { latex: 's=0.7', param: 's', options: slider(0, 6.283) },
        { latex: R`\left\{\left(x,y\right)\mid\left\lVert\left(x,y\right)\right\rVert_p\le1\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`\left\lVert\left(x,y\right)\right\rVert_1=1`, options: { color: GREEN, lineWidth: 2 } },
        { latex: R`\left\lVert\left(x,y\right)\right\rVert_{\infty}=1`, options: { color: GRAY, lineWidth: 2 } },
        { latex: R`\frac{\left(\cos s,\sin s\right)}{\left\lVert\left(\cos s,\sin s\right)\right\rVert_p}`, options: { color: RED, lineWidth: 5 } },
      ],
    },
  ],
}
