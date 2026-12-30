// 欄「名前のある曲線（陰関数）」（文書 23 の ST6）。名前の付いた平面曲線のうち、x と y の方程式で書けるもの。
// 2D の表示にして、見どころ（尖り・ループ・漸近線・つながり方）が収まる範囲にしてある。a・b・c・p は動かして形の変わり目を見るスライダー。
import type { SampleGroup } from '../samples'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })

export const GROUP: SampleGroup = {
  field: 'グラフと座標',
  title: '名前のある曲線（陰関数）',
  samples: [
    {
      label: 'ベルヌーイのレムニスケート',
      flat: true,
      view: { dims: 3, half: 1.4 },
      items: [{ latex: String.raw`(x^2+y^2)^2=x^2-y^2` }],
    },
    {
      label: 'デカルトの葉線 x³ + y³ = 3xy と漸近線の向き',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`x^3+y^3=3xy` }],
    },
    {
      label: 'ディオクレスのシッソイド (2 − x)y² = x³',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`(2-x)y^2=x^3` }],
    },
    {
      label: 'アステロイドの陰関数表示',
      flat: true,
      view: { dims: 3, half: 1.4 },
      items: [{ latex: String.raw`(x^2+y^2-1)^3+27x^2y^2=0` }],
    },
    {
      label: 'カージオイドの陰関数表示',
      flat: true,
      view: { dims: 3, half: 2.5 },
      items: [{ latex: String.raw`(x^2+y^2-x)^2=x^2+y^2` }],
    },
    {
      label: 'パスカルの蝸牛形（リマソン）と内側の輪',
      flat: true,
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: 'a=0.6', param: 'a', options: slider(0, 1.6) },
        { latex: String.raw`(x^2+y^2-x)^2=a^2(x^2+y^2)` },
      ],
    },
    {
      label: 'カッシーニの卵形線（距離の積と連結成分）',
      flat: true,
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: 'b=0.8', param: 'b', options: slider(0.2, 2) },
        { latex: String.raw`((x-1)^2+y^2)((x+1)^2+y^2)=b^4` },
      ],
    },
    {
      label: '悪魔の曲線 y⁴ − 4y² = x⁴ − x²',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`y^4-4y^2=x^4-x^2` }],
    },
    {
      label: 'ジェロノのレムニスケート y² = x²(1 − x²)',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`y^2=x^2(1-x^2)` }],
    },
    {
      label: '極方程式 r = cos²θ の曲線 (x² + y²)³ = x⁴',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`(x^2+y^2)^3=x^4` }],
    },
    {
      label: 'ストロフォイド (1 − x)y² = x²(1 + x)',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(1-x)y^2=x^2(1+x)` }],
    },
    {
      label: 'アーネシの曲線 (1 + x²)y = 1',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(1+x^2)y=1` }],
    },
    {
      label: 'スリューズのコンコイド (x + 1)(x² + y²) = 2x²',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`(x+1)(x^2+y^2)=2x^2` }],
    },
    {
      label: 'ニコメデスのコンコイド (x − 1)²(x² + y²) = 4x²',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(x-1)^2(x^2+y^2)=4x^2` }],
    },
    {
      label: '梨形曲線 y² = x³(1 − x)',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`y^2=x^3(1-x)` }],
    },
    {
      label: 'バイコーン（二角帽子形の曲線）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`y^2(1-x^2)=(x^2+2y-1)^2` }],
    },
    {
      label: 'エウドクソスのカンピュレー x⁴ = x² + y²',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`x^4=x^2+y^2` }],
    },
    {
      label: 'マクローリンの三等分曲線',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(x+1)y^2=x^2(3-x)` }],
    },
    {
      label: '三次関数 y = x³ − x と x 軸との交点',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`y=x^3-x` }],
    },
    {
      label: '楕円曲線 y² = x³ − x（2 つの連結成分）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`y^2=x^3-x` }],
    },
    {
      label: '三次曲線の特異点（結節点・尖点・孤立点）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'c=1', param: 'c', options: slider(-2, 2) },
        { latex: String.raw`y^2=x^2(x+c)` },
      ],
    },
    {
      label: '半立方放物線（ニールの放物線）y² = x³',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`y^2=x^3` }],
    },
    {
      label: '六葉の曲線 r = |cos 3θ| の陰関数表示',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`(x^2+y^2)^4=(x^3-3xy^2)^2` }],
    },
    {
      label: '超楕円 |x|^(1/3) + |y|^(1/3) = 1 の尖点',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`\lvert x\rvert^{1/3}+\lvert y\rvert^{1/3}=1` }],
    },
    {
      label: 'フェルマー三次曲線 z³ + w³ = 1（複素数の範囲）',
      view: { dims: 4, half: 5 },
      items: [{ latex: String.raw`\left(z,w\right)\in\mathbb C^2` }, { latex: 'z^3+w^3=1' }],
    },
    {
      label: 'デカルトの卵形線 r₁ + 2r₂ = 4',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`\sqrt{(x-1)^2+y^2}+2\sqrt{(x+1)^2+y^2}=4` }],
    },
    {
      label: '三葉のバラ曲線（正葉線）の陰関数表示',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`(x^2+y^2)^2=x^3-3xy^2` }],
    },
    {
      label: 'ケーリーの六次曲線',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`4(x^2+y^2-x)^3=27(x^2+y^2)^2` }],
    },
    {
      label: '二葉線 (x² + y²)² = 4xy²',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`(x^2+y^2)^2=4xy^2` }],
    },
    {
      label: '三葉線 (x² + y²)(y² + x(x + 1)) = 4xy²',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`(x^2+y^2)(y^2+x(x+1))=4xy^2` }],
    },
    {
      label: 'スリューズの真珠曲線 y² = x³(1 − x)ᵖ',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: 'p=3', param: 'p', options: slider(1, 8) },
        { latex: String.raw`y^2=x^3(1-x)^p,\ 0\le x\le1` },
      ],
    },
    {
      label: '三次曲線 y² = x(x² − 2x + c) の連結成分',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'c=0.5', param: 'c', options: slider(0, 2) },
        { latex: String.raw`y^2=x(x^2-2x+c)` },
      ],
    },
    {
      label: 'ニュートンの三叉曲線 xy = x³ − 2x² + 1',
      flat: true,
      view: { dims: 3, half: 6 },
      items: [{ latex: String.raw`xy=x^3-2x^2+1` }],
    },
    {
      label: 'トーラスの軸に平行な断面（スピリック曲線）',
      flat: true,
      view: { dims: 3, half: 3.5 },
      items: [
        { latex: 'c=0', param: 'c', options: slider(0, 3) },
        { latex: String.raw`(3+c^2+x^2+y^2)^2=16(x^2+c^2)` },
      ],
    },
  ],
}
