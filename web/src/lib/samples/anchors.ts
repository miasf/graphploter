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
    label: '同じ操作をくり返す箱 — 1 回ごとに横は 2 倍、上の面は奥へ 1 ずつずれる。k を動かすと、体積（det）は 1, 2, 4, 8 と倍になり、赤い角は (2ᵏ, k, 1) へ進む',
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
    label: '折れ目では、行きと帰りの傾きが合わない — 面 z = max(x, y) の原点から、赤は θ の向き、青は逆向きへ 1 だけ進む。先の点の高さが、その向きの傾き。なめらかな面なら 2 つの高さの和は 0 だが、θ = 0 では 1 と 0。和が 0 になるのは、折れ目に沿う θ = π/4 のときだけ',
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
    label: 'まばらに測ると、別の波が同じに見える — 1 と −1 を行き来する 2 本の波。番号 b と c が違えば、積の積分はちょうど 0。でも 1/8 おきの 8 点だけで平均すると、b = 4・c = 5 では 1（まったく同じ波）と答えてしまう。c を 3 より上げると、点は全部上の段に乗る',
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
    label: '消えていく曲線を、数を掛けて呼び戻す — 1 から始めて、0 から x までの積分をくり返す。n 回目は xⁿ/n!（青）で、x = 1 の高さは 1, 1/2, 1/6, 1/24 とすぐ見えなくなる。同じ曲線に n! を掛けると（赤）、x = 1 ではいつも高さ 1 に戻る。▶ で段が進み、うすい線は前の段',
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
    label: '「どの x にも」と「ある y が」の順を替える — 点は x = y の組だけ。どの列にも点が 1 つあるので上の文は真。でも、1 本で全部の列の点を通る横の行は無いので、下の文は偽。n を 1 にしたときだけ、両方とも真',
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
    label: '引いてから影を取るか、影を取ってから引くか — A（青）と B（緑）は 1 段ちがいで、重なる点は無い。だから A から B を引いても減らず、横の位置だけを見た影 S（赤。高さ −1 に描いた）には n 個とも残る。先に影を取ると A と B の影は同じなので、引いた T は空集合。高さ −2 には何も出ない',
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
