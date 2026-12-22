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
      label: '結節点と孤立点 — y² = x²(x + 1)（青）は原点で 2 本の枝が交わり、y² = x²(x − 1)（赤）は原点が曲線から離れた 1 点になる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`y^2 - x^2(x + 1) = 0`, options: { color: '#2d70b3', lineWidth: 3 } },
        { latex: String.raw`y^2 - x^2(x - 1) = 0`, options: { color: '#c74440', lineWidth: 3 } },
      ],
    },
    {
      label: '原点の 3 重点 (x² + y²)² + 3x²y − y³ = 0 — 極座標では r = −sin 3θ の 3 枚の花びらで、3 本の枝が原点で出会う',
      flat: true,
      view: { dims: 3, half: 1.3 },
      items: [{ latex: String.raw`(x^2 + y^2)^2 + 3 x^2 y - y^3 = 0`, options: { color: '#6042a6' } }],
    },
    {
      // 2 行目は足した行（遠くで沿う直線）
      label: 'フェルマーの 3 次曲線 x³ + y³ + 1 = 0 — 射影平面の X³ + Y³ + Z³ = 0 を Z = 1 で見た形。遠くで直線 y = −x（灰色）に沿う',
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
      label: '円錐 x² + y² − z² = 0 — 頂点の 1 点だけがとがる、いちばん簡単な曲面の特異点（A₁）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`x^2 + y^2 - z^2 = 0`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'A₃ の特異点 xy = z⁴ — z を 4 乗にすると、原点のとがりが円錐より平たくなる（xy = z² なら円錐と同じ A₁）',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`x y - z^4 = 0`, options: { color: '#1a9ea0' } }],
    },
    {
      // 2・3 行目は足した行（結節点の曲線を持ち上げたものと、その影）
      label: '原点のブローアップ (u, uv, v) — 結節点の曲線 y² = x²(x + 1)（黒）を持ち上げると（赤）、原点で交わる 2 本の枝が高さ ±1 に分かれる（高さは傾き y/x）',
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
      label: '楕円と放物線の交点（ベズーの定理）— 2 次と 2 次なので重複を数えて 4 つ。見える点は 3 つで、(0, −1) は接点なので 2 つ分',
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
      label: '楕円曲線 y² = x³ − x + 1 と直線 y = x/2 + 1 の 3 つの交点 — 楕円曲線の足し算では、この 3 点の和が 0（P + Q + R = O）',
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
      label: 'イデアルの零点 V(x² + y² − 1, z − xy) — 円柱と鞍の面 z = xy の両方に乗る点で、鞍の上を上下しながら 1 周する曲線',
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
      label: 'ねじれた 3 次曲線 (t, t², t³) — どの平面とも交点は 3 つまで。壁への影は放物線・3 次曲線・原点がとがった曲線 y³ = z²（灰色）',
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
      label: '平面の反転に高さ uv を付けた面 (u/(u² + v²), v/(u² + v²), uv) — 原点の近くの (u, v) が遠くへ、遠くが原点の近くへ移る',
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
      label: 'デュパンのサイクライドを 4 次の式で (x² + y² + z² + 3)² − 4(2x + 1)² − 12y² = 0 — 片側のへこんだ豆の形の閉じた面（z = 0 の切り口も豆の形）',
      view: { dims: 3, half: 4 },
      cut: { axis: 2, pos: 0 },
      items: [{ latex: String.raw`(x^2 + y^2 + z^2 + 3)^2 - 4(2x + 1)^2 - 12 y^2 = 0`, options: { color: '#b5651d' } }],
    },
    {
      label: 'スーパー 2 次曲面 √(x⁴ + y⁴) + z² = 1 — 水平に切ると角の丸い正方形、縦に軸を通して切ると円',
      view: { dims: 3, half: 1.3 },
      items: [{ latex: String.raw`\left(|x|^4 + |y|^4\right)^{\frac{1}{2}} + |z|^2 = 1`, options: { color: '#2d70b3' } }],
    },

    // ---- カタストロフィー ----
    {
      label: 'カスプ・カタストロフィーの平衡の面 z³ + xz + y = 0 — x < 0 の側で面が 3 枚に折れ重なり、真上から見た折り目の影は尖点の曲線',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z^3 + x z + y = 0`, options: { color: '#388c46' } }],
    },
    {
      label: 'ツバメの尾の重根の面 (3u⁴ + vu², −4u³ − 2vu, u) — t⁴ + vt² + bt + c が t = u で重根をもつ (c, b) に、重根 u を高さとして添えた面',
      view: { dims: 3, half: 3 },
      items: [
        {
          latex: String.raw`\left(3u^4 + vu^2, -4u^3 - 2vu, u\right)`,
          options: { color: '#1a9ea0', ranges: { ...range('u', '-1.5', '1.5'), ...range('v', '-2', '2') } },
        },
      ],
    },
    {
      label: '蝶のカタストロフィーの断面 6z⁵ + 4xz³ + 3yz² + 2z + 0.5 = 0 — 6 次の山と谷の多項式の平衡の面。重なる枚数が場所で 1・3・5 と変わる',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`6z^5 + 4 x z^3 + 3 y z^2 + 2 z + 0.5 = 0`, options: { color: '#fa7e19' } }],
    },

    // ---- 尖点のある曲線・包絡線 ----
    {
      // 2〜4 行目は足した行（回る線分・中点の通る内接円）
      label: 'デルトイドの中で長さ 4 の線分を回す — 線分はいつも曲線に接し、両端は曲線の上、中点は内接円の上（a を ▶。掛谷の問題の例）',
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
      label: 'ネフロイドはコップの中の光の集まり — 左から来た平行な光が半径 4 の円の内側ではね返り、その光線が包む曲線（a を ▶ で光を動かす）',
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
      label: '3 次ベジェ曲線 — 制御点 (0, 0), (1, 2), (2, −1), (3, 1) の折れ線（灰色）の両端を通り、途中の 2 点に引き寄せられる',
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
      label: 'トロピカルな直線のような図 max(0, x, y, x + y − 1) = max(2x − 1, 2y − 1) — 横・縦・斜めの 3 本の半直線が点 (1, 1) で出会う',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`\max(0, x, y, x + y - 1) = \max(2x - 1, 2y - 1)`, options: { color: '#c74440' } }],
    },
    {
      label: 'max だけの等式 max(0, x, y, 2x − 1, x + y − 0.5, 2y − 1) = max(x + 0.2, y + 0.2) — 両辺の折れた面がぶつかる所は縦と横の線だけの階段',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`\max(0, x, y, 2x-1, x+y-0.5, 2y-1) = \max(x+0.2, y+0.2)`, options: { color: '#fa7e19' } }],
    },
    ...FV16C_ALGEBRAIC,
  ],
}
