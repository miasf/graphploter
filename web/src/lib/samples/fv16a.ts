// 文書 25 の FV16a: 測度・積分・極限・点集合位相のサンプル（動かす・比べると考え方が見えるもの）。
// 欄ごとの配列にして、samples.ts の「測度とルベーグ積分」「極限」「点集合位相」「座標系」「論理」「数値計算と信号」の終わりへ 1 行ずつ差し込む。
// どの例も ▶（再生するスライダー）か、2 つの図の重ね合わせを持つ。題名は自分たちの言葉で（文書 23 の 2.5）
import type { Sample } from '../samples'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'

export const FV16A_MEASURE: Sample[] = [
  {
    label: 'ルベーグ積分の近似（値の範囲の分割）',
    flat: true,
    openFolder: true,
    play: 'm',
    view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
    items: [
      { latex: 'm=4', param: 'm', options: slider(1, 16, 1) },
      { latex: String.raw`f\left(x\right)=x^2`, options: { color: GRAY } },
      { latex: String.raw`y_k=\frac{k}{m}`, options: { visible: false } },
      { latex: String.raw`\Delta=\left\{y_k\right\}_{k=0}^{m}`, options: { visible: false } },
      { latex: String.raw`\sum_{k=1}^{m}y_{k-1}\,\lambda\left(f^{-1}\left([y_{k-1},y_k)\right)\cap\left[0,1\right]\right)`, options: { color: BLUE } },
      { latex: String.raw`\int_{\left[0,1\right]}f\,d\lambda`, options: { color: RED, visible: false } },
    ],
  },
  {
    label: 'ジョルダン測度（円の内側と外側からの近似）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 1.5, xy: [-1.5, 1.5, -1.5, 1.5] },
    items: [
      { latex: 'n=3', param: 'n', options: slider(1, 14, 1) },
      {
        latex: String.raw`\left\{\left(x,y\right)\mid\max\left(\left|\lfloor nx\rfloor\right|,\left|\lfloor nx\rfloor+1\right|\right)^2+\max\left(\left|\lfloor ny\rfloor\right|,\left|\lfloor ny\rfloor+1\right|\right)^2\le n^2\right\}`,
        options: { color: BLUE },
      },
      {
        latex: String.raw`\left\{\left(x,y\right)\mid\max\left(\lfloor nx\rfloor,-\lfloor nx\rfloor-1,0\right)^2+\max\left(\lfloor ny\rfloor,-\lfloor ny\rfloor-1,0\right)^2<n^2\right\}`,
        options: { color: ORANGE },
      },
      { latex: 'x^2+y^2=1', options: { color: RED } },
      {
        latex: String.raw`4\sum_{i=0}^{n-1}\sum_{j=0}^{n-1}\mathbf{1}_{\left[0,n^2\right]}\left(\left(i+1\right)^2+\left(j+1\right)^2\right)\frac1{n^2}`,
        options: { color: BLUE },
      },
      {
        latex: String.raw`4\sum_{i=0}^{n-1}\sum_{j=0}^{n-1}\mathbf{1}_{\left[0,n^2\right)}\left(i^2+j^2\right)\frac1{n^2}`,
        options: { color: ORANGE },
      },
    ],
  },
  {
    label: '可算集合のルベーグ測度（点 1/k の被覆）',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 1.2, xy: [-0.15, 1.25, -0.5, 1.3] },
    items: [
      { latex: 'c=0.5', param: 'c', options: slider(0.05, 1) },
      { latex: 'N=4', param: 'N', options: slider(1, 12, 1) },
      { latex: String.raw`\lambda\left(\bigcup_{k=1}^{N}\left(\frac1k-\frac{c}{2^{k+1}},\frac1k+\frac{c}{2^{k+1}}\right)\right)`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(\frac1k,0\right)\mid k\in\mathbb{Z},1\le k\le N\right\}`, options: { color: RED } },
      { latex: String.raw`\sum_{k=1}^{N}\frac{c}{2^k}`, options: { color: GREEN } },
      { latex: String.raw`\lambda\left(\left\{\frac1k\mid k\in\mathbb{N}\right\}\right)`, options: { color: RED } },
    ],
  },
  {
    label: 'トマエ関数の点（分母 N 以下の既約分数）',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 1.2, xy: [-0.1, 1.1, -0.1, 1.1] },
    items: [
      { latex: 'N=3', param: 'N', options: slider(1, 16, 1) },
      {
        latex: String.raw`\left\{\left(\frac pq,\frac1q\right)\mid p\in\mathbb{Z},q\in\mathbb{Z},1\le q\le N,0\le p\le q,\gcd\left(p,q\right)=1\right\}`,
        options: { color: BLUE },
      },
      { latex: String.raw`y=\frac1{N+1}`, options: { color: RED } },
    ],
  },
  {
    label: '測度収束と各点収束の違い（幅の縮む箱の列）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 10, xy: [-0.5, 9, -0.5, 17] },
    items: [
      { latex: 'n=3', param: 'n', options: slider(1, 4, 1) },
      {
        latex: String.raw`\left\{\left(x,y\right)\mid\frac{\lfloor y\rfloor-2^{\lfloor\log_2\lfloor y\rfloor\rfloor}}{2^{\lfloor\log_2\lfloor y\rfloor\rfloor}}\le\frac x8<\frac{\lfloor y\rfloor+1-2^{\lfloor\log_2\lfloor y\rfloor\rfloor}}{2^{\lfloor\log_2\lfloor y\rfloor\rfloor}},1\le y<2^n\right\}`,
        options: { color: BLUE },
      },
    ],
  },
  {
    label: '分布関数の分解（絶対連続・離散・特異連続）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
    items: [
      { latex: 'a=0.34', param: 'a', options: slider(0, 0.67) },
      { latex: 'b=0.33', param: 'b', options: slider(0, 0.5) },
      {
        latex: String.raw`C\left(x\right)=\sum_{k=1}^{8}\frac{\min\left(1,\operatorname{mod}\left(\lfloor3^kx\rfloor,3\right)\right)}{2^k}\prod_{j=1}^{k-1}\left|\operatorname{mod}\left(\lfloor3^jx\rfloor,3\right)-1\right|`,
        options: { visible: false },
      },
      { latex: String.raw`y=x\left\{0\le x\le1\right\}`, options: { color: BLUE } },
      { latex: String.raw`y=\mathbf{1}_{[\frac12,\infty)}\left(x\right)\left\{0\le x\le1\right\}`, options: { color: GREEN } },
      { latex: String.raw`y=C\left(x\right)\left\{0\le x<1\right\}`, options: { color: ORANGE } },
      {
        latex: String.raw`y=ax+b\mathbf{1}_{[\frac12,\infty)}\left(x\right)+\left(1-a-b\right)C\left(x\right)\left\{0\le x<1\right\}`,
        options: { color: RED },
      },
    ],
  },
  {
    label: 'カントール関数の構成（中央の 3 分の 1 の反復）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
    items: [
      { latex: 'n=1', param: 'n', options: slider(0, 5, 1) },
      {
        latex: String.raw`C\left(x\right)=\sum_{k=1}^{n}\frac{\min\left(1,\operatorname{mod}\left(\lfloor3^kx\rfloor,3\right)\right)}{2^k}\prod_{j=1}^{k-1}\left|\operatorname{mod}\left(\lfloor3^jx\rfloor,3\right)-1\right|+\frac1{2^n}\operatorname{mod}\left(3^nx,1\right)\prod_{j=1}^{n}\left|\operatorname{mod}\left(\lfloor3^jx\rfloor,3\right)-1\right|`,
        options: { visible: false },
      },
      { latex: String.raw`y=C\left(x\right)\left\{0\le x<1\right\}`, options: { color: RED } },
      { latex: String.raw`y=x\left\{0\le x\le1\right\}`, options: { color: GRAY } },
    ],
  },
]

export const FV16A_LIMIT: Sample[] = [
  {
    label: 'はさみうちによる2変数関数の極限',
    openFolder: true,
    play: 'r',
    view: { dims: 3, half: 2 },
    items: [
      { latex: 'r=1.2', param: 'r', options: slider(0.05, 1.8) },
      { latex: String.raw`z=\frac{xy}{\sqrt{x^2+y^2}}`, options: { color: BLUE } },
      { latex: String.raw`\left(r\cos t,r\sin t,\frac r2\sin2t\right)`, options: { color: RED } },
      { latex: String.raw`\left(r\cos t,r\sin t,\frac r2\right)`, options: { color: GREEN } },
      { latex: String.raw`\left(r\cos t,r\sin t,-\frac r2\right)`, options: { color: GREEN } },
    ],
  },
  {
    label: '関数列 xⁿ の一様収束（端点の近くを除く区間）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 1.2, xy: [-0.1, 1.1, -0.1, 1.1] },
    items: [
      { latex: 'n=3', param: 'n', options: slider(1, 40, 1) },
      { latex: String.raw`\delta=0.2`, param: 'delta', options: slider(0.02, 0.6) },
      { latex: String.raw`y=x^n\left\{0\le x\le1\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid1-\delta<x\le1,0\le y\le1\right\}`, options: { color: GRAY } },
      { latex: String.raw`y=\left(1-\delta\right)^n\left\{0\le x\le1-\delta\right\}`, options: { color: RED } },
      { latex: String.raw`\left(1-\delta\right)^n`, options: { color: RED } },
    ],
  },
  {
    label: 'ゼータ関数の級数の収束（項数 N と部分和）',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 5, xy: [-1, 6, -1, 8] },
    items: [
      { latex: 'N=4', param: 'N', options: slider(1, 40, 1) },
      { latex: String.raw`y=\sum_{n=1}^Nn^{-x}`, options: { color: RED } },
      { latex: String.raw`y=\zeta\left(x\right)`, options: { color: BLUE } },
    ],
  },
  {
    label: 'ε–N 論法（4/n の最小の番号 N と床関数）',
    flat: true,
    openFolder: true,
    play: 'varepsilon',
    view: { dims: 3, half: 6, xy: [-1, 13, -5, 5] },
    items: [
      { latex: String.raw`\varepsilon=1.5`, param: 'varepsilon', options: slider(0.35, 3) },
      { latex: String.raw`a_n=\frac4n`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid x\ge\left\lfloor\frac4{\varepsilon}\right\rfloor+1,\left|y\right|<\varepsilon\right\}`, options: { color: GREEN } },
      { latex: String.raw`\left\lfloor\frac4{\varepsilon}\right\rfloor+1`, options: { color: RED } },
    ],
  },
  {
    label: 'コーシーの主値（1/x の積分と 0 の除き方）',
    flat: true,
    openFolder: true,
    play: 'delta',
    view: { dims: 3, half: 4, xy: [-1.2, 1.2, -4, 4] },
    items: [
      { latex: String.raw`\varepsilon=0.2`, param: 'varepsilon', options: slider(0.05, 0.9) },
      { latex: String.raw`\delta=0.4`, param: 'delta', options: slider(0.05, 0.9) },
      { latex: String.raw`\left\{\left(x,y\right)\mid\varepsilon\le x\le1,0\le y\le\frac1x\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid-1\le x\le-\delta,\frac1x\le y\le0\right\}`, options: { color: ORANGE } },
      { latex: String.raw`y=\frac1x`, options: { color: GRAY } },
      { latex: String.raw`\int_\varepsilon^1\frac1xdx+\int_{-1}^{-\delta}\frac1xdx`, options: { color: RED } },
      { latex: String.raw`\ln\frac{\delta}{\varepsilon}`, options: { color: GREEN } },
    ],
  },
  {
    label: 'ガブリエルのラッパ（有限の体積と無限の表面積）',
    flat: true,
    openFolder: true,
    play: 'R',
    view: { dims: 3, half: 10, xy: [0, 18, -1, 19] },
    items: [
      { latex: 'R=3', param: 'R', options: slider(1, 17) },
      { latex: String.raw`y=\int_1^x\frac{\pi}{t^2}dt\left\{x\ge1\right\}`, options: { color: BLUE } },
      { latex: String.raw`y=\int_1^x\frac{2\pi}{t}\sqrt{1+\frac1{t^4}}dt\left\{x\ge1\right\}`, options: { color: ORANGE } },
      { latex: String.raw`y=\pi`, options: { color: GRAY } },
      { latex: String.raw`\left(R,\int_1^R\frac{\pi}{t^2}dt\right)`, options: { color: BLUE } },
      { latex: String.raw`\left(R,\int_1^R\frac{2\pi}{t}\sqrt{1+\frac1{t^4}}dt\right)`, options: { color: ORANGE } },
    ],
  },
]

