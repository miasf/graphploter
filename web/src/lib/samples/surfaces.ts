// 欄「名前のある曲面」（文書 23 の ST7。大分類「グラフと座標」）: 名前の付いた代数曲面・回転面・立体を、陰関数と媒介変数で描く。
// 題名は自分たちの言葉で（文書 23 の 2.5）。見どころが隠れないように、表示範囲・切り口・スライダーを例ごとに決めた
import type { SampleGroup } from '../samples'
import { FV16B_NAMED } from './fv16b.ts'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })

export const GROUP: SampleGroup = {
  field: 'グラフと座標',
  title: '名前のある曲面',
  samples: [
    // ---- トーラスの仲間 ----
    {
      label: 'トーラスを陰関数で — 中心の円からの距離が一定の面（√ の形）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`\left(\sqrt{x^2 + y^2} - 2\right)^2 + z^2 = 0.6^2`, options: { color: '#6042a6' } }],
    },
    {
      label: 'ホーントーラス — 真ん中の穴が 1 点に閉じたトーラス',
      view: { dims: 3, half: 2.5 },
      items: [{ latex: String.raw`(x^2+y^2+z^2)^2=4(x^2+y^2)`, options: { color: '#2d70b3' } }],
    },
    {
      label: '紡錘形のトーラス（管の太さが中心の円より大きい。y = 0 で切ると内側のレモン形が見える）',
      view: { dims: 3, half: 2 },
      // 視点は y < 0 の側にあるので、y ≥ 0 の側を残して切り口を手前に向ける
      cut: { axis: 1, pos: 0, flip: true },
      items: [{ latex: String.raw`(x^2+y^2+z^2-3/4)^2=x^2+y^2`, options: { color: '#fa7e19' } }],
    },
    {
      // 一覧の形は X・Y・Z を値の定義で置いていたが、座標の式を値にできないので関数の定義に書き換えた
      label: 'デュパンのサイクライド — トーラスを原点で反転した面（反転を関数 P・Q・R に）',
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`P\left(x,y,z\right)=\frac{x}{x^2+y^2+z^2}` },
        { latex: String.raw`Q\left(x,y,z\right)=\frac{y}{x^2+y^2+z^2}` },
        { latex: String.raw`R\left(x,y,z\right)=\frac{z}{x^2+y^2+z^2}` },
        {
          latex: String.raw`\left(\left(P\left(x,y,z\right)-1\right)^2+Q\left(x,y,z\right)^2+R\left(x,y,z\right)^2+\frac{15}{4}\right)^2=16\left(\left(P\left(x,y,z\right)-1\right)^2+Q\left(x,y,z\right)^2\right)`,
          options: { color: '#1a9ea0' },
        },
      ],
    },

    // ---- 特異点のある代数曲面 ----
    {
      label: 'スタイナーのローマ曲面 — 自分と交わりながら閉じた 4 次曲面',
      view: { dims: 3, half: 0.6 },
      items: [{ latex: String.raw`x^2 y^2 + y^2 z^2 + z^2 x^2 - x y z = 0`, options: { color: '#c74440' } }],
    },
    {
      label: 'ローマ曲面を z = 0.1 で切る — 切り口は原点で触れ合う 2 枚の葉の形',
      view: { dims: 3, half: 0.6 },
      cut: { axis: 2, pos: 0.1 },
      items: [{ latex: String.raw`x^2y^2+y^2z^2+z^2x^2=xyz`, options: { color: '#c74440' } }],
    },
    {
      label: 'ケーリーの 3 次曲面（1/x + 1/y + 1/z + 1 = 0 の分母を払った形。原点で円錐のようにとがる）',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`x y z + x y + y z + z x = 0`, options: { color: '#388c46' } }],
    },
    {
      label: 'ケーリーの 3 次曲面 — 正四面体の 4 つの頂点でとがる形（x² + y² + z² + 2xyz = 1）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`x^2+y^2+z^2+2xyz=1`, options: { color: '#388c46' } }],
    },
    {
      label: 'ホイットニーの傘 x² = y²z — 面が z 軸の上で折り返す',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`x^2 - y^2 z = 0`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'ホイットニーの傘に、媒介変数 (uv, u, v²) の格子を重ねる',
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`x^2=y^2z`, options: { color: '#2d70b3', opacity: 0.6 } },
        {
          latex: String.raw`\left(uv,u,v^2\right)`,
          options: {
            color: '#c74440',
            opacity: 0,
            ranges: { u: ['-1.4', '1.4'], v: ['-1.4', '1.4'] },
            grid: { enabled: true, x: 0, y: 0, z: 0, u: 14, v: 14, width: 1 },
          },
        },
      ],
    },
    {
      label: 'クレブシュの 3 次曲面（展開した形）— 27 本の直線が全部この面の上にある',
      view: { dims: 3, half: 2 },
      items: [
        {
          latex: String.raw`81(x^3 + y^3 + z^3) - 189(x^2 y + x^2 z + y^2 x + y^2 z + z^2 x + z^2 y) + 54 x y z + 126(x y + y z + z x) - 9(x^2 + y^2 + z^2) - 9(x + y + z) + 1 = 0`,
          options: { color: '#fa7e19' },
        },
      ],
    },
    {
      label: 'クレブシュの 3 次曲面を対称な式で x³ + y³ + z³ + 1 = (x + y + z + 1)³',
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`x^3+y^3+z^3+1-(x+y+z+1)^3=0`, options: { color: '#fa7e19' } }],
    },
    {
      label: 'バルトの 6 次曲面（φ は黄金比。正二十面体の対称でとがった点が並ぶ）',
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`\phi=(1+\sqrt5)/2` },
        { latex: String.raw`4(\phi^2x^2-y^2)(\phi^2y^2-z^2)(\phi^2z^2-x^2)=(1+2\phi)(x^2+y^2+z^2-1)^2`, options: { color: '#6042a6' } },
      ],
    },
    {
      label: 'クンマー曲面（右辺の係数 1.5 の形）— 4 次曲面でとがった点の数が最多になる仲間',
      view: { dims: 3, half: 2.5 },
      items: [{ latex: String.raw`(x^2 + y^2 + z^2 - 1)^2 - 1.5\left((z-1)^2 - 2x^2\right)\left((z+1)^2 - 2y^2\right) = 0`, options: { color: '#c74440' } }],
    },
    {
      label: 'クンマー曲面の仲間を a で変える（a = 1.3 から。とがった点を保ったまま形が変わる）',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: String.raw`a=1.3`, param: 'a', options: slider(0.6, 1.7) },
        { latex: String.raw`(x^2+y^2+z^2-a^2)^2=\frac{3a^2-1}{3-a^2}((1-z)^2-2x^2)((1+z)^2-2y^2)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: 'ツバメの尾 — t⁴ + xt² + yt + z が重根 t = u を持つ (x, y, z) の面（媒介変数 u, v）',
      view: { dims: 3, half: 5 },
      items: [
        {
          latex: String.raw`(v,-4u^3-2vu,3u^4+vu^2)`,
          options: { color: '#1a9ea0', ranges: { u: [String.raw`-1.5`, String.raw`1.5`], v: [String.raw`-4`, String.raw`4`] } },
        },
      ],
    },

    // ---- 回転面・2 次曲面・ねじれた面 ----
    {
      label: '二葉双曲面 z² − x² − y² = 1 — 上と下の 2 枚に分かれる',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z^2-x^2-y^2=1`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'カテノイド x² + y² = cosh² z — 懸垂線を回した極小曲面',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`x^2+y^2=\cosh^2 z`, options: { color: '#388c46' } }],
    },
    {
      label: 'プリュッカーのコノイド z(x² + y²) = 2xy — 高さが向きだけで決まる（z = sin 2θ）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`z(x^2+y^2)=2xy`, options: { color: '#fa7e19' } }],
    },
    {
      label: 'シェルクの第 1 曲面 eᶻ cos x = cos y — 鞍が市松模様にくり返す極小曲面',
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`e^z \cos(x) - \cos(y) = 0`, options: { color: '#6042a6' } }],
    },
    {
      label: 'シェルクの第 1 曲面を 1 区画だけ（|x|, |y| < π/2 の条件つき）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`e^z\cos x=\cos y,-\pi/2<x<\pi/2,-\pi/2<y<\pi/2`, options: { color: '#6042a6' } }],
    },

    // ---- 立体と、穴のある面 ----
    {
      label: 'シュタインメッツ立体 — 直交する 2 本の円柱の重なり',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`\{(x,y,z)\mid x^2+y^2\le1,x^2+z^2\le1\}`, options: { color: '#1a9ea0' } }],
    },
    {
      label: '3 本の円柱の重なり — 丸みのある立方体のような立体',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`\{(x,y,z)\mid x^2+y^2\le1,y^2+z^2\le1,z^2+x^2\le1\}`, options: { color: '#1a9ea0' } }],
    },
    {
      label: 'ハート形の 6 次曲面 (x² + 9y²/4 + z² − 1)³ = z³(x² + 9y²/80)',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`(x^2+(9/4)y^2+z^2-1)^3=z^3(x^2+(9/80)y^2)`, options: { color: '#c74440' } }],
    },
    {
      label: 'プレッツェル形の面 — 2 つの円の式の積の 2 乗 + z² = c（a で輪の大きさ、c で管の太さ）',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: String.raw`a=0.9`, param: 'a', options: slider(0.5, 1.5) },
        { latex: String.raw`c=0.05`, param: 'c', options: slider(0, 0.5) },
        { latex: String.raw`((((x-1)^2+y^2-a^2)((x+1)^2+y^2-a^2)))^2+z^2=c`, options: { color: '#fa7e19' } },
      ],
    },
    {
      label: '穴の 2 つある面 — 8 の字の曲線を太らせる（右辺の 0.025 が太さ）',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`(x^2(1-x^2)-y^2)^2+0.5z^2=0.025(1+x^2+y^2+z^2)`, options: { color: '#388c46' } }],
    },
    {
      label: '直交する 3 つの円を太らせる（f = 0 で円だけ、f を上げると管がつながる）',
      view: { dims: 3, half: 1.6 },
      items: [
        { latex: String.raw`f=0.05`, param: 'f', options: slider(0, 0.3) },
        { latex: String.raw`((x^2+y^2-1)^2+z^2)((y^2+z^2-1)^2+x^2)((z^2+x^2-1)^2+y^2)=f^2(1+x^2+y^2+z^2)`, options: { color: '#2d70b3' } },
      ],
    },
    ...FV16B_NAMED,
  ],
}
