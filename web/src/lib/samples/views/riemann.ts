// リーマン和のサンプル（文書 28 の RL4・RL9。まとめて足すのは RL8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: '【定積分・リーマン和】代表点をつまんで短冊の高さを変える — 5 つの小区間のどこで高さを測るかは自由。● を横へ引くと短冊が伸び縮みし、分割の点を動かすと幅も変わる',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.5, 5.5, -1.4, 2.6] },
      items: [
        { latex: String.raw`f\left(x\right)=1+\sin\left(x\right)-\frac{x}{4}`, options: { color: RED } },
        { latex: String.raw`\Delta=\left[0,0.8,2,3,4.2,5\right]`, options: { color: BLUE } },
        { latex: String.raw`\zeta_k\in\left[x_{k-1},x_k\right]`, options: { color: GREEN, view: { 'at.1': 0.8, 'at.2': 0.3, 'at.3': 0.5, 'at.4': 0.2, 'at.5': 0.6 } } },
        { latex: String.raw`R\left(f,\Delta,\zeta\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '【定積分・上の和と下の和】上の和と下の和ではさむ — 小区間ごとの一番高い所と一番低い所で作った 2 つの和。n を増やすと、間のすき間がつぶれて面積だけが残る',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2.4, xy: [-0.4, 3.4, -0.5, 2.6] },
      items: [
        { latex: 'n=6', param: 'n', options: { slider: { min: 1, max: 40, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x\right)=\frac{x^3}{3}-\frac{3x^2}{2}+\frac{3x}{2}+1`, options: { color: RED } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,3\right],n\right)`, options: { color: BLUE } },
        { latex: String.raw`U\left(f,\Delta\right)`, options: { color: ORANGE, view: { graph: false } } },
        { latex: String.raw`L\left(f,\Delta\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: '【リーマン積分できない】どんな数から選ぶかで答えが変わる — 有理数の所だけ 1 の関数。代表点を有理数から選ぶと和は 1、無理数から選ぶと 0 で、分割をいくら細かくしても近づかない',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1, xy: [-0.15, 1.15, -0.25, 1.25] },
      items: [
        { latex: 'n=12', param: 'n', options: { slider: { min: 1, max: 40, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,1\right],n\right)`, options: { color: BLUE } },
        { latex: String.raw`p_k\in\mathbb{Q}\cap\left[x_{k-1},x_k\right]`, options: { color: GREEN } },
        { latex: String.raw`q_k\in\left[x_{k-1},x_k\right]\setminus\mathbb{Q}`, options: { color: PURPLE } },
        { latex: String.raw`R\left(\mathbf{1}_{\mathbb{Q}},\Delta,p\right)`, options: { color: GREEN } },
        { latex: String.raw`R\left(\mathbf{1}_{\mathbb{Q}},\Delta,q\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: '【定積分・リーマン和】Σ で書いても同じ短冊 — 区間 [a, b] を n 等分した右端の和を、そのまま Σ で書いた行。式の形から短冊と、もとの積分との差が出る',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.5, 4.5, -0.6, 2.6] },
      items: [
        { latex: 'a=0.5', param: 'a', options: { slider: { min: 0, max: 2, complex: false, stack: false, step: 0.1, stepExpr: '0.1' } } },
        { latex: 'b=4', param: 'b', options: { slider: { min: 2.5, max: 4.4, complex: false, stack: false, step: 0.1, stepExpr: '0.1' } } },
        { latex: 'n=7', param: 'n', options: { slider: { min: 1, max: 60, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x\right)=\frac{4x}{1+x^2}`, options: { color: RED } },
        { latex: String.raw`\sum_{k=1}^{n}f\left(a+\frac{k\left(b-a\right)}{n}\right)\frac{b-a}{n}`, options: { color: BLUE } },
      ],
    },
    {
      label: '【定積分・リーマン和】選び方の全部を一度に — 代表点を決めないままのリーマン和は、1 つの数でなく幅のある値になる。緑の点を動かしても、和は縦の帯の外へは出ない',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2.4, xy: [-0.4, 3.4, -0.4, 3.2] },
      items: [
        { latex: 'n=4', param: 'n', options: { slider: { min: 1, max: 40, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x\right)=\frac{e^{x-1}}{3}`, options: { color: RED } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,3\right],n\right)`, options: { color: BLUE } },
        { latex: String.raw`\zeta_k\in\left[x_{k-1},x_k\right]`, options: { color: GREEN, view: { pick: 'any' } } },
        { latex: String.raw`R\left(f,\Delta,\zeta\right)`, options: { color: ORANGE } },
      ],
    },
    // ---- 小片の種類を広げた和（文書 28 の RL9）: 2 重・線・線に沿った場・面 ----
    {
      label: '【二重積分】柱を並べて山の体積を量る — 床を n × n の正方形に分け、真ん中の高さの柱を立てて足す。n を増やすと柱の頭がなめらかな山に近づく',
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2.4 },
      items: [
        { latex: 'n=6', param: 'n', options: { slider: { min: 1, max: 24, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x,y\right)=2e^{-\frac{x^2+y^2}{2}}+\frac{x}{5}`, options: { color: RED, visible: false } },
        { latex: String.raw`\Delta_1=\operatorname{partition}\left(\left[-2,2\right],n\right)`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\Delta_2=\operatorname{partition}\left(\left[-2,2\right],n\right)`, options: { color: PURPLE, visible: false } },
        { latex: String.raw`\zeta_i\in\left[x_{i-1},x_i\right]`, options: { color: GREEN, visible: false, view: { pick: 'middle' } } },
        { latex: String.raw`R\left(f,\Delta_1\times\Delta_2,\zeta\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: '【線積分】曲がった道に沿ってついたてを立てる — 道を n 本のまっすぐな弦で置きかえ、弦ごとに高さ f の短冊を立てる。短冊の面積の合計が、道に沿って f を足した値',
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'n=12', param: 'n', options: { slider: { min: 2, max: 60, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x,y\right)=1+\frac{y^2}{4}`, options: { color: RED, visible: false } },
        { latex: String.raw`c\left(t\right)=\left(t-\pi,2\sin t\right)`, options: { color: PURPLE, visible: false } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,2\pi\right],n\right)`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\tau_k\in\left[t_{k-1},t_k\right]`, options: { color: GREEN, visible: false, view: { pick: 'middle' } } },
        { latex: String.raw`R\left(f,\Delta,\tau;c\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: '【線積分・ベクトル場】渦の中をひと回りする — 円を n 本の弦で回り、弦の向きに押された分だけを足す。合計は n sin(2π/n) で、n を増やすと 2π に近づく',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1.7, xy: [-2.2, 2.2, -1.7, 1.7] },
      items: [
        { latex: 'n=8', param: 'n', options: { slider: { min: 3, max: 40, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`F\left(x,y\right)=\left(-y,x\right)`, options: { color: GREEN, visible: false } },
        { latex: String.raw`c\left(t\right)=\left(\cos t,\sin t\right)`, options: { color: PURPLE } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,2\pi\right],n\right)`, options: { color: BLUE, visible: false } },
        { latex: String.raw`R\left(F,\Delta;c\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '【面積分・曲面の面積】球を平らなうろこで覆う — 球に 1 点で触れる板を並べ、板の面積を足す。n を増やすと板のすき間と重なりが消えて、合計が 4π に近づく',
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: 'n=6', param: 'n', options: { slider: { min: 2, max: 24, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`S\left(u,v\right)=\left(\sin u\cos v,\sin u\sin v,\cos u\right)`, options: { color: RED, visible: false } },
        { latex: String.raw`\Delta_1=\operatorname{partition}\left(\left[0,\pi\right],n\right)`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\Delta_2=\operatorname{partition}\left(\left[0,2\pi\right],2n\right)`, options: { color: PURPLE, visible: false } },
        { latex: String.raw`\sigma_i\in\left[u_{i-1},u_i\right]`, options: { color: GREEN, visible: false, view: { pick: 'middle' } } },
        { latex: String.raw`R\left(1,\Delta_1\times\Delta_2,\sigma;S\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: '【二重積分】床の割り方も、高さを測る場所も自由 — ふぞろいに割った床の上に、好きな場所の高さで柱を立てる。▶ で両方の割り方を細かくすると、どう選んでも同じ体積 3 に行き着く（分割の点を動かす）',
      openFolder: true,
      view: { dims: 3, half: 2.4 },
      items: [
        { latex: String.raw`f\left(x,y\right)=1-\frac{3x^2}{4}+\frac{xy}{5}`, options: { visible: false } },
        { latex: String.raw`\Delta_1=\left[-1,-0.3,1\right]`, options: { visible: false } },
        { latex: String.raw`\Delta_2=\left[-1,0.4,1\right]`, options: { visible: false } },
        { latex: String.raw`\xi_i\in\left[x_{i-1},x_i\right]`, options: { visible: false, view: { pick: 'random' } } },
        { latex: String.raw`\eta_j\in\left[y_{j-1},y_j\right]`, options: { visible: false, view: { pick: 'random' } } },
        { latex: String.raw`\lim_{\left|\Delta_1\times\Delta_2\right|\to0}R\left(f,\Delta_1\times\Delta_2,\left(\xi,\eta\right)\right)`, options: { color: BLUE } },
      ],
    },
    {
      // 円柱 半径 1・高さ 2。段 j の頂点は角度 2π(k + j/2)/n。升の中の位置 (q, s) を三角形 2 枚の頂点の重みに直して 1 枚の面にする。
      // 面積は 2n sin(π/n) √(4 + m²(1 − cos(π/n))²)
      label: '【面積分・曲面の面積】角を全部のせても、広さは合わない — 筒の上に頂点をのせた三角の紙で筒を包む（左）。横の段 m だけを増やすと、紙はひだのように折れ重なり、合計は筒の広さ 4π を越えて増え続ける。右の、筒に接する板なら 4π から離れない（m を ▶）',
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: 'n=6', param: 'n', options: slider(3, 12, 1) },
        { latex: 'm=4', param: 'm', options: slider(1, 24, 1) },
        { latex: String.raw`2n\sin\left(\frac{\pi}{n}\right)\sqrt{4+m^2\left(1-\cos\frac{\pi}{n}\right)^2}`, options: { color: BLUE } },
        { latex: String.raw`R\left(1,\Delta_1\times\Delta_2;S\right)`, options: { color: GREEN } },
        { latex: String.raw`q\left(u\right)=u-\left\lfloor u\right\rfloor`, options: { visible: false } },
        { latex: String.raw`A\left(u,v\right)=\frac{2\pi}{n}\left(\left\lfloor u\right\rfloor+\frac{\left\lfloor v\right\rfloor}{2}\right)`, options: { visible: false } },
        { latex: String.raw`g\left(u,v\right)=\max\left(1-q\left(v\right)-q\left(u\right),0\right)`, options: { visible: false } },
        { latex: String.raw`h\left(u,v\right)=\min\left(q\left(u\right),1-q\left(v\right)\right)`, options: { visible: false } },
        { latex: String.raw`p\left(u,v\right)=\min\left(q\left(v\right),1-q\left(u\right)\right)`, options: { visible: false } },
        { latex: String.raw`s\left(u,v\right)=\max\left(q\left(u\right)+q\left(v\right)-1,0\right)`, options: { visible: false } },
        {
          latex: String.raw`\left(-1.3+g\left(u,v\right)\cos A\left(u,v\right)+h\left(u,v\right)\cos\left(A\left(u,v\right)+\frac{2\pi}{n}\right)+p\left(u,v\right)\cos\left(A\left(u,v\right)+\frac{\pi}{n}\right)+s\left(u,v\right)\cos\left(A\left(u,v\right)+\frac{3\pi}{n}\right),g\left(u,v\right)\sin A\left(u,v\right)+h\left(u,v\right)\sin\left(A\left(u,v\right)+\frac{2\pi}{n}\right)+p\left(u,v\right)\sin\left(A\left(u,v\right)+\frac{\pi}{n}\right)+s\left(u,v\right)\sin\left(A\left(u,v\right)+\frac{3\pi}{n}\right),\frac{2v}{m}-1\right)\ \left(0\le u\le n,0\le v\le m\right)`,
          options: { color: BLUE },
        },
        { latex: String.raw`S\left(u,v\right)=\left(1.3+\cos u,\sin u,v\right)`, options: { visible: false } },
        { latex: String.raw`\Delta_1=\operatorname{partition}\left(\left[0,2\pi\right],n\right)`, options: { visible: false } },
        { latex: String.raw`\Delta_2=\operatorname{partition}\left(\left[-1,1\right],m\right)`, options: { visible: false } },
      ],
    },
  ],
}
