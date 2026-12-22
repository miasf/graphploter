// 文書 25 の FV16b: 幾何（座標と面・断面・射影と反転・凸・フラクタルと敷き詰め）のサンプル（動かす・比べると考え方が見えるもの）。
// 欄ごとの配列にして、samples.ts / samples/*.ts の各欄の終わりへ 1 行ずつ差し込む。
// どの例も ▶（再生するスライダー）か、2 つの図の重ね合わせを持つ。題名は自分たちの言葉で（文書 23 の 2.5）
import type { Sample } from '../samples'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const rng = (t: [string, string], u: [string, string] = ['0', '1'], v: [string, string] = ['0', '1']) => ({ ranges: { t, u, v } })

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const PURPLE = '#6042a6'
const GRAY = '#9a9aa2'
const TWO_PI: [string, string] = ['0', String.raw`2\pi`]

// ---- 座標系 ----
export const FV16B_COORD: Sample[] = [
  {
    label: '球座標の小さな箱を平らな箱で近似する — 幅 h を縮めると、微分で作った平行六面体が曲がった箱にぴったり重なる（h を ▶）',
    openFolder: true,
    play: 'h',
    view: { dims: 3, half: 1.3 },
    items: [
      { latex: 'a=1', param: 'a', options: slider(0.3, 1.2) },
      { latex: 'b=0.9', param: 'b', options: slider(0.1, 1.4) },
      { latex: 'h=0.6', param: 'h', options: slider(0.02, 0.9) },
      {
        latex: String.raw`P\left(r,\theta,\phi\right)=\left(r\sin\phi\cos\theta,r\sin\phi\sin\theta,r\cos\phi\right)`,
        options: { visible: false },
      },
      { latex: String.raw`P\left(a+ht,hu,b+hv\right)`, options: { color: BLUE, ...rng(['0', '1']) } },
      {
        latex: String.raw`P\left(a,0,b\right)+ht\left(\sin b,0,\cos b\right)+hu\left(0,a\sin b,0\right)+hv\left(a\cos b,0,-a\sin b\right)`,
        options: { color: ORANGE, opacity: 0.5, ...rng(['0', '1']) },
      },
      { latex: String.raw`P\left(a,u,v\right)`, options: { color: GRAY, opacity: 0.25, ...rng(TWO_PI, ['0', String.raw`\pi/2`], ['0', String.raw`\pi/2`]) } },
    ],
  },
  {
    label: '指数写像で正方形を写す — 密度 e²ˣ を持つ幅 L の正方形の面積は、扇形の像の面積に等しい（L を ▶）',
    flat: true,
    openFolder: true,
    play: 'L',
    view: { dims: 3, half: 3, xy: [-1.5, 5, -3.5, 3.5] },
    items: [
      { latex: 'L=0.6', param: 'L', options: slider(0.05, 1.5) },
      { latex: String.raw`\left(e^{u}\cos v,e^{u}\sin v\right)`, options: { color: BLUE, opacity: 0.6, ...rng(['0', '1'], ['0', 'L'], ['0', '1']) } },
      { latex: String.raw`\left\{\left(x,y\right)\mid0\le x\le L,0\le y\le1\right\}`, options: { color: GRAY } },
      { latex: String.raw`\int_0^L\int_0^1e^{2x}dydx`, options: { color: RED } },
    ],
  },
  {
    label: '球の上の同じ大きさの円を地図に写す — 正積円筒（s = 0）では横に伸びて縦に潰れ、メルカトル（s = 1）では全部が円に戻って極に向かって大きくなる（s を ▶）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 3, xy: [-3.8, 3.8, -2.6, 2.6] },
    items: [
      { latex: 's=1', param: 's', options: slider(0, 1) },
      {
        latex: String.raw`Y\left(b\right)=\left(1-s\right)\sin b+s\ln\tan\left(\frac\pi4+\frac b2\right)`,
        options: { visible: false },
      },
      { latex: String.raw`W\left(b\right)=\left(1-s\right)\cos b+\frac{s}{\cos b}`, options: { visible: false } },
      ...[0, 0.35, 0.7, 1.05, 1.3].map((b) => ({
        latex: String.raw`\left(\left[-3,-2,-1,0,1,2,3\right]+\frac{0.15\cos t}{\cos\left(${b}\right)},\left[-1,1\right]\left(Y\left(${b}\right)+0.15W\left(${b}\right)\sin t\right)\right)`,
        options: { color: b === 0 ? RED : BLUE, ...rng(TWO_PI) },
      })),
    ],
  },
]

