// 最近読めるようになった書き方のサンプル: 変数の宣言・体の拡大・写像で生成した群・写像を全部動かした値・積分方程式・番号つきの作用素・関数の階段図。
// 答えは手で確かめられる形だけ。どの行も、教科書に書く形のまま（回り道の書き換えをしない）
import type { SampleGroup, SampleItem } from '../samples.ts'
import { BLUE, GRAY, GREEN, ORANGE, PURPLE, RED, hidden, knob } from './live.ts'

const R = String.raw
const row = (latex: string, options: SampleItem['options'] = {}): SampleItem => ({ latex, options })
const thin = { color: GRAY, lineWidth: 1.5 }
const dot = (color: string) => ({ color, lineWidth: 8 })

/** 見えていない座標 w を lo〜hi で動かした、通過範囲の面 */
const swept = (color: string, lo: string, hi: string): SampleItem['options'] => ({
  color, opacity: 1, hidden: { mode: 'stack', count: 5, colormap: 'viridis', opacity: 'flat', density: 0.5 }, ranges: { w: [lo, hi] },
})

export const DECLARED: SampleGroup = {
  field: '高次元',
  title: '変数を宣言して描く',
  samples: [
    {
      label: '複素数の円を丸ごと見る — (x, y) ∈ ℂ² と決めた x² + y² = c。切り口は線、Im y も動かした跡は 1 枚の面',
      openFolder: true,
      items: [
        row(R`\left(x,y\right)\in\mathbb C^2`),
        knob('c', 1, -2, 2, 0.05),
        row('x^2+y^2=c', swept(BLUE, '-2', '2')),
      ],
      view: { dims: 4, half: 2.4, perspective: 0 },
    },
    {
      label: '複素数の放物線を丸ごと見る — (x, y) ∈ ℂ² の y = x² + c は、実数の放物線と、下向きのもう 1 本を 1 枚の面でつなぐ',
      openFolder: true,
      items: [
        row(R`\left(x,y\right)\in\mathbb C^2`),
        knob('c', 0, -1.5, 1.5, 0.05),
        row('y=x^2+c', swept(ORANGE, '-3', '3')),
      ],
      view: { dims: 4, half: 2.4, perspective: 0 },
    },
    {
      label: '複素数の上に実数の高さ — (z, u) ∈ ℂ × ℝ の u = |z|² と、傾けた平面 u = 2a Re z + 1 の交わり',
      openFolder: true,
      items: [
        row(R`\left(z,u\right)\in\mathbb C\times\mathbb R`),
        knob('a', 0.5, -1, 1, 0.05),
        row(R`u=\left|z\right|^2`, { color: BLUE, opacity: 0.55 }),
        row(R`u=2a\operatorname{Re}z+1`, { color: ORANGE, opacity: 0.45 }),
        row(R`u=\left|z\right|^2,\ \left|z-a\right|^2=1+a^2`, { color: RED, lineWidth: 5 }),
      ],
      view: { dims: 3, half: 3.2 },
    },
    {
      label: '3 つの複素数の 2 乗の和 — Z ∈ ℂ³ の Σ Zⱼ² = c。はじめの切り口は、円と双曲線が 2 点で交わった形',
      openFolder: true,
      items: [
        row(R`Z\in\mathbb C^3`),
        knob('c', 1, -1, 2, 0.05),
        row(R`\sum_{j=1}^{3}Z_j^2=c`, { color: PURPLE, lineWidth: 5 }),
      ],
      view: { dims: 6, half: 2.4, perspective: 0 },
    },
    {
      label: '5 つの文字を 3 行で縛る — (x, y, z, u, v) ∈ ℝ⁵ で x = u²・y = v²・z = u + kv。3 つとも成り立つ所を、u と v を動かして重ねると 1 枚の面',
      openFolder: true,
      items: [
        row(R`\left(x,y,z,u,v\right)\in\mathbb R^5`),
        knob('k', 1, 0.2, 2, 0.05),
        row('x=u^2', { color: ORANGE, visible: false }),
        row('y=v^2', { color: GREEN, visible: false }),
        row('z=u+kv', { color: PURPLE, visible: false }),
        row(R`\begin{cases}x=u^2\\ y=v^2\\ z=u+kv\end{cases}`, { ...swept(BLUE, '-1.5', '1.5'), ranges: { w: ['-1.5', '1.5'], w2: ['-1.5', '1.5'] } }),
      ],
      view: { dims: 5, half: 2.6, perspective: 0 },
    },
    {
      label: '組だけを書いて描く曲面 — (a, b) ∈ ℝ² と決めれば、(a, b, kab) の 1 行が鞍の形になる',
      openFolder: true,
      items: [
        row(R`\left(a,b\right)\in\mathbb R^2`),
        knob('k', 0.6, -1, 1, 0.05),
        row(R`\left(a,b,kab\right)`, { color: GREEN }),
      ],
      view: { dims: 3, half: 2.4 },
    },
    {
      label: '番号の付いた媒介変数 — u ∈ [−1, 1]² と書けば、u₁ と u₂ が −1 から 1 まで動く。k で面がねじれる',
      openFolder: true,
      items: [
        knob('k', 1, -2, 3, 0.05),
        row(R`\left(u_1,u_2,u_1^3-ku_1u_2^2\right)`, { color: PURPLE }),
        row(R`u\in\left[-1,1\right]^2`),
      ],
      view: { dims: 3, half: 1.5 },
    },
    {
      label: '4 つの球面が決める 1 点 — オレンジの球面の上に、ほかの 3 つの球面との交わりを円で描く。d = 0 のときだけ 3 つの円が 1 点（赤）で出会う',
      openFolder: true,
      items: [
        knob('p', 0.5, -0.8, 0.8, 0.05),
        knob('d', 0, -0.4, 1, 0.05),
        row('x^2+y^2+z^2=p^2+1', { color: ORANGE, opacity: 0.25 }),
        row(R`x^2+y^2+z^2=p^2+1,\ \left(x-2\right)^2+y^2+z^2=\left(p-2\right)^2+1`, { color: BLUE, lineWidth: 2.5 }),
        row(R`x^2+y^2+z^2=p^2+1,\ x^2+\left(y-2\right)^2+z^2=p^2+5`, { color: GREEN, lineWidth: 2.5 }),
        row(R`x^2+y^2+z^2=p^2+1,\ x^2+y^2+\left(z-2\right)^2=p^2+1+d`, { color: PURPLE, lineWidth: 2.5 }),
        row(R`x^2+y^2+z^2=p^2+1,\ \left(x-2\right)^2+y^2+z^2=\left(p-2\right)^2+1,\ x^2+\left(y-2\right)^2+z^2=p^2+5,\ x^2+y^2+\left(z-2\right)^2=p^2+1+d`, { color: RED, lineWidth: 16 }),
      ],
      view: { dims: 3, half: 1.5 },
    },
    {
      label: '片方だけ整数の組 — (n, x) ∈ ℤ × ℝ の x² = n + c。縦の n は整数の段にしか無いので、放物線は飛び飛びの点になる',
      flat: true,
      openFolder: true,
      items: [
        row(R`\left(n,x\right)\in\mathbb Z\times\mathbb R`),
        knob('c', 0, -3, 3, 0.1),
        row('x^2=n+c', dot(RED)),
      ],
      view: { dims: 3, half: 6, xy: [-5.5, 5.5, -3.6, 9.4] },
    },
  ],
}

