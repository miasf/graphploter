// 欄「隠れた座標で切る」「隠れた座標の解」「どこまでも動かして残る形」: 見えていない座標 w の値だけで、断面が出たり消えたりする式。
// 前半は w を動かして形の変わり目を見る例、後半は w だけの式（影のどの点の上でも、当てはまる w は同じ）。端を含むか・重なった解・
// 値の無い所・0 が続く所を、式の下の「断面」の札で確かめられる。答えは shadowWalk.test.ts・fiber.test.ts・figures_nd.rs のテストにもある
import type { Sample, SampleGroup, SampleItem } from '../samples.ts'
import { BLUE, GREEN, ORANGE, PURPLE, RED } from './live.ts'

const F = String.raw

/** w を動かして開く、4 次元の図形 1 つ */
const cut = (label: string, latex: string, color: string, half: number, range: [number, number], more: Partial<SampleItem['options']> = {}): Sample => ({
  label,
  items: [{ latex, options: { color, opacity: 0.85, ...more } }],
  view: { dims: 4, half, playSlice: 3, sliceRange: range },
})
/** 影と断面の札を開いて見る式（図は止めておく） */
const card = (label: string, rows: string[], range: [number, number] = [-2, 2], half = 1.5): Sample => ({
  label,
  openFolder: rows.length > 1,
  items: rows.map((latex, k) => ({ latex, options: { color: [BLUE, ORANGE][k], ...(k === 0 ? { shadow: { open: true as const } } : {}) } })),
  view: { dims: 4, half, sliceRange: range },
})

export const FOUR_CUT: SampleGroup = {
  field: '高次元',
  title: '隠れた座標で切る',
  samples: [
    cut('離れていく 2 つの泡 — w を動かすと、重なっていた 2 つの球が左右に離れる。交わりの円は半径 √(1 − w²) で縮み、w = 1 で 1 点、その先で 2 つに分かれる',
      F`((x-w)^2+y^2+z^2-1)((x+w)^2+y^2+z^2-1)=0`, BLUE, 2.6, [0, 1.5], { opacity: 0.55 }),
    cut('穴のふさがるドーナツ — 切る値 w がそのまま管の太さ。w = 0 では半径 2 の円だけ、w = 1 でふつうのドーナツ、w = 2 で真ん中の穴がちょうど閉じる',
      F`(\sqrt{x^2+y^2}-2)^2+z^2=w^2`, ORANGE, 4.2, [0, 2]),
    cut('2 枚の面が 1 枚につながる — w < 0 では上下に離れた 2 枚、w = 0 で先どうしが触れて円錐、w > 0 で真ん中のつながった 1 枚になる',
      F`x^2+y^2-z^2=w`, GREEN, 2.5, [-1, 1]),
    {
      label: '隠れた座標が 2 つある球 — w = 0.6 に止めて w₂ を動かす。残る球の半径は √(0.64 − w₂²)。w₂ = ±0.8 で 1 点、その外では何も無い',
      items: [{ latex: 'x^2+y^2+z^2+w^2+w_2^2=1', options: { color: PURPLE, opacity: 0.85 } }],
      view: { dims: 5, half: 1.2, playSlice: 4, sliceRange: [-1, 1], sliceAt: { 3: 0.6 } },
    },
    cut('通りすぎる箱 — w を動かすと、1 辺 2 の箱が右へ進み、画面の外へ出ていく。w = 3 を越えると見えなくなるが、無くなったのではなく、見ている範囲の外にあるだけ',
      F`\max(\lvert x-w\rvert,\lvert y\rvert,\lvert z\rvert)\le1`, GREEN, 2, [0, 4]),
    cut('整数の所にだけある球 — w が整数のときだけ、球が現れる。w を動かすと、−2, −1, 0, 1, 2 の 5 回だけ見えて、その間には何も無い',
      F`x^2+y^2+z^2\le1,\quad w\in\mathbb{Z}`, BLUE, 1.5, [-2, 2]),
    cut('ななめに縮む輪 — 平面 x + y + z = w と球の交わり。w を動かすと輪が斜めの向きに進みながら縮み、w = ±√3 で 1 点になって消える',
      F`x+y+z=w,\quad x^2+y^2+z^2=1`, RED, 1.4, [-2, 2], { lineWidth: 5 }),
    {
      label: '離れた所を軸に 2 回まわす — 点 p を、c を中心に α だけ、続けて β だけ回す。まわす順を式の右から読む。α・β を π/2 にすると (1, 1, 3, 4)',
      openFolder: true,
      items: [
        { latex: F`\alpha=0`, param: 'alpha', options: { slider: { min: 0, max: 1.5708, complex: false, stack: false, step: 0.01, stepExpr: '0.01' } } },
        { latex: F`\beta=0`, param: 'beta', options: { slider: { min: 0, max: 1.5708, complex: false, stack: false, step: 0.01, stepExpr: '0.01' } } },
        { latex: 'c=(1,2,3,4)', options: { color: GREEN } },
        { latex: 'p=(2,2,3,4)', options: { color: BLUE } },
        { latex: F`q=c+R_{yw}(\beta)R_{xw}(\alpha)(p-c)`, options: { color: RED } },
      ],
      view: { dims: 4, half: 5 },
    },
  ],
}

