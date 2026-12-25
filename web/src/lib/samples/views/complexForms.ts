// 複素の形式 dz・dz̄ と ∂・∂̄ のサンプル（文書 39 の WF6）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// z̄ の一周の積分が面積・小さな円がつぶれるかと ∂̄f・まわりの平均の高さと ∂∂̄u を、1 つずつ。どれもスライダーか ▶ で動く
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const BLACK = '#222222'
const GRAY = '#9a9a9a'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

export const SAMPLES: ViewSamples = {
  '複素数・特殊関数': [
    {
      label: 'ふちを 1 周するだけで、囲んだ広さが分かる — z̄ をふちに沿って足すと、いつも面積の 2i 倍になる（a・b で形を変える。▶ で横に伸びる）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-4.5, 4.5, -3, 3] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(0.5, 4, 0.1) },
        { latex: 'b=1.5', param: 'b', options: slider(0.5, 2.5, 0.1) },
        { latex: R`D=\left\{\left(x,y\right)\mid\frac{x^2}{a^2}+\frac{y^2}{b^2}\le1\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`\frac{1}{2}\operatorname{Im}\left(\bar z\,dz\right)`, options: { color: GREEN, opacity: 0.7 } },
        { latex: R`\frac{1}{2i}\oint_{\partial D}\bar z\,dz`, options: { visible: false } },
        { latex: R`\iint_D1\,dA`, options: { visible: false } },
        { latex: R`\oint_{\partial D}\bar z\,dz=\int_Dd\bar z\wedge dz`, options: { view: { formpic: 'none' } } },
      ],
    },
    {
      label: '2 つの輪がくっつくと、値が跳ぶ — 1 と −1 への距離の積が c の曲線に沿った積分。c が 1 をこえると、間にあった点 a が中に入る（c を ▶）',
      flat: true,
      play: 'c',
      integral: 1,
      view: { dims: 3, half: 3, xy: [-2.6, 2.6, -1.8, 1.8] },
      items: [
        { latex: 'c=0.7', param: 'c', options: slider(0.3, 2, 0.05) },
        { latex: 'a=0', param: 'a', options: slider(-2, 2, 0.1) },
        { latex: R`\oint_{\left|z^2-1\right|=c}\frac{1}{z-a}\,dz`, options: { color: RED } },
        { latex: R`\left(a,0\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: 'まん中の高さは、まわりの平均と同じか — 鞍の上に輪をのせる。c を 1 にすると、輪の高さの平均（赤）がまん中の点（黒）にぴったり重なる（▶ で c が動く）',
      play: 'c',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'c=0.2', param: 'c', options: slider(0, 2, 0.1) },
        { latex: 'a=0.5', param: 'a', options: slider(-1, 1, 0.1) },
        { latex: R`u\left(x,y\right)=\frac{x^2-cy^2}{2}`, options: { visible: false } },
        { latex: R`z=u\left(x,y\right)\left\{x^2+y^2\le9\right\}`, options: { color: BLUE, opacity: 0.45 } },
        { latex: R`\left(a+\frac{3}{2}\cos s,\frac{3}{2}\sin s,u\left(a+\frac{3}{2}\cos s,\frac{3}{2}\sin s\right)\right)\left\{0\le s\le2\pi\right\}`, options: { color: RED, lineWidth: 4 } },
        { latex: R`\left(a,0,u\left(a,0\right)\right)`, options: { color: BLACK } },
        { latex: R`\left(a,0,\frac{1}{2\pi}\int_0^{2\pi}u\left(a+\frac{3}{2}\cos s,\frac{3}{2}\sin s\right)\,ds\right)`, options: { color: RED } },
        { latex: R`2i\,\partial\bar\partial u=\left(1-c\right)\,dx\wedge dy` },
        { latex: R`\partial\bar\partial u=0` },
      ],
    },
  ],
  等角写像: [
    {
      label: '小さな円が円のまま写るなら、正則 — z̄ をまぜる量 k が 0 のときだけ、写した先も円になる。k を増やすと、どこでも楕円につぶれる（▶ で k が動く）',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 4, xy: [-4.5, 4.5, -3.2, 3.2] },
      items: [
        { latex: 'k=0', param: 'k', options: slider(0, 0.4, 0.02) },
        { latex: R`f\left(z\right)=z+\frac{z^2}{8}+k\bar z`, options: { visible: false } },
        { latex: R`\left[-2-i,-i,2-i,-2+i,i,2+i\right]+\frac{1}{2}e^{is}\left\{0\le s\le2\pi\right\}`, options: { color: GRAY } },
        { latex: R`f\left(\left[-2-i,-i,2-i,-2+i,i,2+i\right]+\frac{1}{2}e^{is}\right)\left\{0\le s\le2\pi\right\}`, options: { color: RED, lineWidth: 3 } },
        { latex: R`\bar\partial f=k\,d\bar z` },
        { latex: R`\bar\partial f=0` },
      ],
    },
  ],
}
