// 波・直交多項式・ハール・円板と球面の波・制御点での展開のサンプル（core/src/views/partial_sums.rs・core/src/textbook/two_indices.rs）。
// 係数はどれも、教科書の定義の積分・和をそのまま書いた行。欄の題名（samples.ts の OLD_SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false, added: true } })

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const GRAY = '#9a9aa2'
const HIDDEN = { visible: false }

/** 節の線を引く、少し透けた面 */
const PALE = { color: BLUE, opacity: 0.55 }

export const SAMPLES: ViewSamples = {
  フーリエ: [
    {
      label: '平面のしま模様を足して、段と波の積 sgn(sin x) sin y を作る — 係数 c(k, l) は定義の重積分のまま。式の下のマスをたたくと、その 1 項のしま模様・元の式・元との差を、同じ場所で見比べられる（N を増やしても、段の近くの行き過ぎは消えない）',
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'N=3', param: 'N', options: slider(1, 7, 1) },
        { latex: String.raw`f\left(x,y\right)=\operatorname{sgn}\left(\sin x\right)\sin y`, options: HIDDEN },
        { latex: String.raw`c_{k,l}=\frac{1}{4\pi^2}\int_{-\pi}^{\pi}\int_{-\pi}^{\pi}f\left(x,y\right)e^{-i\left(kx+ly\right)}\,dx\,dy`, options: HIDDEN },
        { latex: String.raw`z=\sum_{k=-N}^{N}\sum_{l=-N}^{N}c_{k,l}e^{i\left(kx+ly\right)}`, options: { color: BLUE, view: { exMode: 'sum' } } },
      ],
    },
    {
      label: '大まかな形と細かい直しに分ける（ハール）— 区間を半分ずつに割り、左右の平均の差だけを段ごとに足す。J を増やすと階段が細かくなり、曲線に近づく（式の下のマスは、縦が場所の番号 k・横が段 j）',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.3, 1.3, -0.5, 1.3] },
      items: [
        { latex: 'J=3', param: 'J', options: slider(1, 5, 1) },
        { latex: String.raw`f\left(x\right)=x^2`, options: { color: GRAY } },
        { latex: String.raw`\psi\left(x\right)=\begin{cases}1&0\le x<\frac12\\-1&\frac12\le x<1\\0&\text{otherwise}\end{cases}`, options: HIDDEN },
        { latex: String.raw`\psi_{j,k}\left(x\right)=2^{j/2}\psi\left(2^jx-k\right)`, options: HIDDEN },
        { latex: String.raw`d_{j,k}=\int_0^1f\left(x\right)\psi_{j,k}\left(x\right)\,dx`, options: HIDDEN },
        {
          latex: String.raw`y=\int_0^1f\left(t\right)\,dt+\sum_{j=0}^{J-1}\sum_{k=0}^{2^j-1}d_{j,k}\psi_{j,k}\left(x\right),0\le x<1`,
          options: { color: RED, view: { exMode: 'sum' } },
        },
      ],
    },
  ],
  特殊関数と直交多項式: [
    {
      label: '角のある |x| を、ルジャンドル多項式の有限和で近づける — 区間は [−1, 1]、重みは 1。式の下の棒が係数 cₙ（奇数番は 0）。正規直交にそろえた係数 aₙ の 2 乗の和は、f² の積分 2/3 を下から超えない',
      flat: true,
      view: { dims: 3, half: 1.4, xy: [-1.5, 1.5, -0.6, 1.6] },
      items: [
        { latex: 'N=4', param: 'N', options: slider(0, 12, 1) },
        { latex: String.raw`f\left(x\right)=\left|x\right|`, options: { color: GRAY } },
        { latex: String.raw`c_n=\frac{2n+1}{2}\int_{-1}^{1}f\left(x\right)P_n\left(x\right)\,dx`, options: HIDDEN },
        { latex: String.raw`y=\sum_{n=0}^{N}c_nP_n\left(x\right),-1\le x\le1`, options: { color: RED, view: { exMode: 'sum' } } },
        { latex: String.raw`a_n=\sqrt{\frac{2n+1}{2}}\int_{-1}^{1}f\left(x\right)P_n\left(x\right)\,dx`, options: HIDDEN },
        { latex: String.raw`\sum_{n=0}^{N}a_n^2\le\int_{-1}^{1}f\left(x\right)^2\,dx`, options: { color: GREEN } },
      ],
    },
    {
      label: '円柱の上の模様を、角度は波・高さは多項式で展開する — 2 つの番号 m（角度のしま）と n（高さの節）の有限和 S を、円柱のふくらみにした。M・N を増やすと、|v| の折れ目が出てくる',
      view: { dims: 3, half: 1.8 },
      items: [
        { latex: 'M=2', param: 'M', options: slider(0, 4, 1) },
        { latex: 'N=2', param: 'N', options: slider(0, 6, 1) },
        { latex: String.raw`f\left(x,y\right)=\cos\left(2x\right)\left|y\right|`, options: HIDDEN },
        { latex: String.raw`c_{m,n}=\frac{2n+1}{4\pi}\int_{-1}^{1}\int_{-\pi}^{\pi}f\left(x,y\right)e^{-imx}P_n\left(y\right)\,dx\,dy`, options: HIDDEN },
        { latex: String.raw`S\left(x,y\right)=\operatorname{Re}\sum_{m=-M}^{M}\sum_{n=0}^{N}c_{m,n}e^{imx}P_n\left(y\right)`, options: HIDDEN },
        { latex: String.raw`\left(\left(1+\frac{S\left(u,v\right)}{2}\right)\cos u,\left(1+\frac{S\left(u,v\right)}{2}\right)\sin u,v\right)\ \left(0\le u\le2\pi,-1\le v\le1\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: '丸い太鼓の揺れ方 J_m(j_{m,k} r) cos mθ — m は中心を通る節の線の本数、k は縁も数えた節の円の個数。j_{m,k} は J_m の k 番目の正の零点なので、縁 r = 1 はいつも動かない',
      view: { dims: 3, half: 1.2 },
      items: [
        { latex: 'm=2', param: 'm', options: slider(0, 5, 1) },
        { latex: 'k=2', param: 'k', options: slider(1, 4, 1) },
        { latex: String.raw`h\left(x,y\right)=J_m\left(j_{m,k}\sqrt{x^2+y^2}\right)\cos\left(m\operatorname{atan2}\left(y,x\right)\right)`, options: HIDDEN },
        { latex: String.raw`z=h\left(x,y\right),x^2+y^2\le1`, options: PALE },
        { latex: String.raw`\left\{\left(\frac{j_{m,s}}{j_{m,k}}\cos t,\frac{j_{m,s}}{j_{m,k}}\sin t,0\right)\mid0\le t\le2\pi,s\in\left\{1,\dots,k\right\}\right\}`, options: { color: RED } },
        { latex: String.raw`\operatorname{Re}\left(\left(x+iy\right)^m\right)=0,z=0,x^2+y^2\le1`, options: { color: RED } },
      ],
    },
    {
      label: '球面の波を回すと、同じ ℓ = 2 の中だけで混ざる — 角 a だけ傾けた波 F の係数 c_m は m ごとに変わるが、大きさの 2 乗の和は 1 のまま（赤い線は、波が 0 になる節）',
      view: { dims: 3, half: 1.3 },
      items: [
        { latex: 'a=0.6', param: 'a', options: slider(0, 3.1, 0.1) },
        { latex: String.raw`F\left(x,y,z\right)=\sqrt{\frac{5}{16\pi}}\left(3\left(z\cos a+y\sin a\right)^2-1\right)`, options: HIDDEN },
        { latex: String.raw`F\left(x,y,z\right)=0,x^2+y^2+z^2=1`, options: { color: RED } },
        { latex: String.raw`x^2+y^2+z^2=1`, options: PALE },
        {
          latex: String.raw`c_m=\int_0^{2\pi}\int_0^{\pi}F\left(\sin\theta\cos\phi,\sin\theta\sin\phi,\cos\theta\right)\overline{Y_2^m\left(\theta,\phi\right)}\sin\theta\,d\theta\,d\phi`,
          options: HIDDEN,
        },
        { latex: String.raw`\left[\left|c_{-2}\right|,\left|c_{-1}\right|,\left|c_0\right|,\left|c_1\right|,\left|c_2\right|\right]`, options: HIDDEN },
        { latex: String.raw`\sum_{m=-2}^{2}\left|c_m\right|^2`, options: HIDDEN },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '制御点を 1 つ動かしたとき、どこまで動くか — 同じ 8 つの点から、ベジエ曲線は全体が、B スプラインは近くだけが動く（効く所が太い線）。点 P₂ をつまむか、式の下の棒（選んだ点での重み。和は 1）をたたいて比べる',
      flat: true,
      view: { dims: 3, half: 4, xy: [-0.6, 7.8, -2.4, 3.6] },
      items: [
        { latex: 'a=2.5', param: 'a', options: slider(0, 7, 0.1) },
        { latex: 'b=3', param: 'b', options: slider(-2, 3, 0.1) },
        ...['P_0=\\left(0,0\\right)', 'P_1=\\left(1,2\\right)', 'P_2=\\left(a,b\\right)', 'P_3=\\left(3,-1\\right)', 'P_4=\\left(4,1\\right)', 'P_5=\\left(5,2\\right)', 'P_6=\\left(6,-1\\right)', 'P_7=\\left(7,0\\right)'].map((latex) => ({ latex, options: HIDDEN })),
        { latex: String.raw`B_i^n\left(t\right)=\binom{n}{i}t^i\left(1-t\right)^{n-i}`, options: HIDDEN },
        { latex: String.raw`\sum_{i=0}^{7}B_i^7\left(t\right)P_i\ \left(0\le t\le1\right)`, options: { color: RED, view: { exMode: 'sum', exK: 2 } } },
        { latex: String.raw`N_{i,0}\left(t\right)=\begin{cases}1&i\le t<i+1\\0&\text{otherwise}\end{cases}`, options: HIDDEN },
        { latex: String.raw`N_{i,p}\left(t\right)=\frac{t-i}{p}N_{i,p-1}\left(t\right)+\frac{i+p+1-t}{p}N_{i+1,p-1}\left(t\right)`, options: HIDDEN },
        { latex: String.raw`\sum_{i=0}^{7}N_{i,3}\left(t\right)P_i\ \left(3\le t<8\right)`, options: { color: BLUE, view: { exMode: 'sum', exK: 2 } } },
      ],
    },
    {
      label: '4 つの制御点で張る曲面は (u, v, auv) と同じ — 上げた角は 1 つだけなのに、面は平らでなくねじれる。u と v のどちらの向きにも、まっすぐな線でできている（a を動かすか、角の点をつまむ）',
      view: { dims: 3, half: 1.6 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-1.5, 1.5, 0.1) },
        ...['P_{0,0}=\\left(0,0,0\\right)', 'P_{0,1}=\\left(0,1,0\\right)', 'P_{1,0}=\\left(1,0,0\\right)', 'P_{1,1}=\\left(1,1,a\\right)'].map((latex) => ({ latex, options: HIDDEN })),
        { latex: String.raw`B_i^n\left(t\right)=\binom{n}{i}t^i\left(1-t\right)^{n-i}`, options: HIDDEN },
        { latex: String.raw`\sum_{i=0}^{1}\sum_{j=0}^{1}P_{i,j}B_i^1\left(u\right)B_j^1\left(v\right)\ \left(0\le u\le1,0\le v\le1\right)`, options: { ...PALE, view: { exMode: 'sum', exK: 1, exL: 1 } } },
        { latex: String.raw`\sum_{i=0}^{1}\sum_{j=0}^{1}P_{i,j}B_i^1\left(u\right)B_j^1\left(v\right)=\left(u,v,auv\right)`, options: HIDDEN },
      ],
    },
  ],
}
