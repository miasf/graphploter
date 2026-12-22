// 欄「測度とルベーグ積分」（文書 23 の ST10。大分類「解析」）: 集合とその大きさ（長さ・面積・数え上げ）、指示関数と逆像、単関数の階段、
// 正の部分・負の部分と符号のある積分、広義積分、関数の列の極限と積分の入れ替え、曲線の上の積分。
// 値の行（積分・Σ）と図を 1 つの例に並べ、スライダーで集合・関数を動かすと値が一緒に変わるようにした。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV16A_MEASURE } from './fv16a.ts'
import { FV17A_MEASURE } from './fv17a.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const GROUP: SampleGroup = {
  field: '解析',
  title: '測度とルベーグ積分',
  samples: [
    // ---- 集合の大きさ ----
    {
      label: '数え上げの測度 — −R から R までの整数の数 Σ 1 = 2R + 1（整数の所に立てた棒を数える）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-6, 6, -1.5, 2.5] },
      items: [
        { latex: 'R=3', param: 'R', options: slider(0, 5, 1) },
        { latex: String.raw`\sum_{k=-R}^{R}1`, options: { color: '#c74440' } },
        { latex: String.raw`\left\{\left(x,y\right)\mid x\in\mathbb{Z},-R\le x\le R,0\le y\le1\right\}`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '円を幅 2ε の帯で包む — 帯の面積 4πε は ε → 0 で 0 に（円の線そのものは面積 0）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`\varepsilon=0.3`, param: 'varepsilon', options: slider(0.01, 0.6) },
        { latex: String.raw`\left\{\left(x,y\right)\mid1-\varepsilon<\sqrt{x^2+y^2}<1+\varepsilon\right\}`, options: { color: '#2d70b3' } },
        { latex: String.raw`x^2+y^2=1`, options: { color: '#c74440' } },
        { latex: String.raw`\int_0^{2\pi}\int_{1-\varepsilon}^{1+\varepsilon}r\,dr\,d\theta`, options: { color: '#388c46' } },
      ],
    },
    {
      // 2 つの集合は単位円板を半径 √t の円で内と外に分ける。面積の和はいつも π
      label: '単位円板を半径 √t の円で内と外に分ける — 外の環の面積 π(1 − t) と中の円板の面積 πt（t を動かしても和は π）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: 't=0.3', param: 't', options: slider(0, 1) },
        { latex: String.raw`\left\{\left(x,y\right)\mid t<x^2+y^2\le1\right\}`, options: { color: '#2d70b3' } },
        { latex: String.raw`\pi\left(1-t\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left\{\left(x,y\right)\mid x^2+y^2<t\right\}`, options: { color: '#fa7e19' } },
        { latex: String.raw`\pi t`, options: { color: '#fa7e19' } },
      ],
    },
    {
      label: '円 x² + y² = t が縮む — t = 0 でちょうど 1 点になり、t < 0 では何も無い',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: 't=0', param: 't', options: slider(-0.5, 2) },
        { latex: String.raw`x^2+y^2=t`, options: { color: '#c74440' } },
      ],
    },

    // ---- 指示関数と逆像 ----
    {
      label: '指示関数 𝟏_[0,1)(x) — [0, 1) の上で 1、外で 0 の段（右の端 1 は入らない）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`y=\mathbf{1}_{[0,1)}(x)`, options: { color: '#c74440' } }],
    },
    {
      label: '逆像 — y = x² の値が [1, 4) に入る x は軸の上の 2 本の区間で、長さの和 ∫ 𝟏_[1,4)(x²) dx = 2',
      flat: true,
      view: { dims: 3, half: 5, xy: [-3, 3, -1, 5] },
      items: [
        { latex: String.raw`y=x^2`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left\{\left(x,y\right)\mid1\le x^2<4,y=0\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{-3}^{3}\mathbf{1}_{[1,4)}\left(x^2\right)\,dx`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '指示関数を積み上げる ∫₀ˣ 𝟏_[1/3, 2/3](s) ds — 1/3 までは 0、そこから傾き 1 で上がり、2/3 から先は 1/3 で平ら',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.25, 1.25, -0.25, 0.6] },
      items: [{ latex: String.raw`y=\int_0^x\mathbf{1}_{\left[\frac13,\frac23\right]}\left(s\right)ds`, options: { color: '#6042a6' } }],
    },

    // ---- 単関数・ルベーグとリーマン ----
    {
      label: '単関数で下から近づける — 2⁻ⁿ⌊2ⁿx⌋ の階段は y = x の下にあり、差は 2⁻ⁿ より小さい（n を増やす）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.5, xy: [-0.2, 1.2, -0.2, 1.2] },
      items: [
        { latex: 'n=3', param: 'n', options: slider(0, 8, 1) },
        { latex: String.raw`y=2^{-n}\left\lfloor2^nx\right\rfloor\left\{0\le x\le1\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`y=x\left\{0\le x\le1\right\}`, options: { color: '#9a9aa2' } },
      ],
    },
    {
      label: 'y = x² の 0〜1 の面積 ∫₀¹ x² dx = 1/3 — 横に刻むリーマン和の短冊（縦に値で刻むのがルベーグの考え方）',
      flat: true,
      integral: 1,
      riemann: { method: 'left', n: 8 },
      integralRows: [1],
      view: { dims: 3, half: 1.5, xy: [-0.25, 1.25, -0.25, 1.25] },
      items: [
        { latex: String.raw`y=x^2\left\{0\le x\le1\right\}`, options: { color: '#2d70b3' } },
        { latex: String.raw`\int_0^1 x^2\,dx`, options: { color: '#c74440' } },
      ],
    },

    // ---- 正の部分・負の部分と符号 ----
    {
      label: '正の部分 max(x, 0) と負の部分 −max(−x, 0) — ∫₋₁¹ max(x, 0) dx = 0.5、2 つを足し引きした |x| の積分は 1',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: String.raw`y=\max\left(x,0\right)\left\{-1\le x\le1\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`y=-\max\left(-x,0\right)\left\{-1\le x\le1\right\}`, options: { color: '#2d70b3' } },
        { latex: String.raw`\int_{-1}^{1}\max\left(x,0\right)dx`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{-1}^{1}\left|x\right|dx`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '符号のある面積 ∫₋₁² x dx = 1.5 — 0 より左の負の三角形が右の正の面積から引かれる（下は累積 ∫₋₁ˣ t dt）',
      flat: true,
      integral: 1,
      integralRows: [0],
      view: { dims: 3, half: 3, xy: [-1.5, 2.5, -1, 2.5] },
      items: [
        { latex: String.raw`\int_{-1}^{2}x\,dx`, options: { color: '#c74440' } },
        { latex: String.raw`y=\int_{-1}^{x}t\,dt`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '累積 ∫₋₁ˣ s ds は x = 0 で一番低い — 負の所 [−1, 0] と正の所 [0, 1] に分けると ∫₋₁¹ = 0・∫₀¹ = 0.5',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: String.raw`y=\int_{-1}^{x}s\,ds`, options: { color: '#2d70b3' } },
        { latex: String.raw`\int_{-1}^{1}x\,dx`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{0}^{1}x\,dx`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '[0, 1] の上の平均 — y = x の平均 ∫₀¹ t dt = 1/2 の水平線と、平均からのずれの積分 0',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.25, 1.25, -0.25, 1.25] },
      items: [
        { latex: String.raw`y=x`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=\int_0^1t\,dt`, options: { color: '#c74440' } },
        { latex: String.raw`\int_0^1\left(x-\frac12\right)dx`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '密度 2x と、その積み上げ ∫₀ˣ 2s ds = x²（重みのある長さ。[0, 1] 全体で 1）',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.25, 1.25, -0.25, 2.25] },
      items: [
        { latex: String.raw`y=2x\left\{0\le x\le1\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`y=\int_0^x2s\,ds`, options: { color: '#2d70b3' } },
      ],
    },

    // ---- 広義積分 ----
    {
      label: '上の端を R まで伸ばす — ∫₀^R e⁻ˣ dx は 1 に落ち着き、∫₀^R 1/(1 + x) dx = ln(1 + R) は限りなく伸びる（∞ の行は 1 と、値なし）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'R=5', param: 'R', options: slider(0, 100) },
        { latex: String.raw`\int_0^Re^{-x}dx`, options: { color: '#2d70b3' } },
        { latex: String.raw`\int_0^R\frac{1}{1+x}dx`, options: { color: '#c74440' } },
        { latex: String.raw`\int_0^{\infty}e^{-x}dx`, options: { color: '#2d70b3' } },
        { latex: String.raw`\int_0^{\infty}\frac{1}{1+x}dx`, options: { color: '#c74440' } },
      ],
    },

    // ---- 関数の列の極限と積分 ----
    {
      label: 'xⁿ の各点での極限 — [0, 1) では 0、x = 1 だけ 1 の、つながらない関数になる（n を増やす）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.5, xy: [-0.2, 1.2, -0.2, 1.2] },
      items: [
        { latex: 'n=5', param: 'n', options: slider(1, 60, 1) },
        { latex: String.raw`y=x^n\left\{0\le x\le1\right\}`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=\lim_{k\to\infty}x^k\left\{0\le x\le1\right\}`, options: { color: '#c74440' } },
      ],
    },
    {
      // 3 行目は足した値の行（箱の面積 n · 1/n）
      label: '幅 1/n・高さ n の箱 — どの x > 0 でも値はやがて 0 なのに、面積はいつも 1（極限と積分を入れ替えられない例）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-0.5, 1.5, -0.5, 4.5] },
      items: [
        { latex: 'n=3', param: 'n', options: slider(1, 10, 1) },
        { latex: String.raw`y=n\left\{0<x<\frac1n\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`y=0\left\{x=0\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`y=0\left\{\frac1n\le x\le1\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`\int_0^{\frac1n}n\,dx`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '高く細い箱 nᵅ 𝟏_(0, 1/n) の Lᵖ ノルム = n^(α − 1/p) — α = 1/p のときは n によらず 1（α・p・n を動かす）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-0.5, 1.5, -0.5, 3] },
      items: [
        { latex: 'n=4', param: 'n', options: slider(1, 16, 1) },
        { latex: String.raw`\alpha=0.5`, param: 'alpha', options: slider(0, 1) },
        { latex: 'p=2', param: 'p', options: slider(1, 4) },
        { latex: String.raw`y=n^{\alpha}\mathbf{1}_{\left(0,\frac1n\right)}\left(x\right)`, options: { color: '#c74440' } },
        { latex: String.raw`\left(\int_0^1\left(n^{\alpha}\mathbf{1}_{\left(0,\frac1n\right)}\left(x\right)\right)^pdx\right)^{\frac1p}`, options: { color: '#388c46' } },
        { latex: String.raw`n^{\alpha-\frac1p}`, options: { color: '#2d70b3' } },
      ],
    },
    {
      // 4 行目は足した値の行（[0, 1] の面積は ε b ln(1 + 1/ε²) で、ε → 0 で 0）
      label: '境界層 εb/(ε² + x) — x = 0 の壁の高さは b/ε で、ε を小さくすると壁は細く高くなるのに面積は 0 に近づく',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-0.5, 1.5, -0.5, 4.5] },
      items: [
        { latex: String.raw`\varepsilon=0.25`, param: 'varepsilon', options: slider(0.02, 1) },
        { latex: 'b=1', param: 'b', options: slider(0.1, 2) },
        { latex: String.raw`y=\frac{\varepsilon b}{\varepsilon^2+x}\left\{0\le x\le1\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`y=\frac{b}{\varepsilon}`, options: { color: '#9a9aa2' } },
        { latex: String.raw`\int_0^1\frac{\varepsilon b}{\varepsilon^2+x}dx`, options: { color: '#388c46' } },
      ],
    },
    {
      // 3 行目は足した値の行（1 周の面積は N によらず 2π）
      label: 'フェイェール核 (1/N)(sin(Nx/2)/sin(x/2))² — 0 より下に行かず、N を増やすと x = 0 に集まる（1 周の面積は 2π のまま）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -1, 6] },
      items: [
        { latex: 'N=5', param: 'N', options: slider(1, 10, 1) },
        { latex: String.raw`y = \frac{1}{N} \left(\frac{\sin(N x / 2)}{\sin(x / 2)}\right)^2`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{-\pi}^{\pi}\frac{1}{N}\left(\frac{\sin(Nx/2)}{\sin(x/2)}\right)^2dx`, options: { color: '#388c46' } },
      ],
    },
    {
      // カントール関数は桁 1 が出た所で止めて平らにするが、この和は桁 1 も足すので平らな所が無く、周期 1 の細かな鋸になる
      label: '3 進の桁を 2 進の重みで足す Σ mod(⌊3ᵏx⌋, 3)/2ᵏ（6 桁）— 0 から 2 近くまで、細かく落ちながら上る周期 1 の鋸',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.2, 1.2, -0.2, 2.2] },
      items: [{ latex: String.raw`y = \sum_{k=1}^{6} \frac{\operatorname{mod}\left(\lfloor 3^k x \rfloor, 3\right)}{2^k}`, options: { color: '#6042a6' } }],
    },

    // ---- 曲線の上の積分 ----
    {
      label: '向きと速さを変えた円 — ∮(−y, x)·dr は逆回りで −2π、速さの違う (cos t², sin t²) で測っても長さは 2π',
      flat: true,
      integral: 1,
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`\oint_{\left\{\left(\cos t,\sin t\right)\mid0\le t\le2\pi\right\}}\left(-y,x\right)\cdot d\mathbf{r}`, options: { color: '#388c46' } },
        { latex: String.raw`\oint_{\left\{\left(\cos t,-\sin t\right)\mid0\le t\le2\pi\right\}}\left(-y,x\right)\cdot d\mathbf{r}`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{\left\{\left(\cos t^2,\sin t^2\right)\mid0\le t\le\sqrt{2\pi}\right\}}1\,ds`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '半径 r の円の周の長さ — 平面で 2πr、単位球面の上で 2π sin r、双曲平面で 2π sinh r（r が小さいうちは 3 つとも同じ）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-0.5, 3.5, -0.5, 8] },
      items: [
        { latex: String.raw`y=2\pi x\left\{0\le x\le3\right\}`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=2\pi\sin x\left\{0\le x\le3\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`y=2\pi\sinh x\left\{0\le x\le3\right\}`, options: { color: '#388c46' } },
      ],
    },
    ...FV16A_MEASURE,
    ...FV17A_MEASURE,
  ],
}
