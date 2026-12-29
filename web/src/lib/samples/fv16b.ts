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
    label: '球座標の体積要素（平行六面体による近似）',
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
    label: '指数写像のヤコビアン（長方形と扇形の帯）',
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
    label: 'ティソーの指示楕円（正積円筒図法とメルカトル図法）',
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
    label: '円錐と平面の交線（正射影と離心率）',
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
    label: '平面から円柱面への等長変形',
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
    label: '双曲放物面の法曲率と曲率円',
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
    label: '円柱面の測地線（2 点を結ぶらせん）',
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
    label: '球面上の平行移動（球面三角形とホロノミー）',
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
    label: '放物線の折り紙作図（折り目の包絡線）',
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
    label: '2次ベジェ曲線（線分の内分による作図）',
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
    label: '中心射影による平行線の像（球面上の大円）',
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
]

// ---- 凸と不等式 ----
export const FV16B_CONVEX: Sample[] = [
  {
    label: '菱形の極集合と支持直線',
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
    label: 'ヘリーの定理（3 つの半平面の共通部分）',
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
    label: 'ブルン–ミンコフスキーの不等式（正方形と円板）',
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
    label: '円の極線と接線（円外の点から引く 2 本の接線）',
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
    label: '円に関する反転（単位円と、像が直線になる円）',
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
    label: '複比の不変性（点を中心とする射影）',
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
    label: '自己相似集合の相似次元（縮小率 q の区間）',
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
    label: '万華鏡と二面体群（角 π/n の 2 枚の鏡）',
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