// ---- 名前のある曲面 ----
export const FV16B_NAMED: Sample[] = [
  {
    label: '円錐を傾けた平面で切る — 傾き a が 0 → 1 → 2 で切り口は円 → 放物線 → 双曲線になり、真上から見た影（床）も同じ型になる（a を ▶）',
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 4 },
    items: [
      { latex: 'a=0.5', param: 'a', options: slider(0, 2) },
      { latex: 'x^2+y^2=z^2', options: { color: GRAY, opacity: 0.3 } },
      { latex: 'z=1+ax', options: { color: BLUE, opacity: 0.25 } },
      { latex: String.raw`x^2+y^2=\left(1+ax\right)^2,z=1+ax`, options: { color: RED, lineWidth: 4 } },
      { latex: String.raw`x^2+y^2=\left(1+ax\right)^2,z=-4`, options: { color: ORANGE, lineWidth: 4 } },
    ],
  },
]

// ---- 曲面・曲線 ----
export const FV16B_SURFACE: Sample[] = [
  {
    label: '平らな紙を円柱に巻く — 曲がり具合 s を上げても、紙に描いた線の長さと円の大きさは変わらない（s を ▶）',
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 3.2 },
    items: [
      { latex: 's=0.6', param: 's', options: slider(0.05, 1.2) },
      {
        latex: String.raw`\left(\frac{\sin\left(su\right)}{s},v,\frac{1-\cos\left(su\right)}{s}\right)`,
        options: { color: GRAY, opacity: 0.35, ...rng(TWO_PI, ['-3.14', '3.14'], ['-1.5', '1.5']) },
      },
      {
        latex: String.raw`\left(\frac{\sin\left(st\right)}{s},\frac{t}{2},\frac{1-\cos\left(st\right)}{s}\right)`,
        options: { color: RED, lineWidth: 4, ...rng(['-3', '3']) },
      },
      {
        latex: String.raw`\left(\frac{\sin\left(s\cos t\right)}{s},\sin t,\frac{1-\cos\left(s\cos t\right)}{s}\right)`,
        options: { color: BLUE, lineWidth: 4, ...rng(TWO_PI) },
      },
    ],
  },
  {
    label: '鞍を縦の平面で切って回す — 切り口は上に開く放物線から平らな線を経て下に開く放物線に変わり、ぴったり合う円の大きさも変わる（角 c を ▶）',
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 1.6 },
    items: [
      { latex: 'c=0.3', param: 'c', options: slider(0, 1.57) },
      { latex: 'z=x^2-y^2', options: { color: GRAY, opacity: 0.4 } },
      { latex: String.raw`\left(u\cos c,u\sin c,v\right)`, options: { color: BLUE, opacity: 0.25, ...rng(['0', '1'], ['-1.5', '1.5'], ['-1.5', '1.5']) } },
      { latex: String.raw`\left(t\cos c,t\sin c,t^2\cos\left(2c\right)\right)`, options: { color: RED, lineWidth: 4, ...rng(['-1.5', '1.5']) } },
      {
        latex: String.raw`\left(\frac{\sin t\cos c}{2\cos\left(2c\right)},\frac{\sin t\sin c}{2\cos\left(2c\right)},\frac{1-\cos t}{2\cos\left(2c\right)}\right)`,
        options: { color: GREEN, lineWidth: 3, ...rng(TWO_PI) },
      },
    ],
  },
  {
    label: '円柱の上の 2 点を結ぶまっすぐな線 — 巻く回数ごとに 1 本ずつあり、終点の角 b を回すと一番短い線（太線）が b = π で入れ替わる（b を ▶）',
    openFolder: true,
    play: 'b',
    view: { dims: 3, half: 2.4 },
    items: [
      { latex: 'b=1', param: 'b', options: slider(0.1, 6.2) },
      { latex: String.raw`\left(1.2\cos u,1.2\sin u,v\right)`, options: { color: GRAY, opacity: 0.2, ...rng(['0', '1'], TWO_PI, ['-2', '2']) } },
      ...[-2, -1, 0, 1].map((k) => ({
        latex: String.raw`\left(1.2\cos\left(\left(b+2\pi\cdot\left(${k}\right)\right)t\right),1.2\sin\left(\left(b+2\pi\cdot\left(${k}\right)\right)t\right),3t-1.5\right)`,
        options: { color: [BLUE, GREEN, ORANGE, PURPLE][k + 2], ...rng(['0', '1']) },
      })),
      {
        latex: String.raw`\left(1.2\cos\left(\left(b-2\pi\operatorname{round}\left(\frac{b}{2\pi}\right)\right)t\right),1.2\sin\left(\left(b-2\pi\operatorname{round}\left(\frac{b}{2\pi}\right)\right)t\right),3t-1.5\right)`,
        options: { color: RED, lineWidth: 6, ...rng(['0', '1']) },
      },
      { latex: String.raw`\sqrt{\left(1.2\left(b-2\pi\operatorname{round}\left(\frac{b}{2\pi}\right)\right)\right)^2+9}`, options: { color: RED } },
    ],
  },
  {
    label: '球面の三角形に沿って矢印を運ぶ — 向きを変えないように 1 周すると、戻った矢印は 90° 回っている（道のり s を ▶）',
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 1.5 },
    items: [
      { latex: 's=2.5', param: 's', options: slider(0.01, 3) },
      {
        latex: String.raw`F\left(t\right)=\begin{cases}\sin\frac{\pi t}2&t<2\\0&t\ge2\end{cases}`,
        options: { visible: false },
      },
      {
        latex: String.raw`G\left(t\right)=\begin{cases}0&t<1\\\cos\frac{\pi t}2&t\ge1\end{cases}`,
        options: { visible: false },
      },
      {
        latex: String.raw`H\left(t\right)=\begin{cases}\cos\frac{\pi t}2&t<1\\0&1\le t<2\\-\sin\frac{\pi t}2&t\ge2\end{cases}`,
        options: { visible: false },
      },
      {
        latex: String.raw`K\left(t\right)=\begin{cases}\cos\frac{\pi t}2&t<1\\0&t\ge1\end{cases}`,
        options: { visible: false },
      },
      {
        latex: String.raw`M\left(t\right)=\begin{cases}0&t<2\\\sin\frac{\pi t}2&t\ge2\end{cases}`,
        options: { visible: false },
      },
      {
        latex: String.raw`N\left(t\right)=\begin{cases}-\sin\frac{\pi t}2&t<1\\-1&1\le t<2\\\cos\frac{\pi t}2&t\ge2\end{cases}`,
        options: { visible: false },
      },
      { latex: String.raw`\left(F\left(t\right),G\left(t\right),H\left(t\right)\right)`, options: { color: GRAY, lineWidth: 2, ...rng(['0', '3']) } },
      { latex: String.raw`\left(F\left(t\right),G\left(t\right),H\left(t\right)\right)`, options: { color: BLUE, lineWidth: 4, ...rng(['0', 's']) } },
      {
        latex: String.raw`\left(F\left(s\right)+0.8tK\left(s\right),G\left(s\right)+0.8tM\left(s\right),H\left(s\right)+0.8tN\left(s\right)\right)`,
        options: { color: RED, lineWidth: 5, ...rng(['0', '1']) },
      },
      {
        latex: String.raw`\left\{\left(F\left(k/4\right)+0.5tK\left(k/4\right),G\left(k/4\right)+0.5tM\left(k/4\right),H\left(k/4\right)+0.5tN\left(k/4\right)\right)\mid k\in\left\{0,1,2,3,4,5,6,7,8,9,10,11,12\right\},0\le t\le1\right\}`,
        options: { color: GRAY },
      },
    ],
  },
  {
    label: '紙を折って放物線を作る — 縁の点 (s, 0) を焦点 (0, 2) に重ねる折り目を s で動かすと、折り目の束が放物線 y = x²/4 + 1 を包む（s を ▶）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 4, xy: [-4, 4, -1.5, 5] },
    items: [
      { latex: String.raw`\operatorname{envelope}\left(sx-2y=\frac{s^2}{2}-2,s\right)`, options: { color: RED } },
      { latex: 's=1', param: 's', options: slider(-4, 4) },
      { latex: String.raw`sx-2y=\frac{s^2}{2}-2`, options: { color: BLUE } },
      { latex: 'y=0', options: { color: GRAY } },
      { latex: '\\left(0,2\\right)', options: { color: GREEN } },
      { latex: '\\left(s,0\\right)', options: { color: ORANGE } },
    ],
  },
  {
    label: '3 つの点から曲線を作る — 線分を同じ割合 s で分け続けると、最後の点が放物線の弧をなぞる（s を ▶。真ん中の点の高さ h で弧の高さが変わる）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 1.5, xy: [-0.4, 2.4, -0.4, 2.4] },
    items: [
      { latex: 's=0.4', param: 's', options: slider(0, 1) },
      { latex: 'h=2', param: 'h', options: slider(0.5, 2.4) },
      { latex: String.raw`\left(t,ht\right)\ \left(0\le t\le1\right)`, options: { color: BLUE, ...rng(['0', '1']) } },
      { latex: String.raw`\left(1+t,h\left(1-t\right)\right)`, options: { color: BLUE, ...rng(['0', '1']) } },
      { latex: String.raw`\left(\left(1-t\right)s+t\left(1+s\right),\left(1-t\right)sh+t\left(1-s\right)h\right)`, options: { color: GREEN, lineWidth: 4, ...rng(['0', '1']) } },
      { latex: String.raw`\left[\left(0,0\right),\left(1,h\right),\left(2,0\right)\right]`, options: { color: BLUE } },
      { latex: String.raw`\left[\left(s,hs\right),\left(1+s,h\left(1-s\right)\right)\right]`, options: { color: GREEN } },
      { latex: String.raw`\left(2t,2ht\left(1-t\right)\right)`, options: { color: RED, lineWidth: 3, ...rng(['0', '1']) } },
      { latex: String.raw`\left(2s,2hs\left(1-s\right)\right)`, options: { color: RED } },
    ],
  },
  {
    label: '平らな紙の平行線が球面で出会う — 紙を原点から球面へ写すと、平行線は大円になって赤道の同じ 2 点を通る（傾き m を ▶ で変えるとその 2 点が赤道を動く）',
    openFolder: true,
    play: 'm',
    view: { dims: 3, half: 1.5 },
    items: [
      { latex: 'm=1', param: 'm', options: slider(-3, 3) },
      { latex: 'x^2+y^2+z^2=1', options: { color: GRAY, opacity: 0.25 } },
      { latex: String.raw`\left(t,mt+\left[-3,-2,\ldots,3\right],1\right)`, options: { color: BLUE, lineWidth: 3, ...rng(['-3', '3']) } },
      {
        latex: String.raw`C\left(k,t\right)=\frac{\cos t}{\sqrt{1+m^2}}\left(1,m,0\right)+\frac{\sin t}{\sqrt{\left(1+m^2\right)\left(k^2+1+m^2\right)}}\left(km,-k,-1-m^2\right)`,
        options: { visible: false },
      },
      { latex: String.raw`C\left(-3,t\right)`, options: { color: RED, lineWidth: 3, ...rng(TWO_PI) } },
      { latex: String.raw`C\left(-2,t\right)`, options: { color: RED, lineWidth: 3, ...rng(TWO_PI) } },
      { latex: String.raw`C\left(-1,t\right)`, options: { color: RED, lineWidth: 3, ...rng(TWO_PI) } },
      { latex: String.raw`C\left(0,t\right)`, options: { color: RED, lineWidth: 3, ...rng(TWO_PI) } },
      { latex: String.raw`C\left(1,t\right)`, options: { color: RED, lineWidth: 3, ...rng(TWO_PI) } },
      { latex: String.raw`C\left(2,t\right)`, options: { color: RED, lineWidth: 3, ...rng(TWO_PI) } },
      { latex: String.raw`C\left(3,t\right)`, options: { color: RED, lineWidth: 3, ...rng(TWO_PI) } },
      {
        latex: String.raw`\left(\frac{1}{\sqrt{1+m^2}},\frac{m}{\sqrt{1+m^2}},0\right)`,
        options: { color: GREEN },
      },
    ],
  },
  {
    label: '中が空の球は、影では穴が見えず切ると見える — 厚さのある殻を真上から見た影（円板）と、高さ c で切った切り口（輪）を重ねる（c を ▶）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 2.5, xy: [-2.5, 2.5, -2.5, 2.5] },
    items: [
      { latex: 'c=0.4', param: 'c', options: slider(-2, 2) },
      { latex: String.raw`\left\{\left(x,y\right)\mid\exists s\in\left[-2,2\right],1\le x^2+y^2+s^2\le4\right\}`, options: { color: GRAY, opacity: 0.4 } },
      { latex: String.raw`1\le x^2+y^2+c^2\le4`, options: { color: BLUE } },
    ],
  },
]