export const BUILT: SampleGroup = {
  field: '式と計算',
  title: '体・群・写像を作って調べる',
  samples: [
    {
      label: '√2 と √3 を足した数の世界 — ℚ(√2, √3) の次数は 4。√6 は入り、√5 は入らない',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        row(R`L=\mathbb Q\left(\sqrt2,\sqrt3\right)`, { color: BLUE }),
        row(R`\left[L:\mathbb Q\right]=4`),
        row(R`\sqrt6\in L`, { color: GREEN }),
        row(R`\sqrt5\in L`, { color: RED }),
        row(R`\frac1{\sqrt2+\sqrt3}\in L`, { color: GREEN }),
      ],
    },
    {
      label: '2 つ足すのと、和を 1 つ足すのは同じ — ℚ(√2 + √3) = ℚ(√2, √3)。√2 だけでは半分の大きさ',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        row(R`K=\mathbb Q\left(\sqrt2\right)`, { color: ORANGE }),
        row(R`L=\mathbb Q\left(\sqrt2,\sqrt3\right)`, { color: BLUE }),
        row(R`\mathbb Q\left(\sqrt2+\sqrt3\right)=L`, { color: GREEN }),
        row('K=L', { color: RED }),
        row(R`\left[L:K\right]\left[K:\mathbb Q\right]=\left[L:\mathbb Q\right]`, { color: GREEN }),
      ],
    },
    {
      label: '√2 の符号を替える写像 — σ(a + b√2) = a − b√2 は、和も積も保つ。横に元の数、縦に行き先を置くと、赤い点は双曲線 xy = p² − 2q² の上',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        knob('p', 2, -3, 3, 1),
        knob('q', 1, -3, 3, 1),
        row(R`\sigma\left(a+b\sqrt2\right)=a-b\sqrt2`, { color: BLUE }),
        row(R`\left(p+q\sqrt2,\sigma\left(p+q\sqrt2\right)\right)`, dot(RED)),
        row('xy=p^2-2q^2', { color: GRAY, lineWidth: 2 }),
        row(R`\forall u,v\in\mathbb Q\left(\sqrt2\right),\ \sigma\left(u+v\right)=\sigma\left(u\right)+\sigma\left(v\right)`, { color: GREEN }),
        row(R`\forall u,v\in\mathbb Q\left(\sqrt2\right),\ \sigma\left(uv\right)=\sigma\left(u\right)\sigma\left(v\right)`, { color: GREEN }),
      ],
    },
    {
      label: '積を壊す写像 — √2 の係数を 2 倍するだけの τ は、和は保つのに積を保たない。2 乗してから写した緑と、写してから 2 乗した赤の高さが違う',
      flat: true,
      openFolder: true,
      items: [
        knob('p', 1, -1.5, 1.5, 0.5),
        knob('q', 0.5, -1, 1, 0.5),
        row(R`\tau\left(a+b\sqrt2\right)=a+2b\sqrt2`, hidden),
        row(R`\left(\left(p+q\sqrt2\right)^2,\tau\left(\left(p+q\sqrt2\right)^2\right)\right)`, dot(GREEN)),
        row(R`\left(\left(p+q\sqrt2\right)^2,\tau\left(p+q\sqrt2\right)^2\right)`, dot(RED)),
        row(R`\forall u,v\in\mathbb Q\left(\sqrt2\right),\ \tau\left(u+v\right)=\tau\left(u\right)+\tau\left(v\right)`, { color: GREEN }),
        row(R`\forall u,v\in\mathbb Q\left(\sqrt2\right),\ \tau\left(uv\right)=\tau\left(u\right)\tau\left(v\right)`, { color: RED }),
      ],
      view: { dims: 3, half: 6, xy: [-3, 9, -1.5, 9] },
    },
    {
      label: '回転と折り返しで作る群 — r と s を何回重ねても 8 通り。赤い点 p の行き先（軌道）は 8 点で、線の上では 4 点に減る',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 2, -3, 3, 0.1),
        knob('b', 1, -3, 3, 0.1),
        row(R`r\left(x,y\right)=\left(-y,x\right)`, hidden),
        row(R`s\left(x,y\right)=\left(x,-y\right)`, hidden),
        row(R`G=\left\langle r,s\right\rangle`, { color: PURPLE }),
        row(R`\left|G\right|`),
        row(R`O\left(p\right)=\left\{g\left(p\right)\mid g\in G\right\}`, hidden),
        row(R`O\left(\left(a,b\right)\right)`, dot(BLUE)),
        row(R`\left(a,b\right)`, dot(RED)),
      ],
      view: { dims: 3, half: 3.6 },
    },
    {
      label: '座標の入れかえと符号で作る 48 通り — 空間の 3 つの写像の群。点 p の行き先が、立方体の対称な形の角に並ぶ',
      openFolder: true,
      items: [
        knob('a', 2, 0, 3, 0.1),
        knob('b', 1.2, 0, 3, 0.1),
        knob('c', 0.5, 0, 3, 0.1),
        row(R`r\left(x,y,z\right)=\left(y,z,x\right)`, hidden),
        row(R`s\left(x,y,z\right)=\left(y,x,z\right)`, hidden),
        row(R`q\left(x,y,z\right)=\left(-x,y,z\right)`, hidden),
        row(R`G=\left\langle r,s,q\right\rangle`, { color: PURPLE }),
        row(R`\left|G\right|`),
        row(R`O\left(p\right)=\left\{g\left(p\right)\mid g\in G\right\}`, hidden),
        row(R`O\left(\left(a,b,c\right)\right)`, dot(BLUE)),
      ],
      view: { dims: 3, half: 3 },
    },
    {
      label: '写像を全部動かした値の組 — f: X → Y を選ぶことは、点 (f(1), f(2)) を選ぶこと。f(1) ≤ f(2) のもの（赤）は、対角線から上',
      flat: true,
      openFolder: true,
      items: [
        knob('n', 4, 1, 6, 1),
        row(R`X=\left\{1,2\right\}`, hidden),
        row(R`Y=\left\{k\mid k\in\mathbb N,\ k\le n\right\}`, hidden),
        row(R`\left\{\left(f\left(1\right),f\left(2\right)\right)\mid f\colon X\to Y,\ f\left(1\right)\le f\left(2\right)\right\}`, { color: RED, lineWidth: 9 }),
        row(R`\left\{\left(f\left(1\right),f\left(2\right)\right)\mid f\colon X\to Y,\ f\left(1\right)>f\left(2\right)\right\}`, { color: GRAY, lineWidth: 5 }),
        row(R`\left|\left\{f\mid f\colon X\to Y\right\}\right|`),
      ],
      view: { dims: 3, half: 7, xy: [-0.8, 7.2, -0.5, 6.7] },
    },
    {
      label: '足し算と相性の良い開集合 — 余り 4 の群で {0, k} と残りの 2 つを開集合にする。k = 2 なら位相群、k = 1, 3 では足し算が連続でない',
      flat: true,
      openFolder: true,
      items: [
        knob('k', 2, 1, 3, 1),
        row(R`G=\mathbb Z/4\mathbb Z`, hidden),
        row(R`T=\left\{\varnothing,\left\{0,k\right\},G\setminus\left\{0,k\right\},G\right\}`, hidden),
        row(R`\left(G,+,T\right)`, { color: BLUE }),
      ],
      view: { dims: 3, half: 4 },
    },
    {
      label: '行列式が同じ行列を仲間にする — A ∼ B ⟺ det A = det B。k を 1.5 にした所だけ、A と B が仲間',
      openFolder: true,
      flat: true,
      items: [
        knob('k', 1, 0, 3, 0.5),
        row(R`X\sim Y\iff\det X=\det Y`, hidden),
        row(R`A=\begin{pmatrix}2&1\\1&2\end{pmatrix}`, { color: BLUE }),
        row(R`B=\begin{pmatrix}k&0\\0&2\end{pmatrix}`, { color: ORANGE }),
        row(R`A\sim B`, { color: RED }),
      ],
      view: { dims: 3, half: 3 },
    },
  ],
}

