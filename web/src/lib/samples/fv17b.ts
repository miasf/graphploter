// 文書 25 の FV17b: 数論・確率・力学系・物理・応用・ゲーム・画像のサンプル（動かす・比べると考え方が見えるもの）。
// 欄ごとの配列にして、samples.ts の「常微分方程式」、samples/numberTheory.ts・probability.ts・physics.ts・applied.ts・discrete.ts・numerics.ts の
// 終わりへ 1 行ずつ差し込む。どの例も ▶（再生するスライダー）を持つ。題名は自分たちの言葉で（文書 23 の 2.5）
import type { Sample } from '../samples'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'
const BLACKISH = '#333333'

export const FV17B_NUMBER: Sample[] = [
  {
    label: '中国の剰余定理（3 と 5 で割った余りの組）',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 4, xy: [-2.5, 4.5, -0.8, 5.5] },
    items: [
      { latex: 'N=1', param: 'N', options: slider(1, 18, 1) },
      { latex: 'p=3', param: 'p', options: slider(2, 5, 1) },
      { latex: 'q=5', param: 'q', options: slider(2, 7, 1) },
      { latex: String.raw`\left\{\left(\operatorname{mod}\left(k,p\right),\left\lfloor\frac{k-1}p\right\rfloor\right)\mid k\in\mathbb{N},k\le pq\right\}`, options: { color: GRAY, lineWidth: 2 } },
      {
        latex: String.raw`\left\{\left(\operatorname{mod}\left(n,p\right),\operatorname{mod}\left(n,q\right)\right)\mid n\in\mathbb{N},n\le N\right\}`,
        options: { color: BLUE, lineWidth: 5 },
      },
      {
        latex: String.raw`\left\{\left(\operatorname{mod}\left(n,p\right),\operatorname{mod}\left(n,q\right)\right)\mid n\in\mathbb{N},N\le n,n\le N\right\}`,
        options: { color: RED, lineWidth: 8 },
      },
    ],
  },
  {
    label: '13 を法とする累乗と原始根',
    flat: true,
    openFolder: true,
    play: 'g',
    view: { dims: 3, half: 1.4 },
    items: [
      { latex: 'g=2', param: 'g', options: slider(2, 12, 1) },
      { latex: 'b_0=1', options: { visible: false } },
      { latex: String.raw`b_{n+1}=\operatorname{mod}\left(gb_n,13\right)`, options: { visible: false } },
      { latex: String.raw`c_n=e^{\frac{2\pi ib_n}{13}}`, options: { visible: false } },
      { latex: String.raw`\operatorname{orbit}\left(c_0,12\right)`, options: { color: RED } },
      {
        latex: String.raw`\left\{\left(\cos\frac{2\pi k}{13},\sin\frac{2\pi k}{13}\right)\mid k\in\mathbb{N},1\le k,k\le12\right\}`,
        options: { color: GRAY },
      },
    ],
  },
  {
    label: '円周の回転の軌道（有理数と無理数の回転角）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 3, xy: [-2.8, 4.4, -1.6, 1.6] },
    items: [
      { latex: 'a=0.375', param: 'a', options: slider(0.37, 0.405, 0.0025) },
      { latex: String.raw`\left(-1.5+\cos t,\sin t\right)`, options: { color: GRAY } },
      {
        latex: String.raw`\left\{\left(-1.5+\cos\left(2\pi na\right),\sin\left(2\pi na\right)\right)\mid n\in\mathbb{N},n\le60\right\}`,
        options: { color: RED },
      },
      {
        latex: String.raw`\left\{\left(\frac n{15},2\operatorname{mod}\left(na,1\right)-1\right)\mid n\in\mathbb{N},n\le60\right\}`,
        options: { color: BLUE },
      },
    ],
  },
]

