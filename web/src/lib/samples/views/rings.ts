// 環・体・加群のサンプル（文書 42 の ST8。core/src/rings.rs・core/src/views/rings.rs）
import { BLUE, GRAY, GREEN, ORANGE, PURPLE, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  対称性と群: [
    {
      label: '掛け続けると、0 のほかの全部を 1 周する — 3 で割った余りを係数にした 1 次式 9 個は、t² = −1 と約束すると体になる。0 でない 8 個は、どれも t + 1 を何回か掛けたもの（▶ で 1 回ずつ掛ける）',
      flat: true,
      view: { dims: 3, half: 9, xy: [-13, 13, -9, 9] },
      items: [
        { latex: R`K=\mathbb{F}_{3}\left[t\right]/\left(t^2+1\right)`, options: { color: BLUE, pointSize: 14 } },
        { latex: R`a=\left[t\right]`, options: { visible: false } },
        { latex: R`a^2=-1`, options: { color: GRAY } },
        { latex: R`\forall x\in K\ \left(x\ne0\Rightarrow\exists y\in K\ xy=1\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: 'n で割った余りの環のイデアルは、n の約数の図になる — 点の 1 つ 1 つが、和と、何を掛けることでも外へ出ない集まり。上ほど大きく、素イデアルは別の色。n を素数にすると、(0) と (1) だけになる（▶ で、選んだイデアルを含むものが光る）',
      flat: true,
      view: { dims: 3, half: 9, xy: [-13, 13, -9, 9] },
      items: [
        knob('n', 12, 2, 36, 1),
        { latex: R`R=\mathbb{Z}/n\mathbb{Z}`, options: { visible: false } },
        { latex: R`\left\{I\mid I\trianglelefteq R\right\}`, options: { color: PURPLE, pointSize: 16 } },
        { latex: R`R\text{ は整域}`, options: { color: GRAY } },
      ],
    },
    {
      label: '整数の点は、行列式の数だけの種類に分かれる — 色の付いた平行四辺形の中の点が、種類ごとの代表。つかんだ点 v は、矢印の先の代表と同じ種類。a と b を動かして平行四辺形をつぶすと、種類は無限個になる',
      flat: true,
      view: { dims: 3, half: 7, xy: [-6, 10, -4, 8] },
      items: [
        knob('a', 3, 1, 6, 1),
        knob('b', 1, 0, 4, 1),
        { latex: R`A=\begin{pmatrix}a&b\\1&2\end{pmatrix}`, options: { visible: false } },
        { latex: R`\mathbb{Z}^{2}/A\mathbb{Z}^{2}`, options: { color: BLUE, pointSize: 9 } },
      ],
    },
  ],
  数論と保型形式: [
    {
      label: '余りの世界の 3 次曲線は、とびとびの点 — 13 で割った余りだけで y² = x³ + ax + b を解いた組の全部。上下の対称は残っている（y と −y）。a と b を動かすと、点の数が 13 の前後で変わる',
      flat: true,
      view: { dims: 3, half: 8, xy: [-4, 16, -1, 13] },
      items: [
        knob('a', 2, 0, 12, 1),
        knob('b', 3, 0, 12, 1),
        { latex: R`C=\left\{\left(x,y\right)\in\mathbb{F}_{13}^{2}\mid y^2=x^3+ax+b\right\}`, options: { color: RED, pointSize: 14 } },
        { latex: R`\left|C\right|`, options: { visible: false } },
        { latex: R`\forall\left(x,y\right)\in C,\ \left(x,-y\right)\in C`, options: { color: GRAY } },
      ],
    },
    {
      label: '同じ方程式でも、数の世界を変えると解の数が変わる — x² + c = 0 の解を、分数・実数・複素数・p で割った余りの 4 つの世界に並べた図（▶ で素数 p を 29 まで変える）。c を −4 にすると、どの世界にも解がある',
      flat: true,
      view: { dims: 3, half: 10, xy: [-14, 14, -10, 10] },
      items: [
        knob('c', 1, -6, 6, 1),
        { latex: R`V_{\mathbb{F}_{29}}\left(x^2+c\right)`, options: { color: ORANGE, pointSize: 12 } },
      ],
    },
    {
      label: '√2 の符号を変えても、変わらない数 — a + b√2 を点 (a, b) に描くと、共役は上下の折り返し。2 つの積 a² − 2b²（ノルム）が同じ数の全部が、1 本の双曲線に並ぶ',
      flat: true,
      view: { dims: 3, half: 6, xy: [-9, 9, -6, 6] },
      items: [
        knob('a', 3, -5, 5, 1),
        knob('b', 1, -4, 4, 1),
        { latex: R`K=\mathbb{Q}\left(\sqrt{2}\right)`, options: { visible: false } },
        { latex: R`a+b\sqrt{2}\text{ in }K`, options: { color: GREEN, pointSize: 14 } },
        { latex: R`N_{K/\mathbb{Q}}\left(a+b\sqrt{2}\right)`, options: { visible: false } },
      ],
    },
  ],
}
