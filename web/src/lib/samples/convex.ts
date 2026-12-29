// 欄「凸と不等式」（文書 23 の ST10。大分類「解析」）: 凸な集合・凸な関数の形と、ヤング・ヘルダー・イェンセンの不等式を「差がいつも 0 以上」の
// 曲面・グラフや、数だけの行の真偽で見せる。Lᵖ のノルム、ルジャンドル変換の接線、なめらかな最大、調和関数の最大値の原理も。
// 題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17A_CONVEX } from './fv17a.ts'
import { FV16B_CONVEX } from './fv16b.ts'
import { knob, hidden, RED, BLUE, GRAY } from './live.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const GROUP: SampleGroup = {
  field: '解析',
  title: '凸と不等式',
  samples: [
    // ---- 凸な集合 ----
    {
      label: 'p ノルムの単位球面（正八面体・球面・立方体）',
      openFolder: true,
      view: { dims: 3, half: 1.3 },
      items: [
        { latex: 'p=1', param: 'p', options: slider(0.4, 10) },
        { latex: String.raw`|x|^p + |y|^p + |z|^p = 1`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: 'ミンコフスキー汎関数の等値面（凸多面体）',
      view: { dims: 3, half: 1.2 },
      items: [{ latex: String.raw`\max\left(|x| + 0.5|y|, |y| + 0.5|z|, |z| + 0.5|x|\right) = 1`, options: { color: '#388c46' } }],
    },

    // ---- 凸な関数 ----
    {
      label: '最大値の滑らかな近似（log-sum-exp）',
      openFolder: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: String.raw`\tau=0.5`, param: 'tau', options: slider(0.05, 2) },
        { latex: String.raw`z=\tau\ln\left(e^{\frac{x}{\tau}}+e^{\frac{y}{\tau}}\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`z=\max\left(x,y\right)`, options: { color: '#c74440', opacity: 0.6 } },
      ],
    },
    {
      // 2 行目は足した行（もとの凸な関数 x²/2）
      label: 'ルジャンドル変換（放物線 x²/2 の接線）',
      flat: true,
      openFolder: true,
      play: 'p',
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'p=1', param: 'p', options: slider(-3, 3) },
        { latex: String.raw`y=\frac{x^2}{2}`, options: { color: '#9a9aa2' } },
        { latex: String.raw`y = p x - \frac{p^2}{2}`, options: { color: '#c74440' } },
      ],
    },
    {
      label: 'バーンスタイン多項式による一様近似',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.5, xy: [-0.1, 1.1, -0.2, 0.7] },
      items: [
        knob('n', 12, 1, 60, 1),
        { latex: String.raw`y=\left|x-\frac12\right|\left\{0\le x\le1\right\}`, options: { color: GRAY } },
        { latex: String.raw`y = \sum_{k=0}^{n} \binom{n}{k} x^k (1 - x)^{n - k} \left|\frac{k}{n} - \frac{1}{2}\right|\left\{0\le x\le1\right\}`, options: { color: RED } },
      ],
    },

    // ---- 不等式を「差 ≥ 0」で見る ----
    {
      label: 'イェンセンの不等式（指数関数と 2 点の平均）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-3, 3, -0.5, 4] },
      items: [
        { latex: 't=0.5', param: 't', options: slider(0, 1) },
        { latex: String.raw`y = t e^x + (1 - t) e^{-x} - e^{t x - (1 - t)x}`, options: { color: '#c74440' } },
      ],
    },
    {
      // 2 行目は足した行（等号の所。y = x|x| の上で差が 0）
      label: 'ヤングの不等式（p = 3, q = 3/2 の差の曲面）',
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`z = \frac{|x|^3}{3} + \frac{|y|^{3/2}}{3/2} - x y`, options: { color: '#2d70b3', opacity: 0.6 } },
        { latex: String.raw`\left(t,t\left|t\right|,0\right)`, options: { color: '#c74440', lineWidth: 4, ranges: { t: [String.raw`-1.4`, String.raw`1.4`] } } },
      ],
    },
    {
      label: 'ヘルダーの不等式（p = 4, q = 4/3 の差の曲面）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`z = \left(x^4 + y^4\right)^{\frac{1}{4}} \left(1 + |x|^{4/3}\right)^{\frac{3}{4}} - (x + x y)`, options: { color: '#6042a6' } }],
    },
    {
      // 自分たちの式: 関数 x と xᵃ のヘルダーの不等式を数だけで書いた行（パラメータが無いので真偽の行になる）
      label: 'ヘルダーの不等式の積分形（等号の成立）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`\int_0^1x\cdot x\,dx\le\left(\int_0^1x^2\,dx\right)^{\frac12}\left(\int_0^1x^{2}\,dx\right)^{\frac12}`, options: { color: '#c74440' } },
        { latex: String.raw`\int_0^1x\cdot x\,dx\le\left(\int_0^1x^3\,dx\right)^{\frac13}\left(\int_0^1x^{\frac32}\,dx\right)^{\frac23}`, options: { color: '#2d70b3' } },
        { latex: String.raw`\int_0^1x\cdot x^2\,dx\le\left(\int_0^1x^3\,dx\right)^{\frac13}\left(\int_0^1x^{3}\,dx\right)^{\frac23}`, options: { color: '#388c46' } },
      ],
    },

    // ---- Lᵖ のノルム ----
    {
      // 3 行目は足した点（横軸を p と見たときの、今の p の所）
      label: '関数 x の Lᵖ ノルム（p による変化）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-0.5, 10, -0.2, 1.2] },
      items: [
        { latex: 'p=2', param: 'p', options: slider(0.2, 10) },
        { latex: String.raw`\left(\int_0^1x^p\,dx\right)^{\frac1p}`, options: { color: '#c74440' } },
        { latex: String.raw`y=\left(x+1\right)^{-\frac1x}`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left(p,\left(\int_0^1x^p\,dx\right)^{\frac1p}\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      // 3・4 行目は足した行（並べる 2 つの関数）
      label: '同じ分布をもつ関数の Lᵖ ノルム',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.5, xy: [-0.2, 1.2, -0.2, 1.2] },
      items: [
        { latex: 'p=3', param: 'p', options: slider(0.2, 10) },
        { latex: String.raw`\left(\int_0^1\left|x-\left(1-x\right)\right|^p\,dx\right)^{\frac1p}`, options: { color: '#c74440' } },
        { latex: String.raw`\left(p+1\right)^{-\frac1p}`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=\left|2x-1\right|\left\{0\le x\le1\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`y=x\left\{0\le x\le1\right\}`, options: { color: '#2d70b3' } },
      ],
    },

    // ---- 最大値の原理 ----
    {
      label: '4 次の調和多項式（(x + iy)⁴ の実部）',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`z = x^4 - 6 x^2 y^2 + y^4`, options: { color: '#fa7e19' } }],
    },

    // ---- 凸な図形の幾何（文書 23 の ST13） ----
    {
      label: '凸集合の分離定理（円板と外部の点）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-1.5, 3.5, -2, 2] },
      items: [
        { latex: 'p=1.5', param: 'p', options: slider(1, 3) },
        { latex: 'c=1.2', param: 'c', options: slider(0.5, 3) },
        { latex: String.raw`x^2+y^2\le1`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left(p,0\right)`, options: { color: '#c74440' } },
        { latex: String.raw`x=c`, options: { color: '#388c46', lineWidth: 3 } },
      ],
    },
    {
      label: 'ミンコフスキー汎関数（三角形のゲージ）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: String.raw`\max\left(-x,-y,x+y\right)\le1`, options: { color: '#2d70b3' } },
        { latex: String.raw`z=\max\left(-x,-y,x+y\right)` },
        { latex: String.raw`\max\left(-1,-1,2\right)` },
      ],
    },
    {
      label: '等周不等式（面積 1 の長方形と円）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: 'a=2', param: 'a', options: slider(0.3, 3) },
        { latex: String.raw`\left|x\right|\le\frac{a}{2},\left|y\right|\le\frac{1}{2a}`, options: { color: '#fa7e19' } },
        { latex: String.raw`x^2+y^2=\frac{1}{\pi}`, options: { color: '#2d70b3', lineWidth: 3 } },
        { latex: String.raw`2\left(a+\frac1a\right)` },
        { latex: String.raw`2\sqrt{\pi}` },
      ],
    },
    // ---- 文書 23 の ST16: 円板・球の共通部分 ----
    {
      label: 'ヴェシカ・パイシス（2 つの円板の共通部分）',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`\{(x,y)\mid (x-1/2)^2+y^2\le1,(x+1/2)^2+y^2\le1\}`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'ルーローの三角形（平行線ではさんだ幅）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 1, xy: [-0.5, 1.5, -0.6, 1.4] },
      items: [
        knob('a', 0.4, 0, 6.28, 0.02),
        { latex: String.raw`\{(x,y)\mid x^2+y^2\le1,(x-1)^2+y^2\le1,(x-1/2)^2+(y-\sqrt3/2)^2\le1\}`, options: { color: RED } },
        { latex: String.raw`f(s)=\max\left(0,\cos s,\cos\left(s-\frac{\pi}{3}\right)\right)`, options: hidden },
        { latex: String.raw`g(s)=\min\left(0,\cos s,\cos\left(s-\frac{\pi}{3}\right)\right)+1`, options: hidden },
        { latex: String.raw`h(s)=\begin{cases}g(s)&\sin\left(3s\right)\ge0\\f(s)&\sin\left(3s\right)<0\end{cases}`, options: hidden },
        { latex: String.raw`x\cos a+y\sin a=h(a)`, options: { color: BLUE } },
        { latex: String.raw`x\cos a+y\sin a=h(a)-1`, options: { color: BLUE } },
      ],
    },
    {
      label: 'ルーローの四面体（4 つの球の共通部分）',
      view: { dims: 3, half: 1 },
      items: [
        {
          latex: String.raw`\{(x,y,z)\mid x^2+y^2+z^2\le1,(x-1)^2+y^2+z^2\le1,(x-1/2)^2+(y-\sqrt3/2)^2+z^2\le1,(x-1/2)^2+(y-\sqrt3/6)^2+(z-\sqrt{6}/3)^2\le1\}`,
          options: { color: '#fa7e19' },
        },
      ],
    },
    // ---- 文書 26 の SN13: 開いた端の最小・最大 ----
    {
      label:
        '上限・下限と最大値・最小値（開区間の三次関数）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-2.6, 3.4, -3, 5] },
      items: [
        knob('a', 1.5, -0.8, 2.3, 0.05),
        { latex: String.raw`f\left(x\right)=x^3-3x`, options: hidden },
        { latex: String.raw`y=f\left(x\right)\left\{-\frac32<x<a\right\}`, options: { color: BLUE, lineWidth: 3 } },
        { latex: String.raw`y=\sup_{t\in\left(-\frac32,a\right)}f\left(t\right)`, options: { color: GRAY, lineWidth: 1 } },
        { latex: String.raw`y=\inf_{t\in\left(-\frac32,a\right)}f\left(t\right)`, options: { color: GRAY, lineWidth: 1 } },
        { latex: String.raw`y=\max_{t\in\left(-\frac32,a\right)}f\left(t\right)`, options: { color: RED, lineWidth: 4 } },
        { latex: String.raw`y=\min_{t\in\left(-\frac32,a\right)}f\left(t\right)`, options: { color: '#388c46', lineWidth: 4 } },
      ],
    },
    {
      label:
        '線分の r 近傍（端点を除いた線分からの距離）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-1.8, 4.2, -2.4, 2.4] },
      items: [
        knob('a', 2.4, 0.2, 3, 0.05),
        knob('r', 1, 0.2, 1.2, 0.05),
        { latex: String.raw`\min_{t\in\left(0,a\right)}\left(\left(x-t\right)^2+y^2\right)\le r^2`, options: { color: BLUE, opacity: 0.3 } },
        { latex: String.raw`\left(at,0\right)`, options: { color: RED, lineWidth: 4, ranges: { t: ['0', '1'] } } },
      ],
    },
    ...FV16B_CONVEX,
    ...FV17A_CONVEX,
  ],
}