export const FV17B_PROBABILITY: Sample[] = [
  {
    label: '条件付き期待値（2 区間ごとの平均と全体の平均）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 5, xy: [-3, 7, -0.6, 8.6] },
    items: [
      { latex: 's=0', param: 's', options: slider(0, 1) },
      { latex: String.raw`\left\{\left(x,y\right)\mid0\le x\le1,0\le y\le1+s\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid1\le x\le2,0\le y\le3-s\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid2\le x\le3,0\le y\le4+2s\right\}`, options: { color: RED } },
      { latex: String.raw`\left\{\left(x,y\right)\mid3\le x\le4,0\le y\le8-2s\right\}`, options: { color: RED } },
      { latex: 'y=4', options: { color: BLACKISH } },
    ],
  },
  {
    label: 'ベイズ推定（事前分布の違いと事後分布）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 0.7, xy: [-0.15, 1.15, -0.08, 1.12] },
    items: [
      { latex: 'n=0', param: 'n', options: slider(0, 100, 1) },
      {
        latex: String.raw`y=\frac{x^{0.7n}\left(1-x\right)^{0.3n}}{8\operatorname{beta}\left(0.7n+1,0.3n+1\right)}\mathbf{1}_{\left[0,1\right]}\left(x\right)`,
        options: { color: RED },
      },
      {
        latex: String.raw`y=\frac{x^{0.7n+14}\left(1-x\right)^{0.3n+14}}{8\operatorname{beta}\left(0.7n+15,0.3n+15\right)}\mathbf{1}_{\left[0,1\right]}\left(x\right)`,
        options: { color: BLUE },
      },
      { latex: 'x=0.7', options: { color: GRAY } },
    ],
  },
  {
    label: 'ド・モアブル–ラプラスの定理（二項分布の標準化）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 4, xy: [-4, 4, -0.4, 5] },
    items: [
      { latex: 'n=3', param: 'n', options: slider(1, 60, 1) },
      { latex: 'p=0.2', param: 'p', options: slider(0.1, 0.9) },
      { latex: String.raw`y=\frac{10}{\sqrt{2\pi}}e^{-\frac{x^2}2}`, options: { color: GRAY } },
      {
        latex: String.raw`\left\{\left(\frac{k-np}{\sqrt{np\left(1-p\right)}},10\sqrt{np\left(1-p\right)}\binom nkp^k\left(1-p\right)^{n-k}\right)\mid k\in\mathbb{Z},0\le k,k\le n\right\}`,
        options: { color: RED },
      },
    ],
  },
  {
    label: '2 つの正規分布の補間（輸送と混合）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 4.5, xy: [-4.5, 5.5, -0.5, 4] },
    items: [
      { latex: 's=0', param: 's', options: slider(0, 1) },
      { latex: String.raw`g\left(x,m,d\right)=\frac{4}{d\sqrt{2\pi}}e^{-\frac{\left(x-m\right)^2}{2d^2}}`, options: { visible: false } },
      { latex: String.raw`y=g\left(x,4s-2,\frac{1+s}2\right)`, options: { color: RED, lineWidth: 4 } },
      { latex: String.raw`y=\left(1-s\right)g\left(x,-2,\frac12\right)+sg\left(x,2,1\right)`, options: { color: BLUE } },
    ],
  },
  {
    label: '2 倍写像の逆像と長さの保存（mod(2x, 1)）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 0.7, xy: [-0.2, 1.2, -0.1, 1.1] },
    items: [
      { latex: 'c=0.1', param: 'c', options: slider(0, 0.7) },
      { latex: String.raw`\left\{\left(x,y\right)\mid0\le x\le1,c\le y\le c+0.3\right\}`, options: { color: GRAY } },
      { latex: String.raw`\left\{\left(x,y\right)\mid c\le2x\le c+0.3,0\le y\le2x\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid c\le2x-1\le c+0.3,0\le y\le2x-1\right\}`, options: { color: ORANGE } },
      { latex: String.raw`y=\operatorname{mod}\left(2x,1\right)\left\{0\le x\le1\right\}`, options: { color: RED } },
    ],
  },
]

