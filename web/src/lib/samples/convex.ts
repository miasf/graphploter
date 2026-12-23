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
      label: 'Lᵖ の単位球 |x|ᵖ + |y|ᵖ + |z|ᵖ = 1 — p = 1 で正八面体、p = 2 で球、p を上げると立方体へ、p < 1 では面がへこむ',
      openFolder: true,
      view: { dims: 3, half: 1.3 },
      items: [
        { latex: 'p=1', param: 'p', options: slider(0.4, 10) },
        { latex: String.raw`|x|^p + |y|^p + |z|^p = 1`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: 'ゲージ（ミンコフスキー汎関数）が 1 の面 max(|x| + |y|/2, |y| + |z|/2, |z| + |x|/2) = 1 — 3 本の菱形の柱が重なる所の凸な多面体',
      view: { dims: 3, half: 1.2 },
      items: [{ latex: String.raw`\max\left(|x| + 0.5|y|, |y| + 0.5|z|, |z| + 0.5|x|\right) = 1`, options: { color: '#388c46' } }],
    },

    // ---- 凸な関数 ----
    {
      label: 'なめらかな最大 τ ln(e^{x/τ} + e^{y/τ}) — τ を 0 に近づけると、折れ目のある max(x, y) に上から張りつく',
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
      label: '放物線 y = x²/2 に p の傾きで触れる直線 y = px − p²/2 — 切片はルジャンドル変換 p²/2 に負号を付けたもの（p を動かす）',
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
      label: 'バーンスタイン多項式（n 次）で |x − 1/2| に近づける — 凸な関数を上から包み、角の x = 1/2 で一番離れる。次数 n を ▶ で上げると、全体が灰色の折れ線へ下りていくが、角の所だけはゆっくり',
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
      label: 'イェンセンの不等式を eˣ で — t eˣ + (1 − t) e⁻ˣ − e^{(2t−1)x} は 0 ≤ t ≤ 1 のどこでも 0 以上（t = 0・1 では 0 の線）',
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
      label: 'ヤングの不等式 xy ≤ |x|³/3 + |y|^{3/2}/(3/2) の差の曲面 — いつも 0 以上で、y = x|x| の曲線の上だけ 0',
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`z = \frac{|x|^3}{3} + \frac{|y|^{3/2}}{3/2} - x y`, options: { color: '#2d70b3', opacity: 0.6 } },
        { latex: String.raw`\left(t,t\left|t\right|,0\right)`, options: { color: '#c74440', lineWidth: 4, ranges: { t: [String.raw`-1.4`, String.raw`1.4`] } } },
      ],
    },
    {
      label: 'ヘルダーの不等式（p = 4, q = 4/3）の差 ‖(x, y)‖₄ ‖(1, x)‖₄/₃ − (x + xy) — 内積が上から押さえられるので面は 0 より下に行かない',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`z = \left(x^4 + y^4\right)^{\frac{1}{4}} \left(1 + |x|^{4/3}\right)^{\frac{3}{4}} - (x + x y)`, options: { color: '#6042a6' } }],
    },
    {
      // 自分たちの式: 関数 x と xᵃ のヘルダーの不等式を数だけで書いた行（パラメータが無いので真偽の行になる）
      label: 'ヘルダーの不等式を数で確かめる ∫₀¹ x · xᵃ dx ≤ (∫₀¹ xᵖ dx)^{1/p} (∫₀¹ x^{aq} dx)^{1/q} — a = p − 1 のとき等号',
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
      label: '[0, 1] の上の x の Lᵖ ノルム (∫₀¹ xᵖ dx)^{1/p} = (p + 1)^{−1/p} — 横軸を p と読んだ曲線の上を、値の点が動く',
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
      label: '並べ替えてもノルムは同じ — |2x − 1| と x は [0, 1] で値の散らばり方が同じなので、Lᵖ ノルムはどちらも (p + 1)^{−1/p}',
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
      label: '調和な曲面 z = x⁴ − 6x²y² + y⁴（(x + iy)⁴ の実部）— 4 つの向きに上り下りする鞍で、山も谷も無く、大きさの端は縁に来る',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`z = x^4 - 6 x^2 y^2 + y^4`, options: { color: '#fa7e19' } }],
    },

    // ---- 凸な図形の幾何（文書 23 の ST13） ----
    {
      label: '点と凸な集合を分ける直線 — 単位円板と外の点 (p, 0) の間に縦の線 x = c を引くと、1 < c < p ならどれも両者を分ける（p = 1 では接線 x = 1 だけ）',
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
      label: '三角形 x ≥ −1, y ≥ −1, x + y ≤ 1 のゲージ max(−x, −y, x + y) — 値が 1 以下の所がもとの三角形で、点 (1, 1) では値 2（三角形を 2 倍にすると届く）',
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
      label: '等周不等式 — 面積 1 の長方形 a × 1/a の周 2(a + 1/a) は a = 1 の正方形で最小の 4、同じ面積の円の周 2√π ≈ 3.545 はそれより短い',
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
      label: 'ヴェシカ・パイシス — 中心が 1 だけ離れた半径 1 の円板 2 枚の共通部分。上下のとがった角は (0, ±√3/2)、横の幅は 1',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`\{(x,y)\mid (x-1/2)^2+y^2\le1,(x+1/2)^2+y^2\le1\}`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'ルーローの三角形 — 1 辺 1 の正三角形の頂点を中心にした半径 1 の円板 3 枚の共通部分。円でないのに、どの向きに平行な 2 本の線（青）で挟んでも幅は 1（▶ で向き a を回す）',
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
      label: 'ルーローの四面体 — 1 辺 1 の正四面体の頂点を中心にした単位球 4 つの共通部分。ふくらんだ 4 枚の面と 6 本の曲がった辺（3 次元では幅は向きで少し変わる）',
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
        '範囲を広げると現れる最小値、消える最大値 — −3/2 < x < a の x³ − 3x。細い線は上限と下限（いつもある）、太い線は最大値と最小値。a ≤ 1 では谷に届かず最小値が無く、a > 2 では右の端が山を越えて最大値が無くなる（a を動かす）',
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
        '端の点の無い線分から距離 r 以下の所 — 線分 0 < t < a の点までの距離の 2 乗の最小が r² 以下。上下の辺は実線、両端の半円は破線（いちばん近い点になるはずの端が線分に無い）。a と r を動かす',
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
