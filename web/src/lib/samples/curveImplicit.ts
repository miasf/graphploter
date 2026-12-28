// 欄「名前のある曲線（陰関数）」（文書 23 の ST6）。名前の付いた平面曲線のうち、x と y の方程式で書けるもの。
// 2D の表示にして、見どころ（尖り・ループ・漸近線・つながり方）が収まる範囲にしてある。a・b・c・p は動かして形の変わり目を見るスライダー。
import type { SampleGroup } from '../samples'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })

export const GROUP: SampleGroup = {
  field: 'グラフと座標',
  title: '名前のある曲線（陰関数）',
  samples: [
    {
      label: 'レムニスケート (x²+y²)² = x²−y²（原点で交わる横向きの 8 の字）',
      flat: true,
      view: { dims: 3, half: 1.4 },
      items: [{ latex: String.raw`(x^2+y^2)^2=x^2-y^2` }],
    },
    {
      label: 'デカルトの葉線 x³+y³ = 3xy（第 1 象限の輪と、斜めに伸びる 2 本の枝）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`x^3+y^3=3xy` }],
    },
    {
      label: 'シソイド (2−x)y² = x³（原点の尖りと、x = 2 に近づく枝）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`(2-x)y^2=x^3` }],
    },
    {
      label: 'アステロイドの陰関数の形 (x²+y²−1)³+27x²y² = 0（軸の上の 4 つの尖り）',
      flat: true,
      view: { dims: 3, half: 1.4 },
      items: [{ latex: String.raw`(x^2+y^2-1)^3+27x^2y^2=0` }],
    },
    {
      label: 'カージオイド (x²+y²−x)² = x²+y²（原点に尖りが 1 つのハート形）',
      flat: true,
      view: { dims: 3, half: 2.5 },
      items: [{ latex: String.raw`(x^2+y^2-x)^2=x^2+y^2` }],
    },
    {
      label: 'リマソン (x²+y²−x)² = a²(x²+y²)（a が 1 を越えると内側の輪が消える）',
      flat: true,
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: 'a=0.6', param: 'a', options: slider(0, 1.6) },
        { latex: String.raw`(x^2+y^2-x)^2=a^2(x^2+y^2)` },
      ],
    },
    {
      label: 'カッシーニの卵形線（b で 2 つの輪がつながり 1 つになる）',
      flat: true,
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: 'b=0.8', param: 'b', options: slider(0.2, 2) },
        { latex: String.raw`((x-1)^2+y^2)((x+1)^2+y^2)=b^4` },
      ],
    },
    {
      label: '悪魔の曲線 y⁴−4y² = x⁴−x²（中央の 8 の字と、上下に開く 2 本の枝）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`y^4-4y^2=x^4-x^2` }],
    },
    {
      label: '8 の字曲線 y² = x²(1−x²)（原点で交わる細い 8 の字）',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`y^2=x^2(1-x^2)` }],
    },
    {
      label: '二葉曲線 (x²+y²)³ = x⁴（x 軸方向に伸びる 2 枚の花びら）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`(x^2+y^2)^3=x^4` }],
    },
    {
      label: 'ストロフォイド (1−x)y² = x²(1+x)（輪と、x = 1 に近づく枝）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(1-x)y^2=x^2(1+x)` }],
    },
    {
      label: 'アニェージの曲線 (1+x²)y = 1（真ん中が高い山と、y = 0 に近づく裾）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(1+x^2)y=1` }],
    },
    {
      label: 'スリューズのコンコイド (x+1)(x²+y²) = 2x²（原点で交わる輪と、x = −1 に近づく枝）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`(x+1)(x^2+y^2)=2x^2` }],
    },
    {
      label: 'ニコメデスのコンコイド (x−1)²(x²+y²) = 4x²（左の小さな輪と、x = 1 をはさむ枝）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(x-1)^2(x^2+y^2)=4x^2` }],
    },
    {
      label: '梨形曲線 y² = x³(1−x)（原点が尖り、x = 1 で丸く折り返す）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`y^2=x^3(1-x)` }],
    },
    {
      label: 'バイコーン y²(1−x²) = (x²+2y−1)²（(±1, 0) で尖る帽子形）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`y^2(1-x^2)=(x^2+2y-1)^2` }],
    },
    {
      label: 'カンピュレー x⁴ = x²+y²（左右 2 つの枝と、原点の孤立点）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`x^4=x^2+y^2` }],
    },
    {
      label: '三等分線 (x+1)y² = x²(3−x)（原点で交わる右の輪と、x = −1 に近づく枝）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`(x+1)y^2=x^2(3-x)` }],
    },
    {
      label: '三次関数のグラフ y = x³−x（0 と ±1 で x 軸と交わる）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`y=x^3-x` }],
    },
    {
      label: '楕円曲線 y² = x³−x（卵形の閉じた部分と、無限に伸びる枝）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`y^2=x^3-x` }],
    },
    {
      label: '三次曲線 y² = x²(x+c)（c の符号で、原点が交点か孤立点かが変わる）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'c=1', param: 'c', options: slider(-2, 2) },
        { latex: String.raw`y^2=x^2(x+c)` },
      ],
    },
    {
      label: 'ニールの放物線 y² = x³（原点が尖り、x ≥ 0 の 2 枝）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`y^2=x^3` }],
    },
    {
      label: '六葉のバラ (x²+y²)⁴ = (x³−3xy²)²（r = |cos 3θ| と同じ形）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`(x^2+y^2)^4=(x^3-3xy^2)^2` }],
    },
    {
      label: '星形の曲線 |x|^(1/3) + |y|^(1/3) = 1（軸の上に針のような細い尖り）',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`\lvert x\rvert^{1/3}+\lvert y\rvert^{1/3}=1` }],
    },
    {
      label: '複素数のフェルマー三次 z³ + w³ = 1（4 次元に広がる曲線）',
      view: { dims: 4, half: 5 },
      items: [{ latex: String.raw`\left(z,w\right)\in\mathbb C^2` }, { latex: 'z^3+w^3=1' }],
    },
    {
      label: 'デカルトの卵形線（2 つの焦点からの距離の和 r₁ + 2r₂ = 4）',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [{ latex: String.raw`\sqrt{(x-1)^2+y^2}+2\sqrt{(x+1)^2+y^2}=4` }],
    },
    {
      label: '三葉のバラ (x²+y²)² = x³−3xy²（片側に 3 枚の花びら）',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`(x^2+y^2)^2=x^3-3xy^2` }],
    },
    {
      label: '6 次のケーリー曲線 4(x²+y²−x)³ = 27(x²+y²)²（大きな輪と、原点の小さな輪）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`4(x^2+y^2-x)^3=27(x^2+y^2)^2` }],
    },
    {
      label: '2 枚葉 (x²+y²)² = 4xy²（原点でつながる右側の上下の葉）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`(x^2+y^2)^2=4xy^2` }],
    },
    {
      label: '3 枚葉 (x²+y²)(y²+x(x+1)) = 4xy²（原点のまわりの 3 つの葉）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`(x^2+y^2)(y^2+x(x+1))=4xy^2` }],
    },
    {
      label: '真珠形 y² = x³(1−x)^p（p = 1 は梨形。p を増やすと右端が細くなる）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: 'p=3', param: 'p', options: slider(1, 8) },
        { latex: String.raw`y^2=x^3(1-x)^p` },
      ],
    },
    {
      label: 'ニュートンの放物線 y² = x(x²−2x+c)（c が 1 を越えると卵形の輪が消える）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'c=0.5', param: 'c', options: slider(0, 2) },
        { latex: String.raw`y^2=x(x^2-2x+c)` },
      ],
    },
    {
      label: '三叉槍 xy = x³−2x²+1（y 軸と放物線に近づく 2 つの枝）',
      flat: true,
      view: { dims: 3, half: 6 },
      items: [{ latex: String.raw`xy=x^3-2x^2+1` }],
    },
    {
      label: 'トーラスの平行な断面 (3+c²+x²+y²)² = 16(x²+c²)（c で 2 円から 1 つの輪へ）',
      flat: true,
      view: { dims: 3, half: 3.5 },
      items: [
        { latex: 'c=0', param: 'c', options: slider(0, 3) },
        { latex: String.raw`(3+c^2+x^2+y^2)^2=16(x^2+c^2)` },
      ],
    },
  ],
}
