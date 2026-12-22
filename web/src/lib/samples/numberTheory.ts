// 欄「数論と保型形式」（文書 23 の ST15。大分類「複素解析とフラクタル」）: ゼータ関数とその零点・イータ関数、素数の個数の近似
// （対数積分・リーマンの R）、約数の和、フォードの円、ディオファントス方程式（ペル方程式・フェルマー曲線・楕円曲線）、
// テータ関数・デデキントのイータ・ガウス和。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17B_NUMBER } from './fv17b.ts'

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
      label: '臨界線の上の |ζ(½ + iy)| — y の向きの幕で、高さが 0 に触れる所が零点（y ≈ 14.13, 21.02, 25.01）',
      view: { dims: 3, half: 3, xy: [-1, 1, 0, 26] },
      items: [{ latex: String.raw`z = \left|\zeta\left(\frac{1}{2} + i y\right)\right|`, options: { color: '#2d70b3' } }],
    },
    {
      // 2 行目は足した行（臨界線 x = ½）
      label: 'ζ(x + iy) = 0 の点 — 実軸の負の偶数に並ぶ「自明な零点」と、臨界線 x = ½（灰色）の上の零点 y ≈ 14.13, 21.02, 25.01',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 14, xy: [-8, 4, -1, 26] },
      items: [
        { latex: String.raw`\zeta(x + iy) = 0`, options: { color: '#c74440', lineWidth: 4 } },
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
      label: 'フォードの円 — 分数 1/2 と 1/3 の上に半径 1/(2q²) の円を置くと、隣り合う分数の円はちょうど接する',
      flat: true,
      view: { dims: 3, half: 0.2, xy: [0.2, 0.7, -0.05, 0.3] },
      items: [
        {
          latex: String.raw`\min\left((x-\frac{1}{2})^2+(y-\frac{1}{8})^2-\frac{1}{64}, (x-\frac{1}{3})^2+(y-\frac{1}{18})^2-\frac{1}{324}\right) = 0`,
          options: { color: '#2d70b3' },
        },
      ],
    },

    // ---- ディオファントス方程式と曲線 ----
    {
      // 2 行目以降は足した行（整数の解の点）
      label: 'ペル方程式 x² − 2y² = 1 の双曲線 — 整数の点 (1, 0)・(3, ±2)（赤）の上を通る（次は (17, 12)。3/2, 17/12, … は √2 に近づく）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: String.raw`x^2 - 2y^2 = 1`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left(1,0\right)`, options: { color: '#c74440', lineWidth: 4 } },
        { latex: String.raw`\left(3,2\right)`, options: { color: '#c74440', lineWidth: 4 } },
        { latex: String.raw`\left(3,-2\right)`, options: { color: '#c74440', lineWidth: 4 } },
      ],
    },
    {
      // 2 行目は足した行（比べる単位円）
      label: 'フェルマーの 4 次曲線 x⁴ + y⁴ = 1 — 単位円（灰色）より角に張り出した閉じた曲線。有理数の点は (±1, 0)・(0, ±1) だけ',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: String.raw`x^4 + y^4 = 1`, options: { color: '#388c46' } },
        { latex: 'x^2+y^2=1', options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      label: '楕円曲線 y² = x³ − x + 0.1 — x³ − x + 0.1 の実の根が 3 つあるので、離れた輪と右へ伸びる枝の 2 つに分かれる',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`y^2 = x^3 - x + 0.1`, options: { color: '#c74440' } }],
    },
    {
      label: '楕円曲線 y² = x³ + 7 — x³ + 7 の実の根が 1 つ（x = −∛7）だけなので、1 本につながった枝',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`y^2 = x^3 + 7`, options: { color: '#2d70b3' } }],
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
      label: '2 次のガウス和 |Σ e^{2πin²x}|（n = 0〜10）— 周期 1 で、整数の所に高さ 11 の山、1/4・3/4 に約 7.8、1/3 に約 6.1 の山が立つ',
      flat: true,
      view: { dims: 3, half: 6, xy: [-0.2, 2.2, -1, 12] },
      items: [{ latex: String.raw`y = \left| \sum_{n=0}^{10} e^{2\pi i n^2 x} \right|`, options: { color: '#c74440' } }],
    },
    ...FV17B_NUMBER,
  ],
}
