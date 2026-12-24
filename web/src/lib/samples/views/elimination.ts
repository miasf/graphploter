// 掃き出し・基本行列・連立方程式・LU のサンプル（文書 37 の LN3）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// ⚙ の見せ方は view の linalg: 'elim'（右に単位行列を並べるのは elimbeside: 'I'）。[A∣b]・PA=LU の行は、⚙ なしで掃き出しの図になる。計算は core/src/views/elimination.rs
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '式を足し引きしても、答えの点は動かない — 2 つの式は 2 本の直線、答えはその交わり。▶ で 1 手ずつ式を変えると、直線は交わりのまわりを回って、最後は縦と横の線になり、答えがそのまま読める。下の表の ①・② を選んで、自分で手を決めてもよい',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'c=5', param: 'c', options: slider(-4, 9, 0.5) },
        { latex: R`A=\begin{pmatrix}1&2\\3&-1\end{pmatrix}`, options: { visible: false } },
        { latex: R`b=\begin{pmatrix}4\\c\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left[A\mid b\right]`, options: { color: '#2d70b3', lineWidth: 3 } },
      ],
    },
    {
      label: '答えが 1 つ・無数・無し、の分かれ目 — a を動かして 1 にすると 2 本の直線は重なり（答えは無数）、−1 にすると平行になって（答えは無し）、どちらも最後の行の左側が全部 0 になる。下の木に、a のどの値で何が起きるかが、割り算で落とさずに並ぶ',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(-2, 2, 0.25) },
        { latex: R`A=\begin{pmatrix}1&a\\a&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`b=\begin{pmatrix}1\\1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left[A\mid b\right]`, options: { color: '#c74440', lineWidth: 3 } },
        { latex: R`\operatorname{rank}\left[A\mid b\right]` },
      ],
    },
    {
      label: '3 枚の平面が、答えの点を軸にして起き上がる — x・y・z の 3 つの式は、3 枚の平面。▶ で掃き出すと、交わる点は動かないまま、最後は 3 枚とも座標の面に平行になる。d を動かすと 1 枚だけが平行にずれて、答えの点が動く',
      flat: false,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'd=2', param: 'd', options: slider(-3, 6, 0.5) },
        { latex: R`A=\begin{pmatrix}1&1&1\\1&-1&2\\2&1&-1\end{pmatrix}`, options: { visible: false } },
        { latex: R`b=\begin{pmatrix}3\\d\\2\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left[A\mid b\right]`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '行を足しても、面積は変わらない — 行列の 2 つの行を矢印にして、平行四辺形を塗った。ほかの行を足す手では、平行四辺形はゆがむだけで面積（det）は同じ。入れ替えると裏返り、c 倍すると面積も c 倍になる。表の「det の倍率」と見比べる',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3, 4, 0.5) },
        { latex: R`A=\begin{pmatrix}3&1\\1&a\end{pmatrix}`, options: { color: '#6042a6', lineWidth: 3, view: { linalg: 'elim' } } },
      ],
    },
    {
      label: '隣に単位行列を置くと、逆行列が出てくる — 左を単位行列にする手を、右の単位行列にもそのまま当てると、右側に A の逆行列が残る（手の全部の積 E⋯E₁ と同じ）。a を 4 にすると左側の行が 1 つ消えて、逆行列は無い',
      flat: true,
      view: { dims: 3, half: 6 },
      items: [
        { latex: 'a=5', param: 'a', options: slider(2, 6, 0.5) },
        { latex: R`A=\begin{pmatrix}1&2\\2&a\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left[A\mid I\right]`, options: { color: '#fa7e19', lineWidth: 3 } },
        { latex: R`A^{-1}A=\begin{pmatrix}1&0\\0&1\end{pmatrix}` },
      ],
    },
    {
      label: '掃き出しを、下三角と上三角の積として覚えておく — PA=LU と書くだけで、行の入れ替え P・足した倍率 L・残った階段 U が決まって、ほかの行で使える。L と U を掛け戻すと、もとの行列（行を入れ替えたもの）に戻る。a を 1 にすると、割り算の要らない 1 を先に取るので行が入れ替わり、P が単位行列でなくなる',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'a=4', param: 'a', options: slider(-2, 6, 0.5) },
        { latex: R`A=\begin{pmatrix}2&1\\a&3\end{pmatrix}`, options: { visible: false } },
        { latex: 'PA=LU', options: { color: '#2d70b3', lineWidth: 3 } },
        { latex: 'PA-LU=0' },
      ],
    },
  ],
}
