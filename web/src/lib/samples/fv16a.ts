// 文書 25 の FV16a: 測度・積分・極限・点集合位相のサンプル（動かす・比べると考え方が見えるもの）。
// 欄ごとの配列にして、samples.ts の「測度とルベーグ積分」「極限」「点集合位相」の終わりへ 1 行ずつ差し込む。
// どの例も ▶（再生するスライダー）か、2 つの図の重ね合わせを持つ。題名は自分たちの言葉で（文書 23 の 2.5）
import type { Sample } from '../samples'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'

export const FV16A_MEASURE: Sample[] = [
  {
    label: '山を高さで輪切りにして円板を積む — 段の数 m を増やすと、段の体積の和 (π/m)Σ(1 − k/m) が山の体積 π/2 に近づく（m を ▶）',
    openFolder: true,
    play: 'm',
    view: { dims: 3, half: 1.2 },
    items: [
      { latex: 'm=3', param: 'm', options: slider(1, 14, 1) },
      { latex: String.raw`\left\{\left(x,y,z\right)\mid0\le z\le\frac1m\left\lfloor m\left(1-x^2-y^2\right)\right\rfloor\right\}`, options: { color: BLUE } },
      { latex: String.raw`z=1-x^2-y^2\left\{x^2+y^2\le1\right\}`, options: { color: RED, opacity: 0.35 } },
    ],
  },
  {
    label: '高さの目盛りで仕分けて足す — 高さを m 段に分け、同じ段に入る x の長さに、その段の下の高さを掛けて足す。段を細かくすると、下から本当の広さ 1/3 に近づく（m を ▶）',
    flat: true,
    openFolder: true,
    play: 'm',
    view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
    items: [
      { latex: 'm=4', param: 'm', options: slider(1, 16, 1) },
      { latex: String.raw`f\left(x\right)=x^2`, options: { color: GRAY } },
      { latex: String.raw`y_k=\frac{k}{m}`, options: { visible: false } },
      { latex: String.raw`\Delta=\left\{y_k\right\}_{k=0}^{m}`, options: { visible: false } },
      { latex: String.raw`\sum_{k=1}^{m}y_{k-1}\,\lambda\left(f^{-1}\left([y_{k-1},y_k)\right)\cap\left[0,1\right]\right)`, options: { color: BLUE } },
      { latex: String.raw`\int_{\left[0,1\right]}f\,d\lambda`, options: { color: RED, visible: false } },
    ],
  },
  {
    label: '円を升で内と外から挟む — 中に全部入る升と触れる升の面積が、n を増やすと両側から π に近づく（n を ▶）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 1.5, xy: [-1.5, 1.5, -1.5, 1.5] },
    items: [
      { latex: 'n=3', param: 'n', options: slider(1, 14, 1) },
      {
        latex: String.raw`\left\{\left(x,y\right)\mid\max\left(\left|\lfloor nx\rfloor\right|,\left|\lfloor nx\rfloor+1\right|\right)^2+\max\left(\left|\lfloor ny\rfloor\right|,\left|\lfloor ny\rfloor+1\right|\right)^2\le n^2\right\}`,
        options: { color: BLUE },
      },
      {
        latex: String.raw`\left\{\left(x,y\right)\mid\max\left(\lfloor nx\rfloor,-\lfloor nx\rfloor-1,0\right)^2+\max\left(\lfloor ny\rfloor,-\lfloor ny\rfloor-1,0\right)^2<n^2\right\}`,
        options: { color: ORANGE },
      },
      { latex: 'x^2+y^2=1', options: { color: RED } },
      {
        latex: String.raw`4\sum_{i=0}^{n-1}\sum_{j=0}^{n-1}\mathbf{1}_{\left[0,n^2\right]}\left(\left(i+1\right)^2+\left(j+1\right)^2\right)\frac1{n^2}`,
        options: { color: BLUE },
      },
      {
        latex: String.raw`4\sum_{i=0}^{n-1}\sum_{j=0}^{n-1}\mathbf{1}_{\left[0,n^2\right)}\left(i^2+j^2\right)\frac1{n^2}`,
        options: { color: ORANGE },
      },
    ],
  },
  {
    label: '無限個の点を、わずかな長さで覆う — 1, 1/2, 1/3, … の k 番目に長さ c/2ᵏ の区間をかぶせる。何個覆っても長さの合計は c より小さく、c はいくらでも小さくできるので、点の集まりの長さは 0（N を ▶）',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 1.2, xy: [-0.15, 1.25, -0.5, 1.3] },
    items: [
      { latex: 'c=0.5', param: 'c', options: slider(0.05, 1) },
      { latex: 'N=4', param: 'N', options: slider(1, 12, 1) },
      { latex: String.raw`\lambda\left(\bigcup_{k=1}^{N}\left(\frac1k-\frac{c}{2^{k+1}},\frac1k+\frac{c}{2^{k+1}}\right)\right)`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(\frac1k,0\right)\mid k\in\mathbb{Z},1\le k\le N\right\}`, options: { color: RED } },
      { latex: String.raw`\sum_{k=1}^{N}\frac{c}{2^k}`, options: { color: GREEN } },
      { latex: String.raw`\lambda\left(\left\{\frac1k\mid k\in\mathbb{N}\right\}\right)`, options: { color: RED } },
    ],
  },
  {
    label: '分母ごとの点の高さ 1/q — 高さ 1/(N+1) より上には有限個しか無い（N を ▶ で増やすと下の段から埋まる）',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 1.2, xy: [-0.1, 1.1, -0.1, 1.1] },
    items: [
      { latex: 'N=3', param: 'N', options: slider(1, 16, 1) },
      {
        latex: String.raw`\left\{\left(\frac pq,\frac1q\right)\mid p\in\mathbb{Z},q\in\mathbb{Z},1\le q\le N,0\le p\le q,\gcd\left(p,q\right)=1\right\}`,
        options: { color: BLUE },
      },
      { latex: String.raw`y=\frac1{N+1}`, options: { color: RED } },
    ],
  },
  {
    label: '走り続ける箱 — 横 8 を 2ᵐ 等分した箱が下から順に左から右へ走り、幅は縮んでもどの x にも何度でも戻ってくる（段の数 n を ▶）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 10, xy: [-0.5, 9, -0.5, 17] },
    items: [
      { latex: 'n=3', param: 'n', options: slider(1, 4, 1) },
      {
        latex: String.raw`\left\{\left(x,y\right)\mid\frac{\lfloor y\rfloor-2^{\lfloor\log_2\lfloor y\rfloor\rfloor}}{2^{\lfloor\log_2\lfloor y\rfloor\rfloor}}\le\frac x8<\frac{\lfloor y\rfloor+1-2^{\lfloor\log_2\lfloor y\rfloor\rfloor}}{2^{\lfloor\log_2\lfloor y\rfloor\rfloor}},1\le y<2^n\right\}`,
        options: { color: BLUE },
      },
    ],
  },
  {
    label: '3 種類の分布を混ぜた累積 — なめらかな分 a・1 点の跳び b・悪魔の階段の分 1 − a − b の割合を動かして比べる（a を ▶。a + b ≤ 1 で）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
    items: [
      { latex: 'a=0.34', param: 'a', options: slider(0, 0.67) },
      { latex: 'b=0.33', param: 'b', options: slider(0, 0.5) },
      {
        latex: String.raw`C\left(x\right)=\sum_{k=1}^{8}\frac{\min\left(1,\operatorname{mod}\left(\lfloor3^kx\rfloor,3\right)\right)}{2^k}\prod_{j=1}^{k-1}\left|\operatorname{mod}\left(\lfloor3^jx\rfloor,3\right)-1\right|`,
        options: { visible: false },
      },
      { latex: String.raw`y=x\left\{0\le x\le1\right\}`, options: { color: BLUE } },
      { latex: String.raw`y=\mathbf{1}_{[\frac12,\infty)}\left(x\right)\left\{0\le x\le1\right\}`, options: { color: GREEN } },
      { latex: String.raw`y=C\left(x\right)\left\{0\le x<1\right\}`, options: { color: ORANGE } },
      {
        latex: String.raw`y=ax+b\mathbf{1}_{[\frac12,\infty)}\left(x\right)+\left(1-a-b\right)C\left(x\right)\left\{0\le x<1\right\}`,
        options: { color: RED },
      },
    ],
  },
  {
    label: '箱を滑らせた重なりの面積 — 裏返した箱 𝟏[0,1](a − x) を a だけ動かすと、重なった面積が三角の高さになる（a を ▶）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 2.5, xy: [-1, 3, -0.4, 1.6] },
    items: [
      { latex: 'a=0.7', param: 'a', options: slider(-0.5, 2.5) },
      { latex: String.raw`f\left(x\right)=\mathbf{1}_{[0,1]}\left(x\right)`, options: { visible: false } },
      { latex: String.raw`y=f\left(x\right)\left\{-1\le x\le3\right\}`, options: { color: BLUE } },
      { latex: String.raw`y=f\left(a-x\right)\left\{-1\le x\le3\right\}`, options: { color: ORANGE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid0\le y\le f\left(x\right)f\left(a-x\right)\right\}`, options: { color: GREEN } },
      { latex: String.raw`y=\max\left(0,1-\left|x-1\right|\right)`, options: { color: GRAY } },
      { latex: String.raw`\left(a,\lambda\left(\left[0,1\right]\cap\left[a-1,a\right]\right)\right)`, options: { color: RED } },
    ],
  },
  {
    label: 'どの向きから近づいても高さは半径の半分以下 — 円 r の上の高さは ±r/2 の 2 つの輪に触れ、r を縮めると 0 へ（r を ▶）',
    openFolder: true,
    play: 'r',
    view: { dims: 3, half: 2 },
    items: [
      { latex: 'r=1.2', param: 'r', options: slider(0.05, 1.8) },
      { latex: String.raw`z=\frac{xy}{\sqrt{x^2+y^2}}`, options: { color: BLUE } },
      { latex: String.raw`\left(r\cos t,r\sin t,\frac r2\sin2t\right)`, options: { color: RED } },
      { latex: String.raw`\left(r\cos t,r\sin t,\frac r2\right)`, options: { color: GREEN } },
      { latex: String.raw`\left(r\cos t,r\sin t,-\frac r2\right)`, options: { color: GREEN } },
    ],
  },
  {
    label: '球の上の同じ大きさの円を緯度経度の地図で見る — 極に近いほど横に伸び、a を動かすと日付変更線をまたぐ（a を ▶）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 3.2, xy: [-3.4, 3.4, -1.9, 1.9] },
    items: [
      { latex: 'a=0', param: 'a', options: slider(-3.1, 3.1) },
      { latex: 'c=0.25', param: 'c', options: slider(0.05, 1) },
      {
        latex: String.raw`\cos y\cos\left(x-\left[-2,-1,0,1,2\right]\right)=\cos c\left\{-\frac\pi2\le y\le\frac\pi2\right\}`,
        options: { color: GRAY },
      },
      {
        latex: String.raw`\sin y\sin1.2+\cos y\cos1.2\cos\left(x-\left[-2,0,2\right]\right)=\cos c\left\{-\frac\pi2\le y\le\frac\pi2\right\}`,
        options: { color: GREEN },
      },
      {
        latex: String.raw`\sin y\sin1.4+\cos y\cos1.4\cos\left(x-a\right)=\cos c\left\{-\frac\pi2\le y\le\frac\pi2\right\}`,
        options: { color: RED },
      },
      { latex: String.raw`\left|y\right|=\frac\pi2`, options: { color: GRAY } },
    ],
  },
  {
    label: '長さ 1 の向きを足し続けると円を描く — ∫₀ᵀ e^{ix} dx は複素数の点で、T = 2π で出発点に戻り合計 0（T を ▶）',
    flat: true,
    openFolder: true,
    play: 'T',
    view: { dims: 3, half: 2.5, xy: [-2.5, 2.5, -0.5, 2.5] },
    items: [
      { latex: 'T=1', param: 'T', options: slider(0, 6.2832) },
      { latex: String.raw`\left(\sin t,1-\cos t\right)\ \left(0\le t\le T\right)`, options: { color: BLUE } },
      { latex: String.raw`\int_0^Te^{ix}dx`, options: { color: RED } },
    ],
  },
  {
    label: '長方形を円の座標で巻いて円板に — 外側の升ほど横に伸ばされるので面積に r が掛かる（s を ▶ で長方形から円板へ）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 7, xy: [-1, 7, -1, 7] },
    items: [
      { latex: 's=0', param: 's', options: slider(0, 1) },
      {
        latex: String.raw`\left(su\cos v+\left(1-s\right)u,su\sin v+\left(1-s\right)v\right)\ \left(0\le u\le1,0\le v\le2\pi\right)`,
        options: { color: BLUE },
      },
    ],
  },
  {
    label: '悪魔の階段を段ごとに組む — 真ん中の 3 分の 1 を平らにする操作を n 回くり返した形（n を ▶ で 0 → 5）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
    items: [
      { latex: 'n=1', param: 'n', options: slider(0, 5, 1) },
      {
        latex: String.raw`C\left(x\right)=\sum_{k=1}^{n}\frac{\min\left(1,\operatorname{mod}\left(\lfloor3^kx\rfloor,3\right)\right)}{2^k}\prod_{j=1}^{k-1}\left|\operatorname{mod}\left(\lfloor3^jx\rfloor,3\right)-1\right|+\frac1{2^n}\operatorname{mod}\left(3^nx,1\right)\prod_{j=1}^{n}\left|\operatorname{mod}\left(\lfloor3^jx\rfloor,3\right)-1\right|`,
        options: { visible: false },
      },
      { latex: String.raw`y=C\left(x\right)\left\{0\le x<1\right\}`, options: { color: RED } },
      { latex: String.raw`y=x\left\{0\le x\le1\right\}`, options: { color: GRAY } },
    ],
  },
  {
    label: '空洞のある球は影では穴が見えない — 殻 1 ≤ r ≤ 2 を c の高さで切ると穴が見え、c > 1 で消える（c を ▶）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 2.5 },
    items: [
      { latex: 'c=0.4', param: 'c', options: slider(0, 2) },
      { latex: String.raw`\left\{\left(x,y\right)\mid\exists s\in\left[-2,2\right],1\le x^2+y^2+s^2\le4\right\}`, options: { color: GRAY } },
      { latex: String.raw`\left\{\left(x,y\right)\mid1\le x^2+y^2+c^2\le4\right\}`, options: { color: RED } },
    ],
  },
]

