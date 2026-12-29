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
      label: '回転放物面 z = x² + y²',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = x^2 + y^2`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'sin r / r と sinc 関数（原点での極限）',
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`z = \frac{\sin\left(\sqrt{x^2 + y^2}\right)}{\sqrt{x^2 + y^2}}`, options: { color: '#2d70b3' } },
        { latex: String.raw`z = \operatorname{sinc}\left(\sqrt{x^2 + y^2}\right)`, options: { color: '#c74440', opacity: 0, grid: { enabled: true, x: 1, y: 1, z: 0, u: 0, v: 0, width: 1 } } },
      ],
    },
    {
      label: '2 つのガウス関数の和（極大と極小）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = 2e^{-(x-1)^2 - y^2} - 1.5e^{-(x+1)^2 - (y+0.5)^2}`, options: { color: '#388c46' } }],
    },
    {
      label: '単位円に沿う狭い尾根をもつ関数',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`z = \frac{0.05}{(x^2 + y^2 - 1)^2 + 0.002}`, options: { color: '#c74440' } }],
    },
    // ---- 段・跳び・極・折れ目 ----
    {
      label: '床関数の和 ⌊x⌋ + ⌊y⌋ の不連続な段',
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`z = \lfloor x \rfloor + \lfloor y \rfloor`, options: { color: '#1a9ea0' } }],
    },
    {
      label: '天井関数と剰余の和 ⌈sin x⌉ + mod(y, 1)',
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`z = \lceil \sin(x) \rceil + \operatorname{mod}(y, 1)`, options: { color: '#6042a6' } }],
    },
    {
      label: 'tan x tan y のグラフと極',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = \tan(x)\tan(y)`, options: { color: '#fa7e19' } }],
    },
    {
      label: 'max と min による区分的な曲面の折れ目',
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`z = \max(|x| + |y| - 2, \min(x^2 - y^2, 1))`, options: { color: '#2d70b3' } }],
    },
    // ---- 書き方 ----
    {
      label: '右辺だけで書く 2 変数関数 sin(xy) + cos(x² − y²)',
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`\sin(xy) + \cos(x^2 - y^2)`, options: { color: '#388c46' } }],
    },
    {
      label: 'x と z を変数とする関数 y = sin x cos z',
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`y = \sin(x) \cos(z)`, options: { color: '#6042a6' } }],
    },
    {
      label: '半球面 z = √(4 − x² − y²)',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = \sqrt{4 - x^2 - y^2}`, options: { color: '#1a9ea0' } }],
    },
    // ---- 微分できない曲線 ----
    {
      label: 'ワイエルシュトラウス関数の部分和（13 項）',
      flat: true,
      view: { dims: 3, half: 2.5, xy: [-1, 1, -2.2, 2.2] },
      items: [{ latex: String.raw`y = \sum_{n=0}^{12} 0.5^n \cos(7^n \pi x)`, options: { color: '#c74440' } }],
    },
    {
      label: '高木関数の部分和（11 項）',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.5, 1.5, -0.3, 1] },
      items: [{ latex: String.raw`y = \sum_{n=0}^{10} \frac{\left| 2^n x - \operatorname{round}(2^n x) \right|}{2^n}`, options: { color: '#2d70b3' } }],
    },
    // ---- グラフで考える ----
    {
      label: '放物線と ε 帯（値の範囲と x の範囲）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-3, 3, -0.5, 6] },
      items: [
        { latex: String.raw`y=x^2`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=4+0.5`, options: { color: '#888888' } },
        { latex: String.raw`y=4-0.5`, options: { color: '#888888' } },
      ],
    },
    {
      label: '積の不等式の解集合（円板と孤立点）',
      flat: true,
      view: { dims: 3, half: 2, xy: [-1.75, 2.75, -1.5, 1.5] },
      items: [{ latex: String.raw`\left(x^2+y^2-1\right)\left((x-2)^2+y^2\right)\le0`, options: { color: '#fa7e19' } }],
    },
    {
      label: '最小二乗法による直線（3 点と縦の残差）',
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
      label: '回転放物面と水平面 z = t の断面',
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: String.raw`t=0.5`, param: 't', options: slider(0, 1) },
        { latex: String.raw`z=1-x^2-y^2`, options: { color: '#2d70b3' } },
        { latex: String.raw`x^2+y^2=1`, options: { color: '#888888', opacity: 0.25 } },
        { latex: String.raw`z=t`, options: { color: '#c74440', opacity: 0.5 } },
      ],
    },
    {
      label: '制約つき最小化（円板上の二次関数）',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: String.raw`a=0.6`, param: 'a', options: slider(0, 2.5) },
        { latex: String.raw`x^2+y^2\le1`, options: { color: '#888888', opacity: 0.25 } },
        { latex: String.raw`z=(x-a)^2+y^2`, options: { color: '#2d70b3' } },
      ],
    },
  ],
}