export const FV17B_ODE: Sample[] = [
  {
    label: '超臨界ホップ分岐（安定なリミットサイクルの出現）',
    flat: true,
    openFolder: true,
    play: 'm',
    view: { dims: 3, half: 1.8 },
    items: [
      { latex: 'm=0.6', param: 'm', options: slider(-0.5, 1) },
      {
        latex: String.raw`x'=mx-y-x\left(x^2+y^2\right),\ y'=x+my-y\left(x^2+y^2\right)`,
        options: { color: RED, ranges: { t: ['0', '40'] }, ode: { init: ['0.1', '0'] } },
      },
      {
        latex: String.raw`x'=mx-y-x\left(x^2+y^2\right),\ y'=x+my-y\left(x^2+y^2\right)`,
        options: { color: BLUE, ranges: { t: ['0', '40'] }, ode: { init: ['1.7', '0'] } },
      },
      { latex: 'x^2+y^2=m', options: { color: GRAY, lineWidth: 5 } },
    ],
  },
  {
    label: 'サドルノード分岐（平衡点の合体と消滅）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 3, xy: [-0.3, 7, -2.6, 2.6] },
    items: [
      { latex: 'c=1', param: 'c', options: slider(-0.6, 1.5) },
      {
        latex: String.raw`x'=1,\ y'=c-y^2`,
        options: { color: BLUE, ranges: { t: ['0', '8'] }, ode: { init: ['0', '\\left[-1.1,-0.7,-0.3,0.3,1,2\\right]'] } },
      },
      { latex: String.raw`y=\sqrt c`, options: { color: GREEN, lineWidth: 4 } },
      { latex: String.raw`y=-\sqrt c`, options: { color: RED, lineWidth: 4 } },
    ],
  },
]