// ---- 凸と不等式 ----
export const FV16B_CONVEX: Sample[] = [
  {
    label: '菱形の支持直線と極の点 — 向き a を回すと、菱形に接する直線の向きに対応する点が、極の正方形の縁をなぞる（a を ▶）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 2.5, xy: [-2.5, 2.5, -2.5, 2.5] },
    items: [
      { latex: 'a=0.5', param: 'a', options: slider(0, 6.28) },
      { latex: String.raw`\left|x\right|+\left|y\right|\le1`, options: { color: BLUE } },
      { latex: String.raw`\max\left(\left|x\right|,\left|y\right|\right)=1`, options: { color: GRAY } },
      {
        latex: String.raw`\left(\max\left(\left|\cos a\right|,\left|\sin a\right|\right)\cos a-t\sin a,\max\left(\left|\cos a\right|,\left|\sin a\right|\right)\sin a+t\cos a\right)`,
        options: { color: GREEN, ...rng(['-4', '4']) },
      },
      {
        latex: String.raw`\left(\frac{\cos a}{\max\left(\left|\cos a\right|,\left|\sin a\right|\right)},\frac{\sin a}{\max\left(\left|\cos a\right|,\left|\sin a\right|\right)}\right)`,
        options: { color: RED },
      },
    ],
  },
  {
    label: '3 つの半平面はどの 2 つも重なるのに全部は重ならない — c を下げて 0 を通ると共通部分が三角形として生まれる（c を ▶）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 4, xy: [-4, 4, -4, 4] },
    items: [
      { latex: 'c=1', param: 'c', options: slider(-1.5, 1.5) },
      { latex: String.raw`x\ge c`, options: { color: BLUE, opacity: 0.2 } },
      { latex: String.raw`-\frac12x+\frac{\sqrt3}{2}y\ge c`, options: { color: GREEN, opacity: 0.2 } },
      { latex: String.raw`-\frac12x-\frac{\sqrt3}{2}y\ge c`, options: { color: ORANGE, opacity: 0.2 } },
      {
        latex: String.raw`\left\{\left(x,y\right)\mid x\ge c,-\frac12x+\frac{\sqrt3}{2}y\ge c,-\frac12x-\frac{\sqrt3}{2}y\ge c\right\}`,
        options: { color: RED },
      },
    ],
  },
  {
    label: '正方形に半径 r の円板を足す — 角の丸い正方形の面積の平方根は、元の平方根と円板の平方根の和より大きい（ブルン・ミンコフスキー。r を ▶）',
    flat: true,
    openFolder: true,
    play: 'r',
    view: { dims: 3, half: 3, xy: [-3, 3, -3, 3] },
    items: [
      { latex: 'r=0.5', param: 'r', options: slider(0, 1.5) },
      { latex: String.raw`\sqrt{\max\left(\left|x\right|-1,0\right)^2+\max\left(\left|y\right|-1,0\right)^2}\le r`, options: { color: ORANGE } },
      { latex: String.raw`\max\left(\left|x\right|,\left|y\right|\right)\le1`, options: { color: BLUE } },
      { latex: String.raw`\sqrt{4+8r+\pi r^2}`, options: { color: ORANGE } },
      { latex: String.raw`2+\sqrt{\pi}\,r`, options: { color: BLUE } },
    ],
  },
  {
    label: '円の外の点から引く 2 本の接線 — 点 (p, q) から円へ接線を引くと、接点を結ぶ直線（極線）が見え、点が円の中へ入ると接線が消える（p を ▶）',
    flat: true,
    openFolder: true,
    play: 'p',
    view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
    items: [
      { latex: 'p=3', param: 'p', options: slider(0.2, 3.5) },
      { latex: 'q=1', param: 'q', options: slider(-2, 2) },
      { latex: 'x^2+y^2=1', options: { color: GRAY } },
      { latex: String.raw`\left(p,q\right)`, options: { color: RED } },
      { latex: 'px+qy=1', options: { color: GREEN } },
      {
        latex: String.raw`\frac{p-q\sqrt{p^2+q^2-1}}{p^2+q^2}x+\frac{q+p\sqrt{p^2+q^2-1}}{p^2+q^2}y=1`,
        options: { color: BLUE },
      },
      {
        latex: String.raw`\frac{p+q\sqrt{p^2+q^2-1}}{p^2+q^2}x+\frac{q-p\sqrt{p^2+q^2-1}}{p^2+q^2}y=1`,
        options: { color: BLUE },
      },
    ],
  },
]

