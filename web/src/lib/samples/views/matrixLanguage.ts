// 行列の式のサンプル（文書 37 の LN1）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 図は点・線分・列ベクトルの矢印だけ。式の後ろの添字・交換子・1 のベクトル・行列単位・行列の数列の答えは、core/src/views/matrix_language.rs と core/src/expand/units.rs
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const GRAY = '#888888'
const BLACK = '#000000'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })
const unit = { ranges: { t: ['0', '1'] as [string, string], u: ['0', '1'] as [string, string], v: ['0', '1'] as [string, string] } }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '順番を入れ替えたずれは、行列 1 つで測れる — 縦にずらしてから横にずらした点（青）と、横が先の点（赤）は、別の所に着く。その差（緑）は、どの点から始めても [A, B] を掛けたもの。黒い点の a・b と、ずらす量 k を動かして',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 5, xy: [-2, 8, -2, 6] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0, 1.4) },
        { latex: 'a=1.5', param: 'a', options: slider(-1, 2) },
        { latex: 'b=1', param: 'b', options: slider(-1, 2) },
        { latex: R`A=I_2+kE_{12}`, options: { visible: false } },
        { latex: R`B=I_2+kE_{21}`, options: { visible: false } },
        { latex: R`p=\left(a,b\right)`, options: { color: BLACK } },
        { latex: R`\left[p+t\left(Bp-p\right),Bp+t\left(ABp-Bp\right)\right]`, options: { color: BLUE, lineWidth: 1.5, ...unit } },
        { latex: R`\left[p+t\left(Ap-p\right),Ap+t\left(BAp-Ap\right)\right]`, options: { color: RED, lineWidth: 1.5, ...unit } },
        { latex: R`ABp`, options: { color: BLUE } },
        { latex: R`BAp`, options: { color: RED } },
        { latex: R`BAp+t\left[A,B\right]p`, options: { color: GREEN, lineWidth: 3, ...unit } },
        { latex: R`\left[A,B\right]=k^2\left(E_{11}-E_{22}\right)` },
        { latex: R`\operatorname{tr}\left(\left[A,B\right]\right)=0` },
      ],
    },
    {
      label: '同じ足し算のくり返しなのに、向きがそろっていく — 2 つの数 (a, b) を (b, a + b) に替える行列を何度も掛けると、点は赤い直線に吸い寄せられる。右上の成分を取り出すと、並ぶのはフィボナッチ数。100 番目も最後の桁まで',
      flat: true,
      view: { dims: 3, half: 7, xy: [-1.5, 10.5, -1, 9] },
      play: 'a',
      items: [
        { latex: 'a=1', param: 'a', options: slider(-1, 1.5) },
        { latex: R`F=\begin{pmatrix}0&1\\1&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`p=\left(a,1-a\right)`, options: { color: BLACK } },
        { latex: R`y=\frac{1+\sqrt5}{2}x`, options: { color: RED, lineWidth: 1.5 } },
        { latex: R`\left[Fp,F^2p,F^3p,F^4p,F^5p\right]`, options: { color: BLUE } },
        { latex: R`\left(F^{10}\right)_{12}` },
        { latex: R`\left(F^{100}\right)_{12}=354224848179261915075` },
      ],
    },
    {
      label: '平均を引くと、みんな同じ直線に乗る — 点 (a, b) から、2 つの数の平均を引く行列が P。どこから引いても、行き先は灰色の直線の上。2 回引いても 1 回と同じで、全部 1 のベクトルは消える',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 5, xy: [-5.5, 6.5, -4.5, 4.5] },
      items: [
        { latex: 'a=4', param: 'a', options: slider(-4, 5) },
        { latex: 'b=2', param: 'b', options: slider(-4, 4) },
        { latex: R`P=I_2-\frac{\mathbf{1}\mathbf{1}^{\mathsf T}}{2}`, options: { visible: false } },
        { latex: R`p=\left(a,b\right)`, options: { color: BLACK } },
        { latex: 'y=-x', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`p+t\left(Pp-p\right)`, options: { color: RED, lineWidth: 2, ...unit } },
        { latex: 'Pp', options: { color: BLUE } },
        { latex: 'P^2=P' },
        { latex: R`P\mathbf{1}=0` },
      ],
    },
    {
      label: '回転は、行列を肩に乗せた e — J は「直角に回す」だけの行列。その s 倍を e の肩に乗せると、ちょうど角度 s の回転になる。s を ▶ で動かすと、2 本の矢印が直角のまま回る。1 回して 2 回すのは、3 回すのと同じ',
      flat: true,
      play: 's',
      view: { dims: 3, half: 2.6, xy: [-2.4, 2.4, -1.8, 1.8] },
      items: [
        { latex: 's=0.7', param: 's', options: slider(0, 6.28) },
        { latex: R`J=E_{21}-E_{12}`, options: { visible: false } },
        { latex: R`Q\left(a\right)=e^{aJ}`, options: { visible: false } },
        { latex: 'x^2+y^2=1', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`Q\left(s\right)`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`Q\left(1\right)Q\left(2\right)=Q\left(3\right)` },
        { latex: R`Q\left(1\right)Q\left(2\right)=Q\left(2\right)` },
      ],
    },
    {
      label: '道の数を、行列に数えてもらう — 4 つの点を、線でつながっていれば 1、いなければ 0 と書いた表が G。G を n 回掛けた表の (1, 4) 成分は、左の赤い点から右の赤い点へ、ちょうど n 本の線をたどって行く道の数。n を動かすと 0, 2, 2, 10, … と増える。2 本で行く道 2 つは、絵で数えられる',
      flat: true,
      view: { dims: 3, half: 3, xy: [-3.4, 3.4, -2.4, 2.4] },
      items: [
        { latex: 'n=2', param: 'n', options: slider(1, 8, 1) },
        { latex: R`G=\begin{pmatrix}0&1&1&0\\1&0&1&1\\1&1&0&1\\0&1&1&0\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left(G^{n}\right)_{1,4}` },
        { latex: R`\left(G^{2}\right)_{1,4}=2` },
        {
          latex: R`\left[\left(-2+2t,1.5t\right),\left(-2+2t,-1.5t\right),\left(0,-1.5+3t\right),\left(2-2t,1.5t\right),\left(2-2t,-1.5t\right)\right]`,
          options: { color: GRAY, lineWidth: 2, ...unit },
        },
        { latex: R`\left[\left(0,1.5\right),\left(0,-1.5\right)\right]`, options: { color: BLUE } },
        { latex: R`\left[\left(-2,0\right),\left(2,0\right)\right]`, options: { color: RED } },
        { latex: R`\mathbf{1}^{\mathsf T}G\mathbf{1}=10` },
      ],
    },
  ],
}
