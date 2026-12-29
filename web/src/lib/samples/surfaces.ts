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
      label: 'トーラスの陰関数表示（中心の円からの距離）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`\left(\sqrt{x^2 + y^2} - 2\right)^2 + z^2 = 0.6^2`, options: { color: '#6042a6' } }],
    },
    {
      label: 'ホーントーラス（穴が 1 点になる場合）',
      view: { dims: 3, half: 2.5 },
      items: [{ latex: String.raw`(x^2+y^2+z^2)^2=4(x^2+y^2)`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'スピンドルトーラス（自分と交わる場合）',
      view: { dims: 3, half: 2 },
      // 視点は y < 0 の側にあるので、y ≥ 0 の側を残して切り口を手前に向ける
      cut: { axis: 1, pos: 0, flip: true },
      items: [{ latex: String.raw`(x^2+y^2+z^2-3/4)^2=x^2+y^2`, options: { color: '#fa7e19' } }],
    },
    {
      // 一覧の形は X・Y・Z を値の定義で置いていたが、座標の式を値にできないので関数の定義に書き換えた
      label: 'デュパンのサイクライド（トーラスの反転）',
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
      label: 'シュタイナーのローマ曲面（4 次式の陰関数）',
      view: { dims: 3, half: 0.6 },
      items: [{ latex: String.raw`x^2 y^2 + y^2 z^2 + z^2 x^2 - x y z = 0`, options: { color: '#c74440' } }],
    },
    {
      label: 'ローマ曲面の断面（z = 0.1）',
      view: { dims: 3, half: 0.6 },
      cut: { axis: 2, pos: 0.1 },
      items: [{ latex: String.raw`x^2y^2+y^2z^2+z^2x^2=xyz`, options: { color: '#c74440' } }],
    },
    {
      label: 'ケーリーの三次曲面（原点が特異点の形）',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`x y z + x y + y z + z x = 0`, options: { color: '#388c46' } }],
    },
    {
      label: 'ケーリーの三次曲面（4 つの特異点が見える形）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`x^2+y^2+z^2+2xyz=1`, options: { color: '#388c46' } }],
    },
    {
      label: 'ホイットニーの傘 x² = y²z',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`x^2 - y^2 z = 0`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'ホイットニーの傘の媒介変数表示 (uv, u, v²)',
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
      label: 'クレブシュの三次曲面（展開した式）',
      view: { dims: 3, half: 2 },
      items: [
        {
          latex: String.raw`81(x^3 + y^3 + z^3) - 189(x^2 y + x^2 z + y^2 x + y^2 z + z^2 x + z^2 y) + 54 x y z + 126(x y + y z + z x) - 9(x^2 + y^2 + z^2) - 9(x + y + z) + 1 = 0`,
          options: { color: '#fa7e19' },
        },
      ],
    },
    {
      label: 'クレブシュの三次曲面（対称な式）',
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`x^3+y^3+z^3+1-(x+y+z+1)^3=0`, options: { color: '#fa7e19' } }],
    },
    {
      label: 'バルトの六次曲面（正二十面体の対称性）',
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`\phi=(1+\sqrt5)/2` },
        { latex: String.raw`4(\phi^2x^2-y^2)(\phi^2y^2-z^2)(\phi^2z^2-x^2)=(1+2\phi)(x^2+y^2+z^2-1)^2`, options: { color: '#6042a6' } },
      ],
    },
    {
      label: 'クンマー曲面の係数を変えた四次曲面',
      view: { dims: 3, half: 2.5 },
      items: [{ latex: String.raw`(x^2 + y^2 + z^2 - 1)^2 - 1.5\left((z-1)^2 - 2x^2\right)\left((z+1)^2 - 2y^2\right) = 0`, options: { color: '#c74440' } }],
    },
    {
      label: 'クンマー曲面の族（スライダー a）',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: String.raw`a=1.3`, param: 'a', options: slider(0.6, 1.7) },
        { latex: String.raw`(x^2+y^2+z^2-a^2)^2=\frac{3a^2-1}{3-a^2}((1-z)^2-2x^2)((1+z)^2-2y^2)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: 'つばめの尾（4次多項式が重根をもつ係数の曲面）',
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
      label: '二葉双曲面 z² − x² − y² = 1',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z^2-x^2-y^2=1`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'カテノイド（懸垂線の回転面）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`x^2+y^2=\cosh^2 z`, options: { color: '#388c46' } }],
    },
    {
      label: 'プリュッカーのコノイド z(x² + y²) = 2xy',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`z(x^2+y^2)=2xy`, options: { color: '#fa7e19' } }],
    },
    {
      label: 'シェルクの第1曲面（陰関数による周期的な表示）',
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`e^z \cos(x) - \cos(y) = 0`, options: { color: '#6042a6' } }],
    },
    {
      label: 'シェルクの第1曲面の 1 区画（範囲の制限）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`e^z\cos x=\cos y,-\pi/2<x<\pi/2,-\pi/2<y<\pi/2`, options: { color: '#6042a6' } }],
    },

    // ---- 立体と、穴のある面 ----
    {
      label: 'シュタインメッツの立体（集合の内包的記法・半径 1）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`\{(x,y,z)\mid x^2+y^2\le1,x^2+z^2\le1\}`, options: { color: '#1a9ea0' } }],
    },
    {
      label: '3 本の円柱の共通部分',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`\{(x,y,z)\mid x^2+y^2\le1,y^2+z^2\le1,z^2+x^2\le1\}`, options: { color: '#1a9ea0' } }],
    },
    {
      label: 'ハート形の六次曲面',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`(x^2+(9/4)y^2+z^2-1)^3=z^3(x^2+(9/80)y^2)`, options: { color: '#c74440' } }],
    },
    {
      label: '2 つの円を太らせた曲面（種数の変化）',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: String.raw`a=0.9`, param: 'a', options: slider(0.5, 1.5) },
        { latex: String.raw`c=0.05`, param: 'c', options: slider(0, 0.5) },
        { latex: String.raw`((((x-1)^2+y^2-a^2)((x+1)^2+y^2-a^2)))^2+z^2=c`, options: { color: '#fa7e19' } },
      ],
    },
    {
      label: '種数 2 の閉曲面（8 の字曲線のまわり）',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`(x^2(1-x^2)-y^2)^2+0.5z^2=0.025(1+x^2+y^2+z^2)`, options: { color: '#388c46' } }],
    },
    {
      label: '直交する 3 つの円を太らせた曲面',
      view: { dims: 3, half: 1.6 },
      items: [
        { latex: String.raw`f=0.05`, param: 'f', options: slider(0, 0.3) },
        { latex: String.raw`((x^2+y^2-1)^2+z^2)((y^2+z^2-1)^2+x^2)((z^2+x^2-1)^2+y^2)=f^2(1+x^2+y^2+z^2)`, options: { color: '#2d70b3' } },
      ],
    },
    ...FV16B_NAMED,
  ],
}