export const PASSED: SampleGroup = {
  field: '解析',
  title: '積分方程式・作用素・階段図',
  samples: [
    {
      label: '積分で書いた、増え方の方程式 — u(t) = 1 + a∫₀ᵗ u(s) ds。今までの合計に比例して増えるので、答えは e^{at}（灰色）',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 1, -2, 2, 0.05),
        row(R`u\left(t\right)=1+a\int_0^tu\left(s\right)\,ds`, { color: RED, lineWidth: 5, ranges: { t: ['0', '2.5'] } }),
        row(R`y=e^{ax}`, thin),
      ],
      view: { dims: 3, half: 3, xy: [-2.5, 2.5, -0.6, 4.4] },
    },
    {
      label: '古いほど重い記憶 — u(t) = t − k∫₀ᵗ (t − s)u(s) ds は、行き過ぎては戻る波になる。k が大きいほど細かく揺れる',
      flat: true,
      openFolder: true,
      items: [
        knob('k', 1, 0.2, 6, 0.1),
        row(R`u\left(t\right)=t-k\int_0^t\left(t-s\right)u\left(s\right)\,ds`, hidden),
        row(R`y=u\left(x\right)`, { color: BLUE, lineWidth: 4 }),
        row(R`y=\frac1{\sqrt k}`, thin),
        row(R`y=-\frac1{\sqrt k}`, thin),
      ],
      view: { dims: 3, half: 7, xy: [-1, 15, -2.6, 2.6] },
    },
    {
      label: 'グラフを右へずらす作用素 — (T_a f)(x) = f(x − a)。1 ずらして 2 ずらすと、3 ずらしたのと同じ',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 1.5, -3, 3, 0.1),
        row(R`f\left(x\right)=\frac{2}{1+x^2}+\frac{x}{4}`, { color: GRAY, lineWidth: 2 }),
        row(R`\left(T_af\right)\left(x\right)=f\left(x-a\right)`, hidden),
        row(R`y=\left(T_af\right)\left(x\right)`, { color: RED, lineWidth: 4 }),
        row(R`\left(T_1\left(T_2f\right)\right)\left(x\right)=\left(T_3f\right)\left(x\right)`),
      ],
      view: { dims: 3, half: 5, xy: [-5, 5, -2.2, 3.8] },
    },
    {
      label: 'ずらすのと縮めるのは、順番で変わる — ずらしてから横に縮めた赤と、縮めてからずらした青。a = 0 のときだけ重なる',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 1.6, -3, 3, 0.1),
        row(R`f\left(x\right)=3e^{-x^2}`, { color: GRAY, lineWidth: 2 }),
        row(R`\left(T_af\right)\left(x\right)=f\left(x-a\right)`, hidden),
        row(R`\left(D_cf\right)\left(x\right)=f\left(cx\right)`, hidden),
        row(R`y=\left(D_2\left(T_af\right)\right)\left(x\right)`, { color: RED, lineWidth: 4 }),
        row(R`y=\left(T_a\left(D_2f\right)\right)\left(x\right)`, { color: BLUE, lineWidth: 4 }),
      ],
      view: { dims: 3, half: 4, xy: [-4, 4, -0.8, 3.8] },
    },
    {
      label: '関数を渡して描く階段図 — f(x) = ax(1 − x) をくり返す。a が 3 をこえると 1 点に落ち着かず、3.4 くらいまでは 2 つの値を行き来する',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 2.8, 0.5, 4, 0.02),
        knob('s', 0.15, 0, 1, 0.01),
        row(R`f\left(x\right)=ax\left(1-x\right)`, { color: BLUE, lineWidth: 3 }),
        row('y=x', thin),
        row(R`\operatorname{cobweb}\left(f,s,40\right)`, { color: RED, lineWidth: 2.5 }),
      ],
      view: { dims: 3, half: 1, xy: [-0.2, 1.3, -0.08, 1.06] },
    },
    {
      label: 'cos を押し続けるとどこへ行くか — 始まりの値 s をどこに置いても、階段は y = x との交点へ巻きこまれる',
      flat: true,
      openFolder: true,
      items: [
        knob('s', -0.4, -1.5, 1.5, 0.05),
        row(R`g\left(x\right)=\cos x`, { color: GREEN, lineWidth: 3 }),
        row('y=x', thin),
        row(R`\operatorname{cobweb}\left(g,s,30\right)`, { color: RED, lineWidth: 2.5 }),
      ],
      view: { dims: 3, half: 2, xy: [-1.7, 1.7, -1.2, 1.4] },
    },
    {
      label: '有限の時間で限りなく大きくなる — u(t) = 1 + a∫₀ᵗ u(s)² ds。答えは 1/(1 − at) で、t = 1/a（灰色の線）を越えられない',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 1, 0.5, 3, 0.05),
        row(R`u\left(t\right)=1+a\int_0^tu\left(s\right)^2\,ds`, { color: RED, lineWidth: 5 }),
        row(R`x=\frac1a`, thin),
        row(R`u\left(\frac1{2a}\right)=2`),
      ],
      view: { dims: 3, half: 5, xy: [-3, 2.6, -0.8, 8] },
    },
    {
      label: '平方根へ下りる階段 — x と a/x の真ん中をとる h をくり返すと、数段で √a に着く。a を動かすと着く先も動く',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 5, 0.5, 9, 0.1),
        knob('s', 0.7, 0.3, 6, 0.1),
        row(R`h\left(x\right)=\frac12\left(x+\frac ax\right)`, { color: PURPLE, lineWidth: 3 }),
        row('y=x', thin),
        row(R`\operatorname{cobweb}\left(h,s,8\right)`, { color: RED, lineWidth: 2.5 }),
        row(R`\left(\sqrt a,\sqrt a\right)`, dot(GREEN)),
      ],
      view: { dims: 3, half: 4, xy: [-0.6, 7, -0.4, 6] },
    },
  ],
}
