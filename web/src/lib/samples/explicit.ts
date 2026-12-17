// 欄「陽関数のグラフと特異点」（文書 23 の ST8。大分類「グラフと座標」）: z = f(x, y)・y = f(x) の形のグラフで、
// 極・段・折れ目・定義域の縁・0/0 の点・どこでも微分できない曲線などの見どころを、表示範囲とスライダーで見せる。
// 題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })

export const GROUP: SampleGroup = {
  field: 'グラフと座標',
  title: '陽関数のグラフと特異点',
  samples: [
    // ---- 2 変数の陽関数の基本 ----
    {
      label: '放物面 z = x² + y²（2 変数の陽関数の基本形。どの向きに切っても放物線）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = x^2 + y^2`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'sin r / r と sinc r（r = √(x² + y²)）— 同じ波紋が重なる。sin r / r は原点で 0/0 の穴（白い ○）、sinc は原点で 1 と決めてある',
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`z = \frac{\sin\left(\sqrt{x^2 + y^2}\right)}{\sqrt{x^2 + y^2}}`, options: { color: '#2d70b3' } },
        { latex: String.raw`z = \operatorname{sinc}\left(\sqrt{x^2 + y^2}\right)`, options: { color: '#c74440', opacity: 0, grid: { enabled: true, x: 1, y: 1, z: 0, u: 0, v: 0, width: 1 } } },
      ],
    },
    {
      label: '山と谷を足した面 — (1, 0) に高さ 2 の山、(−1, −0.5) に深さ 1.5 の谷（指数関数 2 つの和）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = 2e^{-(x-1)^2 - y^2} - 1.5e^{-(x+1)^2 - (y+0.5)^2}`, options: { color: '#388c46' } }],
    },
    {
      label: '単位円に沿う細い尾根 0.05 / ((x² + y² − 1)² + 0.002)（てっぺんは高さ 25。幅がとても狭い）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`z = \frac{0.05}{(x^2 + y^2 - 1)^2 + 0.002}`, options: { color: '#c74440' } }],
    },
    // ---- 段・跳び・極・折れ目 ----
    {
      label: '⌊x⌋ + ⌊y⌋ の段（整数の線で値が 1 ずつ跳ぶ。跳ぶ所に壁を張らない）',
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`z = \lfloor x \rfloor + \lfloor y \rfloor`, options: { color: '#1a9ea0' } }],
    },
    {
      label: '⌈sin x⌉ + mod(y, 1) — x の向きには 0 と 1 の段、y の向きにはのこぎりの歯',
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`z = \lceil \sin(x) \rceil + \operatorname{mod}(y, 1)`, options: { color: '#6042a6' } }],
    },
    {
      label: 'tan x · tan y — x, y = ±π/2 の極で面が上と下へ分かれる（極をまたいで面をつながない）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = \tan(x)\tan(y)`, options: { color: '#fa7e19' } }],
    },
    {
      label: 'max と min で作る折れ目 z = max(|x| + |y| − 2, min(x² − y², 1))（なめらかでない継ぎ目が残る）',
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`z = \max(|x| + |y| - 2, \min(x^2 - y^2, 1))`, options: { color: '#2d70b3' } }],
    },
    // ---- 書き方 ----
    {
      label: '「z =」を書かない式 sin(xy) + cos(x² − y²)（右辺だけでも z = f(x, y) の面になる）',
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`\sin(xy) + \cos(x^2 - y^2)`, options: { color: '#388c46' } }],
    },
    {
      label: 'y = sin x cos z（左辺を y にすると、x と z の上に立つ面）',
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`y = \sin(x) \cos(z)`, options: { color: '#6042a6' } }],
    },
    {
      label: '半球 z = √(4 − x² − y²) — 縁の円 x² + y² = 4 で面が垂直に立ち、その外は値が無い',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = \sqrt{4 - x^2 - y^2}`, options: { color: '#1a9ea0' } }],
    },
    // ---- 微分できない曲線 ----
    {
      label: 'ワイエルシュトラウス関数を 13 項で打ち切る（0.5ⁿ cos(7ⁿπx)。拡大してもぎざぎざ）',
      flat: true,
      view: { dims: 3, half: 2.5, xy: [-1, 1, -2.2, 2.2] },
      items: [{ latex: String.raw`y = \sum_{n=0}^{12} 0.5^n \cos(7^n \pi x)`, options: { color: '#c74440' } }],
    },
    {
      label: '高木関数 — 2ⁿx から近い整数までの距離を 2ⁿ で割って 11 項足す（周期 1・最大 2/3）',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.5, 1.5, -0.3, 1] },
      items: [{ latex: String.raw`y = \sum_{n=0}^{10} \frac{\left| 2^n x - \operatorname{round}(2^n x) \right|}{2^n}`, options: { color: '#2d70b3' } }],
    },
    // ---- グラフで考える ----
    {
      label: '放物線 y = x² と帯 3.5 ≤ y ≤ 4.5 — 帯の中に入る x は x = 2 の両側の短い区間（と、x = −2 の側にも）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-3, 3, -0.5, 6] },
      items: [
        { latex: String.raw`y=x^2`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=4+0.5`, options: { color: '#888888' } },
        { latex: String.raw`y=4-0.5`, options: { color: '#888888' } },
      ],
    },
    {
      label: '積が 0 以下の集合 (x² + y² − 1)((x − 2)² + y²) ≤ 0 — 円板と、離れた 1 点 (2, 0)',
      flat: true,
      view: { dims: 3, half: 2, xy: [-1.75, 2.75, -1.5, 1.5] },
      items: [{ latex: String.raw`\left(x^2+y^2-1\right)\left((x-2)^2+y^2\right)\le0`, options: { color: '#fa7e19' } }],
    },
    {
      label: '3 点 (0, 0)・(1, 1)・(2, 1) の最小二乗の直線 y = x/2 + 1/6（縦の残差 −1/6・1/3・−1/6 の和は 0）',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.5, 2.5, -0.5, 1.6] },
      items: [
        { latex: String.raw`y=\frac12x+\frac16`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left(0,0\right)`, options: { color: '#c74440' } },
        { latex: String.raw`\left(1,1\right)`, options: { color: '#c74440' } },
        { latex: String.raw`\left(2,1\right)`, options: { color: '#c74440' } },
        { latex: String.raw`\left(0,\frac{t}{6}\right)`, options: { color: '#888888', ranges: { t: ['0', '1'] } } },
        { latex: String.raw`\left(1,\frac23+\frac{t}{3}\right)`, options: { color: '#888888', ranges: { t: ['0', '1'] } } },
        { latex: String.raw`\left(2,1+\frac{t}{6}\right)`, options: { color: '#888888', ranges: { t: ['0', '1'] } } },
      ],
    },
    {
      label: '放物面 z = 1 − x² − y² を高さ t の平面で切る — 円柱 x² + y² = 1 の中で t より高い所は半径 √(1 − t) の円板',
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: String.raw`t=0.5`, param: 't', options: slider(0, 1) },
        { latex: String.raw`z=1-x^2-y^2`, options: { color: '#2d70b3' } },
        { latex: String.raw`x^2+y^2=1`, options: { color: '#888888', opacity: 0.25 } },
        { latex: String.raw`z=t`, options: { color: '#c74440', opacity: 0.5 } },
      ],
    },
    {
      label: '円板 x² + y² ≤ 1 の上で (x − a)² + y² を小さくする — a ≤ 1 なら底 (a, 0) が円板の中、a > 1 なら一番低いのは縁の点 (1, 0)',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: String.raw`a=0.6`, param: 'a', options: slider(0, 2.5) },
        { latex: String.raw`x^2+y^2\le1`, options: { color: '#888888', opacity: 0.25 } },
        { latex: String.raw`z=(x-a)^2+y^2`, options: { color: '#2d70b3' } },
      ],
    },
  ],
}