/** w を実数全体で動かしたとき通る範囲（薄い層）と、今の w の切り口。境目は w の 2 次式の判別式（tests/nd_view.rs で照らし合わせる） */
const whole = (label: string, latex: string, color: string, half: number, range: [number, number]): Sample => ({
  label,
  items: [{ latex, options: { color, hidden: { mode: 'slice', shell: true, count: 5, colormap: 'viridis', opacity: 'flat', density: 0.5 }, ranges: { w: [F`-\infty`, F`\infty`] } } }],
  view: { dims: 4, half, playSlice: 3, sliceRange: range },
})

export const WHOLE_SWEEPS: SampleGroup = {
  field: '高次元',
  title: 'どこまでも動かして残る形',
  samples: [
    whole('はみ出さない球の列 — 中心が w、半径 √(1 + w²/4) の球。w をどこまで動かしても、薄い一葉双曲面 3(y² + z²) − x² = 3 の外へは出ない',
      F`(x-w)^2+y^2+z^2=1+\frac{w^2}{4}`, BLUE, 5, [-4, 4]),
    whole('球が掃く 2 つの円錐 — 中心 (w, 0, 0)、半径 |w| の球から内側をくり抜いた式。通るのは x² ≥ y² + z² の円錐の中だけ',
      F`w^2-2xw+y^2+z^2=0`, ORANGE, 4, [-3, 3]),
    whole('迷路の片側だけ — 左辺が w² なので、負になる所へは入れない。残るのは、空間を 2 つに分けるジャイロイドの片側',
      F`\sin x\cos y+\sin y\cos z+\sin z\cos x=w^2`, GREEN, 5, [-1.2, 1.2]),
    whole('ねじれたすき間 — w の 2 次式 x²w² + yw + z² = 0 に解がある所だけ。残るのは |y| ≥ 2|xz| で、4 枚の曲がった面が境目',
      F`x^2w^2+yw+z^2=0`, PURPLE, 2.5, [-3, 3]),
    whole('中身の詰まったハート — w = 0 でいちばん大きく、w が 0 から離れると縮んで消える。全部を重ねると、ハートの中身がすき間なく埋まる',
      F`x^2z^3+\frac{9}{80}y^2z^3-\left(x^2+\frac94y^2+z^2-1\right)^3=w^2`, RED, 1.5, [-1, 1]),
  ],
}

export const HIDDEN_SOLUTIONS: SampleGroup = {
  field: '高次元',
  title: '隠れた座標の解',
  samples: [
    card('端は入らない — w² < 1。左の影はどこを押しても −1 < w < 1 で、ちょうど w = ±1 に切ると何も無い', ['w^2<1']),
    card('真ん中だけ抜ける — w² ≥ 1。当てはまる w は左右の 2 つに分かれ、端の ±1 は入る', [F`w^2\ge1`]),
    card('2 つの値でだけ現れる — (w² − 1)² ≤ 0。0 より小さくはならないので、0 になる w = −1 と 1 だけが残る', [F`(w^2-1)^2\le0`]),
    card('いつでも当てはまる — w² + 3 ≥ 0。どこで切っても、全部の点が入る', [F`w^2+3\ge0`]),
    card('あと少しで届かない — (w − 0.375)² + 10⁻⁹ = 0。いちばん小さい所でも 0 にならないので、解は 1 つも無い', [F`(w-0.375)^2+10^{-9}=0`]),
    card('くっつきそうな 2 つの解 — (w − 0.375)² = 10⁻⁸。差は 0.0002 しかないが、0.3749 と 0.3751 の 2 つ', [F`(w-0.375)^2-10^{-8}=0`]),
    card('片側だけが正 — 1/(w − 0.375) > 0。0.375 より大きい所だけ。ちょうど 0.375 では値が無く、解にも入らない', [F`\frac1{w-0.375}>0`]),
    card('値のある所だけ — √(1 − w²) ≥ 0。−1 から 1 の外では、実数の値が無い', [F`\sqrt{1-w^2}\ge0`]),
    card('同じ間をあけて 17 個 — sin 4πw = 0。−2 から 2 までに、1/4 ごとに並ぶ。両端の −2 と 2 も数える', [F`\sin(4\pi w)=0`]),
    card('ふちの無い 2 つのすき間 — (w² − 1)(w² − 1/4) < 0。左右に 1 つずつで、どちらの端も入らない', [F`(w^2-1)(w^2-1/4)<0`]),
    card('折れた先の 1 点 — |w − 0.37| = 0。0 をまたがずに触れるだけの、とがった解', [F`\lvert w-0.37\rvert=0`]),
    card('0 が続く所 — |w| が 0.5 までは、ずっと 0。解は点でなく区間 −0.5 ≤ w ≤ 0.5 で、両端も入る', [F`\max(0,\lvert w\rvert-0.5)=0`]),
    card('2 つの条件ではさむ — w ≥ 0 と w ≤ 1。切る値を −1, 0, 1, 2 と動かすと、空・全部・全部・空と変わる', [F`w\ge0,\quad w\le1`]),
    card('< と ≤ のちがい — 端の w = 1 で切ると、上の行は空、下の行は全部の点。ほかの所では同じ', ['w^2<1', F`w^2\le1`]),
    card('球の外側の影 — 影は全部に広がる。真ん中の上には |w| ≥ 1 だけが残り、影の球の外へ出ると、どの w でもよくなる', [F`x^2+y^2+z^2+w^2\ge1`]),
    card('答えのある行と、無い行 — 上の行は原点の上で w ≥ 0、下の行はどこを押しても解が無い。行の「断面」を押しかえて比べる', [F`x^2+y^2+z^2\le1,\quad w\ge0`, 'w^2<0']),
  ],
}
