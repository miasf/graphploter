// 欄「数論と保型形式」（文書 23 の ST15。大分類「複素解析とフラクタル」）: ゼータ関数とその零点・イータ関数、素数の個数の近似
// （対数積分・リーマンの R）、約数の和、フォードの円、ディオファントス方程式（ペル方程式・フェルマー曲線・楕円曲線）、
// テータ関数・デデキントのイータ・ガウス和。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17B_NUMBER } from './fv17b.ts'
import { RG3_NUMBER } from './rg3.ts'
import { knob, hidden, RED, BLUE, GREEN, ORANGE, BLACK } from './live.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const GRAY = '#888888'

export const GROUP: SampleGroup = {
  field: '複素解析とフラクタル',
  title: '数論と保型形式',
  samples: [
    // ---- ゼータ関数 ----
    {
      label: 'ゼータ関数 ζ(x)（青）と、和を 10 項で止めた Σ n^{−x}（赤）— x が大きい所では重なるが、ζ は x = 1 に極があり、和は x を下げると大きく伸びて別物になる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-3, 6, -2, 6] },
      items: [
        { latex: String.raw`y=\sum_{n=1}^{10}n^{-x}`, options: { color: '#c74440', lineWidth: 3 } },
        { latex: String.raw`y=\zeta(x)`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '臨界線の上の |ζ(½ + iy)| — 高さ y = b を ▶ で上っていくと、ζ の値は複素平面で輪を描き、原点を通るたびに零点になる（y ≈ 14.13, 21.02, 25.01）。小窓は大きさ |ζ| のグラフ',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 3, xy: [-2, 4.5, -4, 2] },
      items: [
        knob('b', 14.13, 0, 30, 0.05),
        { latex: String.raw`\zeta\left(\frac{1}{2}+i t\right)`, options: { color: '#a9c4de', lineWidth: 1.5, ranges: { t: ['0', '30'] } } },
        { latex: String.raw`\zeta\left(\frac{1}{2}+i b t\right)`, options: { color: BLUE, lineWidth: 3, ranges: { t: ['0', '1'] } } },
        { latex: String.raw`\zeta\left(\frac{1}{2}+i b\right)`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`\left(0,0\right)`, options: { color: BLACK } },
        { latex: String.raw`y = \left|\zeta\left(\frac{1}{2} + i x\right)\right|`, options: { color: BLUE, place: 'pane', pane: { range: ['0', '30', '-1', '5'], size: 'm' } } },
        { latex: String.raw`\left(b,\left|\zeta\left(\frac{1}{2}+i b\right)\right|\right)`, options: { color: RED, lineWidth: 5, place: 'pane' } },
      ],
    },
    {
      // 2 行目は足した行（臨界線 x = ½）
      label: 'ζ(s) = 0 の点 — 実軸の負の偶数に並ぶ「自明な零点」と、臨界線 x = ½（灰色）の上の零点 y ≈ 14.13, 21.02, 25.01',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 14, xy: [-8, 4, -1, 26] },
      items: [
        { latex: String.raw`s\in\mathbb C` },
        { latex: String.raw`\zeta\left(s\right)=0`, options: { color: '#c74440', lineWidth: 4 } },
        { latex: String.raw`x=\frac{1}{2}`, options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      label: 'ディリクレのイータ関数 |η(x + iy)| — 符号を交互にした和 Σ(−1)^{n−1}n^{−s} なので、ζ と違って s = 1 に極が無い（値は ln 2）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = |\eta(x + iy)|`, options: { color: '#6042a6' } }],
    },

    // ---- 素数の個数 ----
    {
      label: '対数積分 li(x) と x/ln x の差 — どちらも素数の個数の近似で、差は x とともにゆっくり増える（li の方が実際の数に近い）',
      flat: true,
      view: { dims: 3, half: 10, xy: [0, 100, -2, 12] },
      items: [{ latex: String.raw`y = \operatorname{li}(x) - \frac{x}{\ln x}`, options: { color: '#c74440' } }],
    },
    {
      // 3 行目以降は足した行（スライダー X までの素数の個数の点と、近似 X/ln X）
      label: '素数の個数 π(X)（赤い点。X のスライダー）と、リーマンの近似 li(x) − ½li(√x) − ⅓li(∛x)（青）・x/ln x（灰色）— X を動かすと、赤い点は青い線のすぐそばを動く（X = 30 で 10）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 10, xy: [0, 60, -2, 20] },
      items: [
        { latex: 'X=30', param: 'X', options: slider(2, 60, 1) },
        {
          latex: String.raw`y = \operatorname{li}(x) - \frac{1}{2}\operatorname{li}(\sqrt{x}) - \frac{1}{3}\operatorname{li}(x^{1/3})`,
          options: { color: '#2d70b3' },
        },
        { latex: String.raw`\left(X,\sum_{p\le X}1\right)`, options: { color: '#c74440', lineWidth: 4 } },
        { latex: String.raw`\sum_{p\le X}1`, options: { color: '#c74440' } },
        { latex: String.raw`\frac{X}{\ln X}`, options: { color: GRAY } },
        { latex: String.raw`y=\frac{x}{\ln x}`, options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },

    // ---- 約数の和 ----
    {
      // 4・5 行目は足した行（点 (n, 和) が直線 y = x に乗る）
      label: '約数にわたるオイラー関数の和 Σ_{d|n} φ(d) = n — 12 の約数 1, 2, 3, 4, 6, 12 で 1 + 1 + 2 + 2 + 2 + 4 = 12。n のスライダーを動かしても、点 (n, 和) は直線 y = x（灰色）に乗ったまま',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 20, xy: [-2, 42, -2, 42] },
      items: [
        { latex: String.raw`\sum_{d\mid 12}\operatorname{totient}(d)=12`, options: { color: '#c74440' } },
        { latex: 'n=30', param: 'n', options: slider(1, 40, 1) },
        { latex: String.raw`\sum_{d\mid n}\operatorname{totient}(d)`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left(n,\sum_{d\mid n}\operatorname{totient}(d)\right)`, options: { color: '#2d70b3', lineWidth: 4 } },
        { latex: 'y=x', options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },

    // ---- 分数と円 ----
    {
      label: 'フォードの円 — 分数 p/q の上に半径 1/(2q²) の円を置くと、隣り合う分数の円はちょうど接し、どの 2 つも重ならない。分母の上限 n を ▶ で増やすと、すき間に次の分数の円が入る（赤は 1/2 と 1/3）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 0.6, xy: [-0.05, 1.05, -0.2, 0.75] },
      items: [
        knob('n', 8, 1, 14, 1),
        {
          latex: String.raw`\left\{\left(\frac{k}{q}+\frac{\gcd\left(k,q\right)^2\cos t}{2q^2},\frac{\gcd\left(k,q\right)^2\left(1+\sin t\right)}{2q^2}\right)\mid0\le t\le2\pi,q\in\left\{1,\dots,n\right\},k\in\left\{0,\dots,n\right\}\right\}`,
          options: { color: BLUE },
        },
        { latex: String.raw`\left(\frac12+\frac{\cos t}{8},\frac{1+\sin t}{8}\right)`, options: { color: RED, lineWidth: 7, ranges: { t: ['0', String.raw`2\pi`] } } },
        { latex: String.raw`\left(\frac13+\frac{\cos t}{18},\frac{1+\sin t}{18}\right)`, options: { color: RED, lineWidth: 7, ranges: { t: ['0', String.raw`2\pi`] } } },
      ],
    },

    // ---- ディオファントス方程式と曲線 ----
    {
      label: 'ペル方程式 x² − 2y² = N の双曲線の上の整数の点（赤）— N = 1 では (1, 0)・(3, ±2)・(17, ±12)（17/12 は √2 に近い）。N を ▶ で変えると、整数の点がたくさん乗る N と、1 つも乗らない N（3 や 5 など）がある',
      flat: true,
      openFolder: true,
      play: 'N',
      view: { dims: 3, half: 18, xy: [-20, 20, -17, 17] },
      items: [
        knob('N', 1, -9, 9, 1),
        { latex: String.raw`x^2 - 2y^2 = N`, options: { color: BLUE } },
        { latex: String.raw`y=\pm\frac{x}{\sqrt2}`, options: { color: '#bbbbbb', lineWidth: 1.5 } },
        { latex: String.raw`\left\{\left(x,y\right)\in\mathbb{Z}^2\mid x^2-2y^2=N\right\}`, options: { color: RED, lineWidth: 4 } },
      ],
    },
    {
      label: 'フェルマーの 4 次曲線 x⁴ + y⁴ = 1 とその仲間 |x|ⁿ + |y|ⁿ = 1 — n を ▶ で上げると、単位円（灰色。n = 2）が角へ張り出して正方形に近づく。円の上には (3/5, 4/5) など有理数の点が限りなくあるのに、n ≥ 3 では (±1, 0)・(0, ±1) だけになる',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.5 },
      items: [
        knob('n', 4, 2, 12, 1),
        { latex: 'x^2+y^2=1', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`\left[\left(\frac35,\frac45\right),\left(\frac45,\frac35\right),\left(\frac{5}{13},\frac{12}{13}\right),\left(\frac{12}{13},\frac{5}{13}\right),\left(\frac{8}{17},\frac{15}{17}\right),\left(\frac{15}{17},\frac{8}{17}\right)\right]`, options: { color: GRAY } },
        { latex: String.raw`|x|^n + |y|^n = 1`, options: { color: GREEN, lineWidth: 3 } },
        { latex: String.raw`\left[\left(1,0\right),\left(0,1\right),\left(-1,0\right),\left(0,-1\right)\right]`, options: { color: RED } },
      ],
    },
    {
      label: '楕円曲線 y² = x³ − x + b — b = 0.1 では x³ − x + b の実の根が 3 つあるので、離れた輪と右へ伸びる枝の 2 つに分かれる。b を ▶ で上げると、b ≈ 0.385 で輪と枝がくっついて 1 本になる（下げると、輪が 1 点に縮んで消える）',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 2 },
      items: [
        knob('b', 0.1, -0.7, 0.7, 0.01),
        { latex: String.raw`y=x^3-x+b`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`y^2 = x^3 - x + b`, options: { color: RED, lineWidth: 3 } },
      ],
    },
    {
      label: '楕円曲線 y² = x³ + 7 — x³ + 7 の実の根が 1 つ（x = −∛7）だけなので、1 本につながった枝。曲線の点 P と Q（赤）を結ぶ直線は必ずもう 1 点で曲線と交わり、それを上下に折り返した点が和 P + Q（青）。▶ で P を動かしても、和は曲線を離れない',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 5 },
      items: [
        knob('a', -1, -1.9, 1.5, 0.01),
        { latex: String.raw`f(x)=\sqrt{x^3+7}`, options: hidden },
        { latex: String.raw`g(x)=\frac{f(2)-f(x)}{2-x}`, options: hidden },
        { latex: String.raw`h(x)=g(x)^2-x-2`, options: hidden },
        { latex: String.raw`y^2 = x^3 + 7`, options: { color: '#6a9bc9' } },
        { latex: String.raw`y=f(a)+g(a)\left(x-a\right)`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`\left(a,f(a)\right),\left(2,f(2)\right)`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`\left(h(a),t\left(f(a)+g(a)\left(h(a)-a\right)\right)\right)`, options: { color: ORANGE, lineWidth: 1.5, ranges: { t: ['-1', '1'] } } },
        { latex: String.raw`\left(h(a),-f(a)-g(a)\left(h(a)-a\right)\right)`, options: { color: BLUE, lineWidth: 6 } },
      ],
    },

    // ---- 保型形式に近いもの・指数和 ----
    {
      label: 'ヤコビのテータ関数 θ₃ の大きさ |Σ e^{iπn²τ}|（n = −10〜10）— 横に周期 2、上へ行くと 1 に近づき、実軸に近い所で激しく揺れる',
      view: { dims: 3, half: 3, xy: [-2, 2, 0.2, 2] },
      items: [
        {
          latex: String.raw`z = \left| \sum_{n=-10}^{10} e^{i\pi n^2 (x + iy)} \right|`,
          options: { color: '#1a9ea0' },
        },
      ],
    },
    {
      label: 'デデキントのイータ関数 |η(τ)|（積を 15 項で止めたもの）— 上半平面で横に周期 1、実軸に近づくと 0 に潰れる',
      view: { dims: 3, half: 1, xy: [-1, 1, 0.05, 2] },
      items: [
        {
          latex: String.raw`z = \left| e^{i\pi (x+iy)/12} \prod_{n=1}^{15} \left(1 - e^{2\pi i n (x+iy)}\right) \right|`,
          options: { color: '#fa7e19' },
        },
      ],
    },
    {
      label: '|1728z/(z³ − 1)| の塗り分け — 1 の 3 乗根に極が 3 つ、原点に零点。120° 回しても同じ模様',
      flat: true,
      view: { dims: 3, half: 3000, xy: [-2, 2, -2, 2] },
      items: [{ latex: String.raw`z = \left| 1728 \frac{x+iy}{(x+iy)^3 - 1} \right|`, options: { color: '#6042a6', heightColor: 'viridis', bands: 10 } }],
    },
    {
      label: '2 次のガウス和 |Σ e^{2πin²x}|（n = 0〜10）— 11 本の長さ 1 の矢印を順につなぐと、x = a の決め方で、まっすぐ伸びたり丸まったりする。▶ で a を動かすと、端までの長さ（赤）が小窓のグラフの高さ（長さ/11）になり、0・1/2・1/3 など簡単な分数で大きい',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 6, xy: [-4, 10, -7, 5.5] },
      items: [
        knob('a', 0.32, 0, 0.5, 0.001),
        {
          latex: String.raw`\left\{\sum_{n=0}^{k-1}e^{2\pi in^2a}+te^{2\pi ik^2a}\mid0\le t\le1,k\in\left\{0,\dots,10\right\}\right\}`,
          options: { color: BLUE },
        },
        { latex: String.raw`t\sum_{n=0}^{10}e^{2\pi in^2a}`, options: { color: RED, lineWidth: 1.5, ranges: { t: ['0', '1'] } } },
        { latex: String.raw`\sum_{n=0}^{10}e^{2\pi in^2a}`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`y = \frac{1}{11}\left| \sum_{n=0}^{10} e^{2\pi i n^2 x} \right|`, options: { color: BLUE, place: 'pane', pane: { range: ['-0.1', '1.1', '-0.1', '1.1'], size: 'm' } } },
        { latex: String.raw`\left(a,\frac{1}{11}\left|\sum_{n=0}^{10}e^{2\pi in^2a}\right|\right)`, options: { color: RED, lineWidth: 5, place: 'pane' } },
      ],
    },
    // ---- 母関数の係数 [q^n]（文書 44）----
    {
      label: '母関数の係数で数える分割数 — n = 1 + 1 + ⋯ と足し算に分ける方法の数は、積 ∏ 1/(1 − qᵏ) を展開した qⁿ の係数（点）。灰色は大きい n での近似 e^{π√(2n/3)}/(4n√3)',
      flat: true,
      view: { dims: 3, half: 10, xy: [-1, 16, -20, 250] },
      items: [
        { latex: String.raw`\left\{\left(n,\left[q^n\right]\prod_{k=1}^{\infty}\frac{1}{1-q^k}\right)\mid n\in\left\{0,\dots,15\right\}\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: String.raw`y=\frac{e^{\pi\sqrt{2x/3}}}{4x\sqrt{3}}\left\{x>0.5\right\}`, options: { color: GRAY } },
        { latex: String.raw`\left[q^{10}\right]\prod_{k=1}^{\infty}\frac{1}{1-q^k}=42`, options: { color: BLACK } },
      ],
    },
    {
      label: '円 x² + y² = n の上の格子点の数は、(Σ q^{k²})² の qⁿ の係数 — ▶ で n を動かすと、点が 0 個・4 個・8 個・12 個と変わり、下の行の係数といつも同じ',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 7, xy: [-7, 7, -7, 7] },
      items: [
        knob('n', 25, 0, 40, 1),
        { latex: String.raw`x^2+y^2=n`, options: { color: GRAY } },
        { latex: String.raw`\left\{z\in\mathbb{Z}\left[i\right]\mid\left|z\right|^2=n\right\}`, options: { color: RED, lineWidth: 6 } },
        { latex: String.raw`\left[q^n\right]\left(\sum_{k=-\infty}^{\infty}q^{k^2}\right)^2`, options: { color: BLUE } },
      ],
    },
    {
      label: '半径 R の円に入る格子点の数 N(R) = Σ_{a²+b²≤R²} 1 は、円の面積 πR²（灰色の線）のまわりを段になって上がる — R を ▶',
      flat: true,
      openFolder: true,
      play: 'R',
      view: { dims: 3, half: 7, xy: [-7, 7, -7, 7] },
      items: [
        knob('R', 3, 0, 6, 0.05),
        { latex: String.raw`x^2+y^2=R^2`, options: { color: GRAY } },
        { latex: String.raw`\left\{z\in\mathbb{Z}\left[i\right]\mid\left|z\right|\le R\right\}`, options: { color: RED, lineWidth: 6 } },
        { latex: String.raw`N\left(r\right)=\sum_{a^2+b^2\le r^2}1`, options: { visible: false } },
        { latex: String.raw`N\left(R\right)`, options: { color: BLUE } },
        { latex: String.raw`y=N\left(x\right)`, options: { color: BLUE, place: 'pane', pane: { range: ['0', '6', '0', '120'], size: 'm' } } },
        { latex: String.raw`y=\pi x^2`, options: { color: GRAY, place: 'pane' } },
        { latex: String.raw`\left(R,N\left(R\right)\right)`, options: { color: RED, lineWidth: 6, place: 'pane' } },
      ],
    },
    ...FV17B_NUMBER,
    ...RG3_NUMBER,
  ],
}
