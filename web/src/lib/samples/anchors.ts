// 欄「動かして確かめる」: 答えが手で計算できる式を、スライダーで動かして確かめる例。画面では placement.ts が題材ごとの欄へ分ける。
// 答え（行の値）は、式の横に書いた正しい値と同じになることを、画面で確かめてから載せている
import type { Sample, SampleGroup } from '../samples.ts'
import { BLACK, BLUE, GRAY, GREEN, hidden, knob, ORANGE, PURPLE, RED } from './live.ts'

const F = String.raw
/** 値だけを式の横に出し、値の高さの線・面は見せない行 */
const quiet = { opacity: 0, grid: { enabled: false, x: 1, y: 1, z: 0, u: 1, v: 1, w: 1, width: 1 } }

const samples: Sample[] = [
  {
    // k 回で (1, 0, 1) は (2^k, k, 1) へ、体積は 2^k
    label: '行列のべき乗と立方体の体積（det Aᵏ = 2ᵏ）',
    openFolder: true,
    play: 'k',
    view: { dims: 3, half: 4, xy: [-1, 9, -1, 5] },
    items: [
      knob('k', 1, 0, 3, 1),
      { latex: F`A=\begin{pmatrix}2&0&0\\0&1&1\\0&0&1\end{pmatrix}`, options: { ...hidden } },
      { latex: F`\{A^kp\mid p\in[0,1]^3\}`, options: { color: BLUE, opacity: 0.6 } },
      { latex: F`A^k(1,0,1)`, options: { color: RED } },
      { latex: F`\det(A^k)`, options: { color: GRAY, ...quiet } },
    ],
  },
  {
    // 向き (cos θ, sin θ) の片側の微分は max(cos θ, sin θ)、逆向きは max(−cos θ, −sin θ)
    label: '片側方向微分係数（max(x, y) の折れ目）',
    openFolder: true,
    play: 'theta',
    view: { dims: 3, half: 1.5 },
    items: [
      { ...knob(F`\theta`, 0, 0, 3.14, 0.01), param: 'theta' },
      { latex: F`f(x,y)=\max(x,y)`, options: { color: GRAY, opacity: 0.5 } },
      { latex: F`(t\cos\theta,t\sin\theta,f(t\cos\theta,t\sin\theta))`, options: { color: RED, lineWidth: 6, ranges: { t: ['0', '1'] } } },
      { latex: F`(-t\cos\theta,-t\sin\theta,f(-t\cos\theta,-t\sin\theta))`, options: { color: BLUE, lineWidth: 6, ranges: { t: ['0', '1'] } } },
      { latex: F`(\cos\theta,\sin\theta,f(\cos\theta,\sin\theta))`, options: { color: RED, lineWidth: 8 } },
      { latex: F`(-\cos\theta,-\sin\theta,f(-\cos\theta,-\sin\theta))`, options: { color: BLUE, lineWidth: 8 } },
    ],
  },
  {
    // 積分は b ≠ c なら 0。t = k/8 で測ると、b, c ≥ 3 のとき、c > 3 の波はいつも 1 に見える
    label: 'ラーデマッハー関数の直交性と標本点の不足',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 2, xy: [-0.06, 1.06, -1.7, 5] },
    aspect: 0.16,
    items: [
      knob('b', 2, 1, 6, 1),
      knob('c', 3, 1, 6, 1),
      { latex: F`r(j,t)=(-1)^{\lfloor2^jt\rfloor}`, options: { ...hidden } },
      { latex: F`u(x)=(r(b,x)+3.4)\{0\le x<1\}`, options: { color: BLUE, lineWidth: 2.5 } },
      { latex: F`v(x)=r(c,x)\{0\le x<1\}`, options: { color: GREEN, lineWidth: 2.5 } },
      { latex: F`\left\{\left(\frac k8,r(b,\frac k8)+3.4\right)\mid k\in\{0,\ldots,7\}\right\}`, options: { color: RED, lineWidth: 7 } },
      { latex: F`\left\{\left(\frac k8,r(c,\frac k8)\right)\mid k\in\{0,\ldots,7\}\right\}`, options: { color: RED, lineWidth: 7 } },
      { latex: F`\int_0^1r(b,t)r(c,t)\,dt`, options: { color: BLACK, ...quiet } },
      { latex: F`\frac18\sum_{k=0}^7r(b,\frac k8)r(c,\frac k8)`, options: { color: RED, ...quiet } },
    ],
  },
  {
    // fₙ(x) = xⁿ/n!、n! を掛けると xⁿ で、右端はいつも 1
    label: '累次の積分と階乗（xⁿ/n! と xⁿ の比較）',
    flat: true,
    openFolder: true,
    playFrames: true,
    view: { dims: 3, half: 1.5, xy: [-0.1, 1.2, -0.1, 1.15] },
    items: [
      { latex: 'f_0(x)=1', options: { ...hidden } },
      { latex: F`f_{n+1}(x)=\int_0^xf_n(t)\,dt`, options: { color: BLUE, lineWidth: 3 } },
      { latex: 'g_n(x)=n!f_n(x)', options: { color: RED, lineWidth: 3 } },
      { latex: 'f_4(1)', options: { color: BLUE, ...quiet } },
      { latex: 'g_4(1)', options: { color: RED, ...quiet } },
    ],
  },
  {
    // 前は真、後は n ≥ 2 で偽（n = 1 だけ真）
    label: '量化子の順序（∀x ∃y と ∃y ∀x）',
    flat: true,
    openFolder: true,
    view: { dims: 3, half: 5, xy: [0, 9, 0, 9] },
    items: [
      knob('n', 4, 1, 8, 1),
      { latex: F`D=\{1,\ldots,n\}`, options: { ...hidden } },
      { latex: F`P(x,y)\iff x=y` },
      { latex: F`\{(k,k)\mid k\in\{1,\ldots,n\}\}`, options: { color: RED, lineWidth: 8 } },
      { latex: F`\forall x\in D\ \exists y\in D\ P(x,y)`, options: { color: BLUE } },
      { latex: F`\exists y\in D\ \forall x\in D\ P(x,y)`, options: { color: ORANGE } },
    ],
  },
  {
    // p(A ∖ B) = {1, …, n}、p(A) ∖ p(B) = ∅
    label: '差集合の射影と射影の差集合',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 5, xy: [-0.5, 8.5, -2.8, 2] },
    items: [
      knob('n', 3, 1, 8, 1),
      { latex: F`A=\{(i,0)\mid i\in\{1,\ldots,n\}\}`, options: { color: BLUE, lineWidth: 8 } },
      { latex: F`B=\{(i,1)\mid i\in\{1,\ldots,n\}\}`, options: { color: GREEN, lineWidth: 8 } },
      { latex: 'p(x,y)=x', options: { ...hidden } },
      { latex: F`S=p(A\setminus B)`, options: { ...hidden } },
      { latex: F`T=p(A)\setminus p(B)`, options: { ...hidden } },
      { latex: F`\{(k,-1)\mid k\in S\}`, options: { color: RED, lineWidth: 8 } },
      { latex: F`\{(k,-2)\mid k\in T\}`, options: { color: PURPLE, lineWidth: 8 } },
    ],
  },
]

export const ANCHORS: SampleGroup = { field: '解析', title: '動かして確かめる', samples }