// ---- 双曲幾何 ----
export const FV16B_HYPERBOLIC: Sample[] = [
  {
    label: '単位円での反転で円を写す — 円 C の中心 a を動かすと、像の円も動き、C が原点を通る a = 1 では直線になる（a を ▶）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 3, xy: [-3.5, 3.5, -3, 3] },
    items: [
      { latex: 'a=2', param: 'a', options: slider(0.3, 3) },
      { latex: 'x^2+y^2=1', options: { color: GRAY } },
      { latex: String.raw`\left(a+\cos t,\sin t\right)`, options: { color: BLUE, ...rng(TWO_PI) } },
      {
        latex: String.raw`\left(\frac{a+\cos t}{\left(a+\cos t\right)^2+\sin^2t},\frac{\sin t}{\left(a+\cos t\right)^2+\sin^2t}\right)`,
        options: { color: RED, ...rng(TWO_PI) },
      },
    ],
  },
  {
    label: '射影で長さも比も変わるのに複比は変わらない — 直線上の 4 点を点 (p, q) から別の直線へ写し、2 つの長さの比は動いても複比は 4/3 のまま（m を ▶）',
    flat: true,
    openFolder: true,
    play: 'm',
    view: { dims: 3, half: 4, xy: [-2.5, 5.5, -3, 4] },
    items: [
      { latex: 'p=0.5', param: 'p', options: slider(-2, 4) },
      { latex: 'q=3', param: 'q', options: slider(2, 4) },
      { latex: 'm=0.4', param: 'm', options: slider(-0.5, 0.8) },
      {
        latex: String.raw`X\left(k\right)=p+\frac{mp+1-q}{-1-q-m\left(k-p\right)}\left(k-p\right)`,
        options: { visible: false },
      },
      { latex: String.raw`\left(p,q\right)`, options: { color: RED } },
      { latex: String.raw`\left(p+t\left(\left[0,1,2,3\right]-p\right),q+t\left(-1-q\right)\right)`, options: { color: GRAY, lineWidth: 1, ...rng(['0', '1']) } },
      { latex: 'y=-1', options: { color: GRAY } },
      { latex: 'y=mx+1', options: { color: GRAY } },
      { latex: String.raw`\left[\left(0,-1\right),\left(1,-1\right),\left(2,-1\right),\left(3,-1\right)\right]`, options: { color: BLUE } },
      {
        latex: String.raw`\left[\left(X\left(0\right),mX\left(0\right)+1\right),\left(X\left(1\right),mX\left(1\right)+1\right),\left(X\left(2\right),mX\left(2\right)+1\right),\left(X\left(3\right),mX\left(3\right)+1\right)\right]`,
        options: { color: ORANGE },
      },
      { latex: String.raw`\frac{X\left(1\right)-X\left(0\right)}{X\left(2\right)-X\left(1\right)}`, options: { color: ORANGE } },
      {
        latex: String.raw`\frac{\left(X\left(0\right)-X\left(2\right)\right)\left(X\left(1\right)-X\left(3\right)\right)}{\left(X\left(0\right)-X\left(3\right)\right)\left(X\left(1\right)-X\left(2\right)\right)}`,
        options: { color: GREEN },
      },
    ],
  },
]