export const FV16A_LIMIT: Sample[] = [
  {
    label: '端を η だけ捨てれば一様に 0 へ — xⁿ の端 1 に近い所を除くと、残りの最大 (1 − η)ⁿ は n で縮む（n を ▶）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 1.2, xy: [-0.1, 1.1, -0.1, 1.1] },
    items: [
      { latex: 'n=3', param: 'n', options: slider(1, 40, 1) },
      { latex: String.raw`\delta=0.2`, param: 'delta', options: slider(0.02, 0.6) },
      { latex: String.raw`y=x^n\left\{0\le x\le1\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid1-\delta<x\le1,0\le y\le1\right\}`, options: { color: GRAY } },
      { latex: String.raw`y=\left(1-\delta\right)^n\left\{0\le x\le1-\delta\right\}`, options: { color: RED } },
      { latex: String.raw`\left(1-\delta\right)^n`, options: { color: RED } },
    ],
  },
  {
    label: 'ζ の部分和は s > 1 でだけ ζ に着く — 項数 N の和 Σ n⁻ˢ を ζ(s) に重ねる（N を ▶。s ≤ 1 では和は伸びるだけ）',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 5, xy: [-1, 6, -1, 8] },
    items: [
      { latex: 'N=4', param: 'N', options: slider(1, 40, 1) },
      { latex: String.raw`y=\sum_{n=1}^Nn^{-x}`, options: { color: RED } },
      { latex: String.raw`y=\zeta\left(x\right)`, options: { color: BLUE } },
    ],
  },
  {
    label: 'ε を決めると番号 N が決まる — aₙ = 4/n が帯 |y| < ε に入ったままになる最初の番号は ⌊4/ε⌋ + 1（ε を ▶ で細くする）',
    flat: true,
    openFolder: true,
    play: 'varepsilon',
    view: { dims: 3, half: 6, xy: [-1, 13, -5, 5] },
    items: [
      { latex: String.raw`\varepsilon=1.5`, param: 'varepsilon', options: slider(0.35, 3) },
      { latex: String.raw`a_n=\frac4n`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid x\ge\left\lfloor\frac4{\varepsilon}\right\rfloor+1,\left|y\right|<\varepsilon\right\}`, options: { color: GREEN } },
      { latex: String.raw`\left\lfloor\frac4{\varepsilon}\right\rfloor+1`, options: { color: RED } },
    ],
  },
  {
    label: '0 の左右をどう切るかで 1/x の積分が変わる — 右を ε・左を δ で切ると差は ln(δ/ε)（ε・δ を動かす。δ = ε で主値 0）',
    flat: true,
    openFolder: true,
    play: 'delta',
    view: { dims: 3, half: 4, xy: [-1.2, 1.2, -4, 4] },
    items: [
      { latex: String.raw`\varepsilon=0.2`, param: 'varepsilon', options: slider(0.05, 0.9) },
      { latex: String.raw`\delta=0.4`, param: 'delta', options: slider(0.05, 0.9) },
      { latex: String.raw`\left\{\left(x,y\right)\mid\varepsilon\le x\le1,0\le y\le\frac1x\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left\{\left(x,y\right)\mid-1\le x\le-\delta,\frac1x\le y\le0\right\}`, options: { color: ORANGE } },
      { latex: String.raw`y=\frac1x`, options: { color: GRAY } },
      { latex: String.raw`\int_\varepsilon^1\frac1xdx+\int_{-1}^{-\delta}\frac1xdx`, options: { color: RED } },
      { latex: String.raw`\ln\frac{\delta}{\varepsilon}`, options: { color: GREEN } },
    ],
  },
  {
    label: '打ち切りを延ばす — y = 1/x を x 軸のまわりに回した角笛は、体積が π に落ち着くのに表面積は上がり続ける（R を ▶）',
    flat: true,
    openFolder: true,
    play: 'R',
    view: { dims: 3, half: 9, xy: [0, 18, -1, 12] },
    items: [
      { latex: 'R=3', param: 'R', options: slider(1, 17) },
      { latex: String.raw`y=\int_1^x\frac{\pi}{t^2}dt\left\{x\ge1\right\}`, options: { color: BLUE } },
      { latex: String.raw`y=\int_1^x\frac{2\pi}{t}\sqrt{1+\frac1{t^4}}dt\left\{x\ge1\right\}`, options: { color: ORANGE } },
      { latex: String.raw`y=\pi`, options: { color: GRAY } },
      { latex: String.raw`\left(R,\int_1^R\frac{\pi}{t^2}dt\right)`, options: { color: BLUE } },
      { latex: String.raw`\left(R,\int_1^R\frac{2\pi}{t}\sqrt{1+\frac1{t^4}}dt\right)`, options: { color: ORANGE } },
    ],
  },
]

export const FV16A_TOPOLOGY: Sample[] = [
  {
    label: '線 1 本を抜いた円板は 2 つに分かれる — 幅 2g の帯を抜くと、点 (p, 0.5) が左右どちらかの板に入る間だけ「成り立つ」（p を ▶）',
    flat: true,
    openFolder: true,
    play: 'p',
    view: { dims: 3, half: 1.5 },
    items: [
      { latex: 'g=0.1', param: 'g', options: slider(0, 0.6) },
      { latex: 'p=0', param: 'p', options: slider(-1, 1) },
      { latex: String.raw`\left\{\left(x,y\right)\mid x^2+y^2\le1,\left|x\right|\ge g\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left(p,0.5\right)`, options: { color: RED } },
      { latex: String.raw`\left(p,0.5\right)\in\left\{\left(x,y\right)\mid x^2+y^2\le1,\left|x\right|\ge g\right\}`, options: { color: GREEN } },
    ],
  },
]
