// 固有値・最小多項式・標準形・行列の関数のサンプル（文書 37 の LN4。core/src/views/canonical.rs・matrix_functions.rs）。
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, ...(step ? { step, stepExpr: String(step) } : {}), complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '固有値は、どの円の中にいる？ — 対角の成分を中心に、同じ行の残りの大きさを足した長さの円を描くと、固有値はどれかの円に必ず入る。▶ で、対角だけの行列から A まで残りの成分を大きくすると、固有値が中心から歩き出す。c を大きくすると円がつながり、固有値は別の円へも行ける',
      flat: true,
      view: { dims: 3, half: 7 },
      items: [
        { latex: 'c=1', param: 'c', options: slider(0, 3) },
        { latex: R`A=\begin{pmatrix}4&c&0\\-c&1&0.5\\0.5&c&-4\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{gershgorin}\left(A\right)`, options: { color: '#2d70b3', lineWidth: 3 } },
      ],
    },
    {
      label: '箱を積んで、行列の骨組みを見る — 固有値が 2 だけの 4 次の行列。横に並んだ箱 1 段が、1 つの細胞。a を 0 にしたとたんに、長さ 3 の段が 2 と 1 に切れる（数を少し変えるだけで、骨組みは急に変わる）。▶ で、(A − 2I) を何回掛けたら消えるかを左の列から数える',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-1, 1, 0.5) },
        { latex: R`A=\begin{pmatrix}2&1&0&0\\0&2&a&0\\0&0&2&0\\0&0&0&2\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{jordanblocks}\left(A\right)`, options: { color: '#c74440', lineWidth: 3 } },
        { latex: R`\operatorname{jordan}\left(A\right)`, options: { visible: false } },
      ],
    },
    {
      label: '行列を入れると消える、いちばん低い式 — 太い線は最小多項式、橙の線は固有多項式のグラフ。a が 0 でない間は 2 つの線は重なっていて、2 の所で軸に触れる。a を 0 にすると、行列を消すのに 2 次の式で足りるようになり、線が 2 の所を突き抜ける。下の 2 行は、式に行列そのものを入れた真偽',
      flat: true,
      view: { dims: 3, half: 6 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-1, 1, 0.5) },
        { latex: R`A=\begin{pmatrix}2&a&0\\0&2&0\\0&0&-1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{minpoly}\left(A\right)`, options: { color: '#6042a6', lineWidth: 4 } },
        { latex: R`p\left(t\right)=\left(t-2\right)\left(t+1\right)`, options: { visible: false } },
        { latex: R`p\left(A\right)=O` },
        { latex: R`\chi_A\left(A\right)=O` },
      ],
    },
    {
      label: '同じ点を打つ、別のタイル — 整数の組 (2, 0) と (a, 3) を足し引きして届く点が、濃い点。a を 1 ずつ動かすと、点の並びも、点を作り直した「そろった基底」（u₂ とその何倍か）も変わるが、タイル 1 枚の広さは、いつも 6',
      flat: true,
      view: { dims: 3, half: 8 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-3, 3, 1) },
        { latex: R`M=\begin{pmatrix}2&a\\0&3\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{smith}\left(M\right)`, options: { color: '#388c46', lineWidth: 3 } },
      ],
    },
  ],
  常微分方程式: [
    {
      label: '正方形を川に浮かべる — 線は、点の速さが行列 A で決まる川の流れ。▶ で、浮かべた正方形と 2 本の矢印が、t 秒後の行列 e^{tA} で運ばれる。k は岸へ寄せる強さ: 0 なら回るだけで広さが変わらず、負なら渦に吸い込まれて縮み、正なら広がる',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'k=-0.2', param: 'k', options: slider(-0.5, 0.5) },
        { latex: R`A=\begin{pmatrix}k&-1.5\\1&k\end{pmatrix}`, options: { visible: false } },
        { latex: R`e^{tA}`, options: { color: '#2d70b3', lineWidth: 3 } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: 'いちど大きくふくらんでから、消えていく — 点は、行列 A を k 回掛けたものの大きさ。固有値は 2 つとも 0.7 なので、最後は 0.7 の k 乗の線（橙）と同じ速さで消える。行列の右上の c を大きくすると、消える前の山が高くなる。それでも I + A + A² + … は必ず決まった行列に近づく',
      flat: true,
      view: { dims: 3, half: 12, xy: [-2, 30, -2, 14] },
      items: [
        { latex: 'c=6', param: 'c', options: slider(0, 10) },
        { latex: R`A=\begin{pmatrix}0.7&c\\0&0.7\end{pmatrix}`, options: { visible: false } },
        { latex: R`\operatorname{neumann}\left(A\right)`, options: { color: '#2d70b3', lineWidth: 3 } },
      ],
    },
  ],
}