export const FV17B_PHYSICS: Sample[] = [
  {
    label: 'ミンコフスキー図とローレンツ変換',
    flat: true,
    openFolder: true,
    play: 'beta',
    view: { dims: 3, half: 3 },
    items: [
      { latex: String.raw`\beta=0`, param: 'beta', options: slider(0, 0.8) },
      { latex: String.raw`\frac{x-\beta y}{\sqrt{1-\beta^2}}=\left[-2,-1,0,1,2\right]`, options: { color: BLUE, lineWidth: 1.5 } },
      { latex: String.raw`\frac{y-\beta x}{\sqrt{1-\beta^2}}=\left[-2,-1,0,1,2\right]`, options: { color: RED, lineWidth: 1.5 } },
      { latex: String.raw`y^2-x^2=1`, options: { color: GREEN, lineWidth: 4 } },
      { latex: String.raw`y^2=x^2`, options: { color: GRAY, lineWidth: 4 } },
      { latex: String.raw`\left(\frac{\beta}{\sqrt{1-\beta^2}},\frac1{\sqrt{1-\beta^2}}\right)`, options: { color: BLACKISH, lineWidth: 7 } },
    ],
  },
  {
    label: '量子状態の重ね合わせと確率密度（無限井戸）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 1, xy: [-0.4, 1.4, -0.15, 1.7] },
    items: [
      { latex: 's=0', param: 's', options: slider(0, 0.8488) },
      { latex: String.raw`F\left(x\right)=e^{-i\pi^2s/2}\sin\left(\pi x\right)+e^{-2i\pi^2s}\sin\left(2\pi x\right)`, options: { visible: false } },
      { latex: String.raw`y=\frac12\left|F\left(x\right)\right|^2\left\{0\le x\le1\right\}`, options: { color: BLUE, lineWidth: 4 } },
      { latex: String.raw`y=\sin^2\left(\pi x\right)\left\{0\le x\le1\right\}`, options: { color: GRAY } },
      { latex: String.raw`y=\sin^2\left(2\pi x\right)\left\{0\le x\le1\right\}`, options: { color: GRAY } },
      { latex: String.raw`\left(\frac12-\frac{16}{9\pi^2}\cos\frac{3\pi^2s}2,0\right)`, options: { color: RED, lineWidth: 7 } },
    ],
  },
  {
    label: '量子ビットの測定確率（ブロッホ球）',
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 1.3 },
    items: [
      { latex: 'a=1', param: 'a', options: slider(0, 3.1416) },
      { latex: 'x^2+y^2+z^2=1', options: { color: GRAY, opacity: 0.2 } },
      { latex: String.raw`\left(t\sin a,0,t\cos a\right)\ \left(0\le t\le1\right)`, options: { color: BLACKISH, lineWidth: 5 } },
      { latex: String.raw`\left(\sin a\cos t,\sin a\sin t,\cos a\right)`, options: { color: BLACKISH, lineWidth: 1.5 } },
      { latex: String.raw`\left(0,0,-1+t\left(1+\cos a\right)\right)\ \left(0\le t\le1\right)`, options: { color: RED, lineWidth: 8 } },
      { latex: String.raw`\left(0,0,\cos a+t\left(1-\cos a\right)\right)\ \left(0\le t\le1\right)`, options: { color: BLUE, lineWidth: 8 } },
    ],
  },
  {
    label: 'フェルマーの原理と光の反射',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 2.5, xy: [-0.9, 3.9, -2.4, 2.4] },
    items: [
      { latex: 'a=0.2', param: 'a', options: slider(0, 3) },
      { latex: String.raw`\left(at,1-t\right)\ \left(0\le t\le1\right)`, options: { color: BLUE, lineWidth: 4 } },
      { latex: String.raw`\left(a+\left(3-a\right)t,2t\right)\ \left(0\le t\le1\right)`, options: { color: BLUE, lineWidth: 4 } },
      { latex: String.raw`y=0\left\{-0.5\le x\le3.5\right\}`, options: { color: BLACKISH, lineWidth: 5 } },
      { latex: String.raw`L\left(x\right)=2\left(\sqrt{x^2+1}+\sqrt{\left(x-3\right)^2+4}-\sqrt{18}\right)-2`, options: { visible: false } },
      { latex: String.raw`y=L\left(x\right)\left\{-0.3\le x\le3\right\}`, options: { color: RED } },
      { latex: String.raw`\left(a,L\left(a\right)\right)`, options: { color: RED, lineWidth: 7 } },
    ],
  },
]

export const FV17B_APPLIED: Sample[] = [
  {
    label: 'ロトカ–ヴォルテラ方程式と捕獲の影響',
    flat: true,
    openFolder: true,
    play: 'h',
    view: { dims: 3, half: 2, xy: [-0.3, 3, -0.2, 2.3] },
    items: [
      { latex: 'h=0', param: 'h', options: slider(0, 0.6) },
      {
        latex: String.raw`x'=x\left(1-y\right),\ y'=y\left(x-1\right)`,
        options: { color: GRAY, ranges: { t: ['0', '8'] }, ode: { init: ['2', '1'] } },
      },
      {
        latex: String.raw`x'=x\left(1-y\right)-hx,\ y'=y\left(x-1\right)-hy`,
        options: { color: BLUE, ranges: { t: ['0', '12'] }, ode: { init: ['2', '1'] } },
      },
      { latex: '(1,1)', options: { color: GRAY, lineWidth: 7 } },
      { latex: String.raw`\left(1+h,1-h\right)`, options: { color: RED, lineWidth: 7 } },
    ],
  },
]