export const FV16A_TOPOLOGY: Sample[] = [
  {
    label: '非連結な集合（中央の帯を除いた円板）',
    flat: true,
    openFolder: true,
    play: 'p',
    view: { dims: 3, half: 1.5 },
    items: [
      { latex: 'g=0.1', param: 'g', options: slider(0, 0.6) },
      { latex: 'p=0', param: 'p', options: slider(-1, 1) },
      { latex: String.raw`\left\{\left(x,y\right)\mid x^2+y^2\le1,\left|x\right|\ge g\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left(p,0.5\right)`, options: { color: RED } },
      { latex: String.raw`\left(p,0.5\right)\in\left\{\left(x,y\right)\mid x^2+y^2\le1,\left|x\right|\ge g\right\}`, options: { color: GREEN } },
    ],
  },
]

/** 「座標系」 */
export const FV16A_COORDS: Sample[] = [
  {
    label: '正距円筒図法での球面上の円のゆがみ',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 3.2, xy: [-3.4, 3.4, -1.9, 1.9] },
    items: [
      { latex: 'a=0', param: 'a', options: slider(-3.1, 3.1) },
      { latex: 'c=0.25', param: 'c', options: slider(0.05, 1) },
      {
        latex: String.raw`\cos y\cos\left(x-\left[-2,-1,0,1,2\right]\right)=\cos c\left\{-\frac\pi2\le y\le\frac\pi2\right\}`,
        options: { color: GRAY },
      },
      {
        latex: String.raw`\sin y\sin1.2+\cos y\cos1.2\cos\left(x-\left[-2,0,2\right]\right)=\cos c\left\{-\frac\pi2\le y\le\frac\pi2\right\}`,
        options: { color: GREEN },
      },
      {
        latex: String.raw`\sin y\sin1.4+\cos y\cos1.4\cos\left(x-a\right)=\cos c\left\{-\frac\pi2\le y\le\frac\pi2\right\}`,
        options: { color: RED },
      },
      { latex: String.raw`\left|y\right|=\frac\pi2`, options: { color: GRAY } },
    ],
  },
]