// ---- フラクタル（と敷き詰め） ----
export const FV16B_FRACTAL: Sample[] = [
  {
    label: '縮める率 q の区間をくり返す — q < 1/2 では区間の間にすき間が広がって次元が 1 より小さくなり、q = 1/2 でぴたりと [0, 1] を埋める（q を ▶。上から 1・2・3 段目の区間と、7 段目の点）',
    flat: true,
    openFolder: true,
    play: 'q',
    view: { dims: 3, half: 1.2, xy: [-0.1, 1.1, -0.35, 1.1] },
    items: [
      { latex: 'q=0.35', param: 'q', options: slider(0.2, 0.8) },
      { latex: String.raw`\left(\left(1-q\right)\left[0,1\right]+qt,0.9\right)`, options: { color: BLUE, lineWidth: 6, ...rng(['0', '1']) } },
      {
        latex: String.raw`\left(\left(1-q\right)\left(\left[0,1\right]+\left[0,1\right]q\right)+q^2t,0.7\right)`,
        options: { color: GREEN, lineWidth: 6, ...rng(['0', '1']) },
      },
      {
        latex: String.raw`\left(\left(1-q\right)\left(\left[0,1\right]+\left[0,1\right]q+\left[0,1\right]q^2\right)+q^3t,0.5\right)`,
        options: { color: ORANGE, lineWidth: 6, ...rng(['0', '1']) },
      },
      { latex: String.raw`T_1\left(x\right)=qx`, options: { visible: false } },
      { latex: String.raw`T_2\left(x\right)=qx+1-q`, options: { visible: false } },
      { latex: String.raw`\operatorname{ifs}\left(T_1,T_2,7\right)`, options: { color: RED } },
      { latex: String.raw`\min\left(1,\frac{\ln2}{-\ln q}\right)`, options: { color: RED } },
    ],
  },
  {
    label: '2 枚の鏡の間の万華鏡 — 鏡の角 π/n の n を増やすと像が 2n 個に増え、点 (p, q) をつかむと全部が一緒に動く（n を ▶）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 2.5, xy: [-2.5, 2.5, -2.5, 2.5] },
    items: [
      { latex: 'n=5', param: 'n', options: slider(2, 9, 1) },
      { latex: 'p=1.8', param: 'p', options: slider(-2, 2) },
      { latex: 'q=0.4', param: 'q', options: slider(-2, 2) },
      { latex: String.raw`y\cos\frac\pi n\le x\sin\frac\pi n,y\ge0`, options: { color: GREEN, opacity: 0.15 } },
      { latex: String.raw`\left(t,0\right)`, options: { color: GRAY, ...rng(['-4', '4']) } },
      { latex: String.raw`\left(t\cos\frac{1\pi}{n},t\sin\frac{1\pi}{n}\right)`, options: { color: GRAY, ...rng(['-4', '4']) } },
      { latex: String.raw`\left(t\cos\frac{2\pi}{n},t\sin\frac{2\pi}{n}\right)`, options: { color: GRAY, ...rng(['-4', '4']) } },
      { latex: String.raw`\left(t\cos\frac{3\pi}{n},t\sin\frac{3\pi}{n}\right)`, options: { color: GRAY, ...rng(['-4', '4']) } },
      { latex: String.raw`\left(t\cos\frac{4\pi}{n},t\sin\frac{4\pi}{n}\right)`, options: { color: GRAY, ...rng(['-4', '4']) } },
      { latex: String.raw`\left(t\cos\frac{5\pi}{n},t\sin\frac{5\pi}{n}\right)`, options: { color: GRAY, ...rng(['-4', '4']) } },
      { latex: String.raw`\left(t\cos\frac{6\pi}{n},t\sin\frac{6\pi}{n}\right)`, options: { color: GRAY, ...rng(['-4', '4']) } },
      { latex: String.raw`\left(t\cos\frac{7\pi}{n},t\sin\frac{7\pi}{n}\right)`, options: { color: GRAY, ...rng(['-4', '4']) } },
      { latex: String.raw`\left(t\cos\frac{8\pi}{n},t\sin\frac{8\pi}{n}\right)`, options: { color: GRAY, ...rng(['-4', '4']) } },
      { latex: String.raw`\left(p,q\right)`, options: { color: RED } },
      { latex: String.raw`\left(p+iq\right)e^{2\pi i\left[0,1,\ldots,8\right]/n}`, options: { color: BLUE } },
      { latex: String.raw`\left(p-iq\right)e^{2\pi i\left[0,1,\ldots,8\right]/n}`, options: { color: ORANGE } },
    ],
  },
]