export const FV17B_NUMERICS: Sample[] = [
  {
    label: 'ラドン変換とサイノグラム（2 つの円板の射影）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 2.6, xy: [-2.4, 2.4, -0.2, 4.6] },
    items: [
      { latex: 's=0', param: 's', options: slider(0, 3.1416) },
      {
        latex: String.raw`\left(0.5\cos s+u\cos v,3.4-0.5\sin s+u\sin v\right)`,
        options: { color: BLUE, grid: { enabled: false, x: 1, y: 1, z: 0, u: 1, v: 1, w: 1, width: 1 }, ranges: { u: ['0', '\\sqrt{0.2}'], v: ['0', '2\\pi'] } },
      },
      {
        latex: String.raw`\left(-0.6\cos s+0.4\sin s+u\cos v,3.4+0.6\sin s+0.4\cos s+u\sin v\right)`,
        options: { color: GREEN, grid: { enabled: false, x: 1, y: 1, z: 0, u: 1, v: 1, w: 1, width: 1 }, ranges: { u: ['0', '\\sqrt{0.1}'], v: ['0', '2\\pi'] } },
      },
      {
        latex: String.raw`z=2\sqrt{\max\left(0,0.2-\left(x-0.5\cos1.5y\right)^2\right)}+2\sqrt{\max\left(0,0.1-\left(x+0.6\cos1.5y-0.4\sin1.5y\right)^2\right)}\left\{-1.2\le x\le1.2,0\le y\le\frac{2\pi}3\right\}`,
        options: { heightColor: 'viridis' },
      },
      { latex: String.raw`y=\frac{2s}3\left\{-1.2\le x\le1.2\right\}`, options: { color: RED, lineWidth: 4 } },
    ],
  },
]

export const FV17B_DISCRETE: Sample[] = [
  {
    label: '混合戦略とマクシミン戦略（零和ゲーム）',
    flat: true,
    openFolder: true,
    play: 'p',
    view: { dims: 3, half: 1, xy: [-0.4, 1.4, -0.15, 1.6] },
    items: [
      { latex: 'p=0.1', param: 'p', options: slider(0, 1) },
      { latex: 'a=2', param: 'a', options: slider(0.5, 4) },
      { latex: String.raw`y=ax\left\{0\le x\le1\right\}`, options: { color: BLUE } },
      { latex: String.raw`y=1-x\left\{0\le x\le1\right\}`, options: { color: ORANGE } },
      { latex: String.raw`y=\min\left(ax,1-x\right)\left\{0\le x\le1\right\}`, options: { color: BLACKISH, lineWidth: 5 } },
      { latex: String.raw`\left(\frac1{a+1},\frac a{a+1}\right)`, options: { color: GREEN, lineWidth: 8 } },
      { latex: String.raw`\left(p,\min\left(ap,1-p\right)\right)`, options: { color: RED, lineWidth: 8 } },
    ],
  },
  {
    label: '可算無限集合の番号付け（カントールの対関数）',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 5, xy: [-1.5, 10.5, -1, 8.6] },
    items: [
      { latex: 'N=1', param: 'N', options: slider(1, 44, 1) },
      { latex: 'p_0=0', options: { visible: false } },
      { latex: 'q_0=0', options: { visible: false } },
      { latex: String.raw`p_{n+1}=\begin{cases}p_n+q_n+1&p_n=0\\p_n-1&p_n>0\end{cases}`, options: { visible: false } },
      { latex: String.raw`q_{n+1}=\begin{cases}0&p_n=0\\q_n+1&p_n>0\end{cases}`, options: { visible: false } },
      { latex: String.raw`\left\{\left(\operatorname{mod}\left(k,11\right),\left\lfloor\frac{k-1}{11}\right\rfloor\right)\mid k\in\mathbb{N},k\le99\right\}`, options: { color: GRAY, lineWidth: 2 } },
      { latex: String.raw`\left\{\left(n-1,0\right)\mid n\in\mathbb{N},n\le N+1\right\}`, options: { color: BLUE, lineWidth: 8 } },
      { latex: String.raw`\operatorname{orbit}\left(p_0,q_0,N\right)`, options: { color: RED } },
    ],
  },
]