/** 「論理」（影 = ∃ で 1 つの座標を消す） */
export const FV16A_LOGIC: Sample[] = [
  {
    label: '球殻の射影と断面（内側の空洞）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 2.5 },
    items: [
      { latex: 'c=0.4', param: 'c', options: slider(0, 2) },
      { latex: String.raw`\left\{\left(x,y\right)\mid\exists s\in\left[-2,2\right],1\le x^2+y^2+s^2\le4\right\}`, options: { color: GRAY } },
      { latex: String.raw`\left\{\left(x,y\right)\mid1\le x^2+y^2+c^2\le4\right\}`, options: { color: RED } },
    ],
  },
]

/** 「数値計算と信号」 */
export const FV16A_NUMERICS: Sample[] = [
  {
    label: '畳み込みの面積による説明（2 つの箱型関数）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 2.5, xy: [-1, 3, -0.4, 1.6] },
    items: [
      { latex: 'a=0.7', param: 'a', options: slider(-0.5, 2.5) },
      { latex: String.raw`f\left(x\right)=\mathbf{1}_{[0,1]}\left(x\right)`, options: { visible: false } },
      { latex: String.raw`y=f\left(x\right)\left\{-1\le x\le3\right\}`, options: { color: BLUE } },
      { latex: String.raw`y=f\left(a-x\right)\left\{-1\le x\le3\right\}`, options: { color: ORANGE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid0\le y\le f\left(x\right)f\left(a-x\right)\right\}`, options: { color: GREEN } },
      { latex: String.raw`y=\max\left(0,1-\left|x-1\right|\right)`, options: { color: GRAY } },
      { latex: String.raw`\left(a,\lambda\left(\left[0,1\right]\cap\left[a-1,a\right]\right)\right)`, options: { color: RED } },
    ],
  },
]
