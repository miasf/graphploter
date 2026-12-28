// テンソルを使う題材（core/src/views/tensor_uses.rs）のサンプル: 状態の分割・応力・ひずみ・注意の重み。
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: '2 つに分けると、どれだけ分からなくなるか — 2 つの粒の状態 ψ を片方だけ見たときの固有値の棒。a = 0 では 1 本だけ（2 つは無関係で 0 ビット）、a = π/4 で同じ高さの 2 本（1 ビット）。ρ は、もう片方の番号 j について足した行列',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(0, 1.5) },
        { latex: R`\psi=\cos\left(a\right)e_1\otimes e_1+\sin\left(a\right)e_2\otimes e_2`, options: { visible: false } },
        { latex: R`\operatorname{schmidt}\left(\psi\right)`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '3 つの粒の、2 通りのつながり方 — どちらも 3 つのうち 1 つを見ると混ざって見えるが、1 つだけ分けた固有値は (1/2, 1/2) と (2/3, 1/3)。s を 0 から 1 に動かすと、e₁₁₁ + e₂₂₂ から e₁₁₂ + e₁₂₁ + e₂₁₁ へ移る（途中は規格化していないので、割ってから計算する）',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: 's=1', param: 's', options: slider(0, 1) },
        { latex: R`\psi=\left(1-s\right)\left(e_{111}+e_{222}\right)+s\left(e_{112}+e_{121}+e_{211}\right)`, options: { visible: false } },
        { latex: R`\operatorname{schmidt}\left(\psi\right)`, options: { color: '#6042a6' } },
      ],
    },
  ],
  物理: [
    {
      label: '面の向きを変えると、力はどう分かれるか — 応力 σ の物体を向き θ の面で切ったときの、垂直な成分（横）とずらす成分（縦）。▶ で面を回すと、点は円の上を逆向きに 2 倍の角で回る。b = 0, p = q にすると円がつぶれて、どの面でもずらす力が無い',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'p=4', param: 'p', options: slider(-5, 5) },
        { latex: 'q=-1', param: 'q', options: slider(-5, 5) },
        { latex: 'b=2', param: 'b', options: slider(-3, 3) },
        { latex: 'c=0.4', param: 'c', options: slider(0, 3.14) },
        { latex: R`\sigma=\begin{pmatrix}p&b\\b&q\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{mohr}\left(\sigma,c\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '回しただけなのに、ひずみが出る — 角 c の回転 F は形を変えないので、極分解 F = RU の U は単位行列のまま。ところが小さいひずみ ε = (F + Fᵀ)/2 − I は cos c − 1 が残る。小さな回転でしか使えない式だと分かる',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: 'c=0.8', param: 'c', options: slider(0, 1.5) },
        { latex: R`F=\begin{pmatrix}\cos c&-\sin c\\\sin c&\cos c\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left(R,U\right)=\operatorname{polar}\left(F\right)`, options: { color: '#388c46' } },
        { latex: R`\varepsilon=\frac{1}{2}\left(F+F^{\mathsf T}\right)-I`, options: { color: '#c74440' } },
      ],
    },
  ],
  '数値計算と信号': [
    {
      label: 'どの行に注目したかを、棒で見る — 1 つの出力 Σ W₁ⱼVⱼ への、j ごとの寄与（色）と和。g を大きくすると点数の差が広がり、いちばん合う 1 行だけが残る。g = 0 なら、どの行も同じ重み 1/3',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'g=2', param: 'g', options: slider(0, 20) },
        { latex: R`Q=g\begin{pmatrix}1&0\\0&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`K=\begin{pmatrix}1&0\\0&1\\\frac{1}{2}&\frac{1}{2}\end{pmatrix}`, options: { visible: false } },
        { latex: R`V=\begin{pmatrix}2&0\\0&2\\1&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{attention}\left(Q,K,V\right)`, options: { color: '#fa7e19' } },
      ],
    },
  ],
}
