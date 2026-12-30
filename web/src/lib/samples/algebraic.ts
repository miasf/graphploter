// 欄「代数曲線と特異点」（文書 23 の ST13。大分類「幾何と位相」）: 多項式の零点の曲線・曲面と、その特異点（結節点・孤立点・尖点・3 重点・
// 円錐の頂点）を見せる。交点の数（ベズー）・楕円曲線の 3 点・イデアルの零点・ブローアップ・カタストロフィーの面・包絡線と火線・
// max と + だけのトロピカルな式も。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV16C_ALGEBRAIC } from './fv16c.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const range = (name: string, a: string, b: string) => ({ [name]: [a, b] as [string, string] })
const GRAY = '#9a9aa2'

export const GROUP: SampleGroup = {
  field: '幾何と位相',
  title: '代数曲線と特異点',
  samples: [
    // ---- 平面曲線の特異点 ----
    {
      label: '3 次曲線の特異点（結節点と孤立点）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`y^2 - x^2(x + 1) = 0`, options: { color: '#2d70b3', lineWidth: 3 } },
        { latex: String.raw`y^2 - x^2(x - 1) = 0`, options: { color: '#c74440', lineWidth: 3 } },
      ],
    },
    {
      label: '通常三重点をもつ 4 次曲線（三つ葉形）',
      flat: true,
      view: { dims: 3, half: 1.3 },
      items: [{ latex: String.raw`(x^2 + y^2)^2 + 3 x^2 y - y^3 = 0`, options: { color: '#6042a6' } }],
    },
    {
      // 2 行目は足した行（遠くで沿う直線）
      label: 'フェルマーの 3 次曲線と漸近線（実数の範囲）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: String.raw`x^3 + y^3 + 1 = 0`, options: { color: '#388c46' } },
        { latex: 'y=-x', options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },

    // ---- 曲面の特異点 ----
    {
      label: 'A₁ 型特異点（円錐の頂点）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`x^2 + y^2 - z^2 = 0`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'A₃ 型特異点（xy = z⁴）',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`x y - z^4 = 0`, options: { color: '#1a9ea0' } }],
    },
    {
      // 2・3 行目は足した行（結節点の曲線を持ち上げたものと、その影）
      label: 'ブローアップによる結節点の解消',
      openFolder: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`(u, u v, v)`, options: { color: '#2d70b3', opacity: 0.55, ranges: { ...range('u', '-1.5', '1.5'), ...range('v', '-2', '2') } } },
        { latex: String.raw`\left(t^2-1,t\left(t^2-1\right),t\right)`, options: { color: '#c74440', lineWidth: 4, ranges: range('t', '-1.55', '1.55') } },
        { latex: String.raw`\left(t^2-1,t\left(t^2-1\right),0\right)`, options: { color: '#000000', lineWidth: 3, ranges: range('t', '-1.55', '1.55') } },
      ],
    },

    // ---- 交わりと零点 ----
    {
      // 2・3 行目は足した行（2 つの曲線そのもの）
      label: 'ベズーの定理（楕円と放物線の交点の重複度）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: String.raw`\begin{cases} x^2 + 4y^2 = 4 \\ x^2 - y = 1 \end{cases}`, options: { color: '#c74440' } },
        { latex: String.raw`x^2+4y^2=4`, options: { color: '#2d70b3', lineWidth: 1.5 } },
        { latex: String.raw`y=x^2-1`, options: { color: '#388c46', lineWidth: 1.5 } },
      ],
    },
    {
      // 2・3 行目は足した行（曲線と直線そのもの）
      label: '楕円曲線の加法（一直線上の 3 点の和）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: String.raw`\begin{cases} y^2 = x^3 - x + 1 \\ y = 0.5x + 1 \end{cases}`, options: { color: '#c74440' } },
        { latex: String.raw`y^2=x^3-x+1`, options: { color: '#2d70b3', lineWidth: 1.5 } },
        { latex: String.raw`y=0.5x+1`, options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      // 2・3 行目は足した行（2 つの多項式のそれぞれの零点の面）
      label: 'イデアルの零点集合 V(x² + y² − 1, z − xy)',
      openFolder: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: String.raw`V(\langle x^2 + y^2 - 1, z - x y \rangle)`, options: { color: '#c74440', lineWidth: 4 } },
        { latex: String.raw`x^2+y^2=1`, options: { color: GRAY, opacity: 0.25 } },
        { latex: String.raw`z=xy`, options: { color: '#2d70b3', opacity: 0.3 } },
      ],
    },
    {
      // 2〜4 行目は足した行（壁への影。yz の影は尖点の曲線 y³ = z²）
      label: 'ねじれ三次曲線と平面との交点・3 方向の射影',
      openFolder: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`(t, t^2, t^3)`, options: { color: '#c74440', lineWidth: 4, ranges: range('t', '-1.25', '1.25') } },
        { latex: String.raw`\left(t,t^2,-2\right)`, options: { color: GRAY, lineWidth: 2, ranges: range('t', '-1.25', '1.25') } },
        { latex: String.raw`\left(t,-2,t^3\right)`, options: { color: GRAY, lineWidth: 2, ranges: range('t', '-1.25', '1.25') } },
        { latex: String.raw`\left(-2,t^2,t^3\right)`, options: { color: GRAY, lineWidth: 2, ranges: range('t', '-1.25', '1.25') } },
      ],
    },
    {
      label: '反転と高さ uv で作る媒介変数曲面',
      view: { dims: 3, half: 3 },
      items: [
        {
          latex: String.raw`\left( \frac{u}{u^2 + v^2}, \frac{v}{u^2 + v^2}, u v \right)`,
          options: { color: '#6042a6', ranges: { ...range('u', '-2', '2'), ...range('v', '-2', '2') } },
        },
      ],
    },

    // ---- 代数曲面 ----
    {
      label: 'デュパンのサイクライドの四次式',
      view: { dims: 3, half: 5 },
      cut: { axis: 2, pos: 0 },
      // (|x|² + b² − d²)² = 4(ax − cd)² + 4b²y² の a = 2, b² = 3, c = 1, d = −3/2
      items: [{ latex: String.raw`\left(x^2 + y^2 + z^2 + \frac{3}{4}\right)^2 - (4x + 3)^2 - 12 y^2 = 0`, options: { color: '#b5651d' } }],
    },
    {
      label: '超二次曲面 √(x⁴ + y⁴) + z² = 1',
      view: { dims: 3, half: 1.3 },
      items: [{ latex: String.raw`\left(|x|^4 + |y|^4\right)^{\frac{1}{2}} + |z|^2 = 1`, options: { color: '#2d70b3' } }],
    },

    // ---- カタストロフィー ----
    {
      label: 'カスプ・カタストロフィーの平衡曲面',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z^3 + x z + y = 0`, options: { color: '#388c46' } }],
    },
    {
      label: '4次多項式の重根の条件（重根を高さとする曲面）',
      view: { dims: 3, half: 3 },
      items: [
        {
          latex: String.raw`\left(3u^4 + vu^2, -4u^3 - 2vu, u\right)`,
          options: { color: '#1a9ea0', ranges: { ...range('u', '-1.5', '1.5'), ...range('v', '-2', '2') } },
        },
      ],
    },
    {
      label: 'バタフライ・カタストロフィーの平衡曲面の断面',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`6z^5 + 4 x z^3 + 3 y z^2 + 2 z + 0.5 = 0`, options: { color: '#fa7e19' } }],
    },

    // ---- 尖点のある曲線・包絡線 ----
    {
      // 2〜4 行目は足した行（回る線分・中点の通る内接円）
      label: 'デルトイドに接する線分（長さ 4）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 'a=0.6', param: 'a', options: slider(0, 2 * Math.PI) },
        { latex: String.raw`(2\cos t + \cos(2t), 2\sin t - \sin(2t), 0)`, options: { color: '#2d70b3' } },
        {
          latex: String.raw`\left(\cos a+2t\cos\frac{a}{2},\sin a-2t\sin\frac{a}{2}\right)`,
          options: { color: '#c74440', lineWidth: 4, ranges: range('t', '-1', '1') },
        },
        { latex: 'x^2+y^2=1', options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      // 2〜4 行目は足した行（鏡の半円・入る光・はね返った光）
      label: 'ネフロイドと円の反射光の包絡線（火線）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 4.5 },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(-1.5, 1.5) },
        { latex: String.raw`(3\cos t - \cos(3t), 3\sin t - \sin(3t), 0)`, options: { color: '#fa7e19', lineWidth: 3 } },
        { latex: String.raw`\left(4\cos t,4\sin t\right)`, options: { color: '#444444', lineWidth: 2, ranges: range('t', String.raw`-\frac{\pi}{2}`, String.raw`\frac{\pi}{2}`) } },
        { latex: String.raw`\left(t,4\sin a\right)`, options: { color: '#c74440', lineWidth: 2, ranges: range('t', '-4.5', String.raw`4\cos a`) } },
        {
          latex: String.raw`\left(4\cos a-t\cos\left(2a\right),4\sin a-t\sin\left(2a\right)\right)`,
          options: { color: '#c74440', lineWidth: 2, ranges: range('t', '0', '8') },
        },
      ],
    },
    {
      // 2〜4 行目は足した行（制御点を結ぶ折れ線）
      label: '3次ベジェ曲線の媒介変数表示',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-0.5, 3.5, -1.6, 2.4] },
      items: [
        {
          latex: String.raw`\left( 3(1-t)^2 t + 6(1-t)t^2 + 3 t^3, \; 6(1-t)^2 t - 3(1-t)t^2 + t^3, \; 0 \right)`,
          options: { color: '#c74440', lineWidth: 4, ranges: range('t', '0', '1') },
        },
        { latex: String.raw`\left(t,2t\right)`, options: { color: GRAY, lineWidth: 1.5, ranges: range('t', '0', '1') } },
        { latex: String.raw`\left(1+t,2-3t\right)`, options: { color: GRAY, lineWidth: 1.5, ranges: range('t', '0', '1') } },
        { latex: String.raw`\left(2+t,-1+2t\right)`, options: { color: GRAY, lineWidth: 1.5, ranges: range('t', '0', '1') } },
      ],
    },

    // ---- トロピカルな式 ----
    {
      label: 'トロピカル直線（3 本の半直線）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: String.raw`\max(0, x, y, x + y - 1) = \max(2x - 1, 2y - 1)`, options: { color: '#c74440' } },
        // 斜めの半直線では両辺の大小が入れ替わらず、数値の図は点が並ぶだけになるので、同じ集合の一部を重ねる
        { latex: String.raw`y=x\left\{x\ge1\right\}`, options: { color: '#c74440' } },
      ],
    },
    {
      label: 'max の等式が表す階段状の図形',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`\max(0, x, y, 2x-1, x+y-0.5, 2y-1) = \max(x+0.2, y+0.2)`, options: { color: '#fa7e19' } }],
    },
    ...FV16C_ALGEBRAIC,
  ],
}
