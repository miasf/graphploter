// 外積の図のサンプル（文書 40 の EA5。計算エンジンの core/src/views/exterior.rs）: つまんで裏返す平行四辺形・壁に落ちる 3 つの影・4 つの升・間隔で割る差。
// どれも外積の行そのものの図（⚙「見せ方」）で、絵のために書いた式の行は無い。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: 'つまんで裏返すと、面積が負になる — 矢印の先をつかんで、もう 1 本の向こう側まで回す。ぺしゃんこになる瞬間に 0 になり、回る矢印と ± が逆になる。▶ で、4 枚に分かれてから 1 枚に戻る',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-2.5, 6, -2.4, 4.4] },
      items: [
        { latex: R`u=\left(3,1\right)`, options: hidden },
        { latex: R`v=\left(1,2\right)`, options: hidden },
        { latex: R`W=u\wedge v`, options: { color: BLUE } },
        { latex: R`v\wedge u`, options: { color: PURPLE, visible: false } },
      ],
    },
    {
      label: '1 枚の板が、3 枚の壁に影を落とす — 矢印の先をつかんで板を傾けると、影がやせたり裏返ったりして、3 つの数が変わる。▶ で、板の写しが壁へ 1 枚ずつ落ちる。影をたたくと、どの成分を使うかが分かる',
      openFolder: true,
      view: { dims: 3, half: 4.5 },
      items: [
        { latex: R`u=\left(2,0.5,1\right)`, options: hidden },
        { latex: R`v=\left(-0.5,2,1.5\right)`, options: hidden },
        { latex: R`W=u\wedge v`, options: { color: BLUE } },
      ],
    },
    {
      label: '4 つの升のうち、2 つは消え、1 つは裏返る — 矢印どうしのかけ算を、升に分けた表。升をたたくと元の項が光る。▶ で、残った 2 つが重なって 1 つの数になる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [0.4, 10.4, 0.3, 8.3] },
      items: [
        { latex: 'a=3', param: 'a', options: slider(-4, 4, 0.5) },
        { latex: 'b=1', param: 'b', options: slider(-4, 4, 0.5) },
        { latex: 'c=1', param: 'c', options: slider(-4, 4, 0.5) },
        { latex: 'd=2', param: 'd', options: slider(-4, 4, 0.5) },
        { latex: R`\left(ae_1+be_2\right)\wedge\left(ce_1+de_2\right)`, options: { color: BLUE, view: { extpic: 'table' } } },
      ],
    },
    {
      label: '0 になるはずの面積が、割ると残る — 青い曲線の上の近い 2 点と、横向きの矢印で作った平行四辺形。間隔 h を 0 へ近づけるとつぶれるのに、h で割ったほうは、薄い線の形に落ち着く',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-2.2, 3.8, -1.4, 3.4] },
      items: [
        { latex: 'h=0.5', param: 'h', options: slider(-1, 1, 0.05) },
        { latex: 'c=0.5', param: 'c', options: slider(-1, 1.5, 0.1) },
        { latex: R`g\left(s\right)=\left(s,s^2\right)`, options: hidden },
        { latex: R`\left(s,s^2\right)\left\{-2\le s\le2\right\}`, options: { color: BLUE } },
        { latex: R`v=\left(-1.5,0\right)`, options: hidden },
        { latex: R`\left(g\left(c+h\right)-g\left(c\right)\right)\wedge v`, options: { color: RED } },
        { latex: R`g\left(c\right)`, options: { color: GREEN } },
        { latex: R`g\left(c+h\right)`, options: { color: GREEN } },
      ],
    },
    // 断っていた所（文書 40 の EX7）: 条件つきの ∃・いくつかの外積の和・4 次元の 3 次の元・組を動かす和・文字の大きさ
    {
      label: '足した 3 枚の面が、いつも 1 枚に戻る — 空間では、向きつきの面を何枚足しても、2 本の矢印が張る板 1 枚で書ける。s を動かすと板が回り、緑の行が、その板を張る直角な 2 本を答える。4 次元の赤い行では、もう 1 枚に戻せない',
      openFolder: true,
      view: { dims: 3, half: 4.5 },
      items: [
        { latex: 's=1', param: 's', options: slider(-3, 3, 0.5) },
        { latex: R`\xi=2e_1\wedge e_2+s\,e_1\wedge e_3+e_2\wedge e_3`, options: { color: BLUE } },
        { latex: R`\exists u,v\in\mathbb{R}^3,\ \xi=u\wedge v\land u\cdot v=0`, options: { color: GREEN } },
        { latex: R`\eta=e_1\wedge e_2+e_3\wedge e_4`, options: { visible: false, view: { extpic: 'none' } } },
        { latex: R`\exists u,v\in\mathbb{R}^4,\ \eta=u\wedge v`, options: { color: RED } },
        { latex: R`\exists a,b,c,d\in\mathbb{R}^4,\ \eta=a\wedge b+c\wedge d`, options: { color: PURPLE } },
      ],
    },
    {
      label: '4 次元の箱を、4 枚の影で見る — 矢印 3 本が張る箱は、4 次元の中では描けない。座標を 3 つずつ選んだ影の体積を、札 1 枚ずつの立方体にした。a と b を動かすと、影がふくらんだり、裏返って色が変わったりする',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -4, 4] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-3, 3, 0.5) },
        { latex: 'b=2', param: 'b', options: slider(-3, 3, 0.5) },
        { latex: R`u=\left(1,0,0,a\right)`, options: hidden },
        { latex: R`v=\left(0,1,b,0\right)`, options: hidden },
        { latex: R`p=\left(0,0,1,1\right)`, options: hidden },
        { latex: R`u\wedge v\wedge p`, options: { color: BLUE } },
      ],
    },
    {
      label: '掛けた後の行列式は、列を 2 本ずつ選んだ積の和 — 横長の表と縦長の表を掛けた行列式を、2 通りに計算する。s を動かすと両方の数が変わるのに、いつも同じ。升は、選んだ 2 列の小さな行列式',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-1, 9, -0.6, 6.4] },
      items: [
        { latex: 's=1', param: 's', options: slider(-3, 3, 0.5) },
        { latex: R`A=\begin{pmatrix}1 & 2 & 3\\ s & 1 & 2\end{pmatrix}`, options: hidden },
        { latex: R`B=\begin{pmatrix}1 & 0\\ 2 & 1\\ 0 & 3\end{pmatrix}`, options: hidden },
        { latex: R`\Lambda^2A`, options: { color: BLUE } },
        { latex: R`\det\left(AB\right)=\sum_{1\le i<j\le3}\det A_{ij}\det B_{ij}`, options: { color: GREEN } },
        { latex: R`\det\left(AB\right)=\sum_{1\le i<j\le3}\det A_{ij}`, options: { color: RED } },
      ],
    },
    {
      label: 'どの大きさでも、同じ式で書ける — 対角だけが 2 で、ほかは全部 1 の表。大きさ n も、選ぶ行と列の数 k も文字のまま、小さな行列式の和が答えになる。係数を 1 つ変えた赤い行は、合わない大きさまで言い当てる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-0.8, 9.6, -8.8, 0.8] },
      items: [
        { latex: 'm=6', param: 'm', options: slider(2, 8, 1) },
        { latex: R`K_n=\left(\begin{cases}2 & i=j\\ 1 & i\ne j\end{cases}\right)_{i,j=1}^{n}`, options: hidden },
        { latex: R`K_m`, options: { color: BLUE } },
        { latex: R`\operatorname{tr}\Lambda^kK_n` },
        { latex: R`\operatorname{tr}\Lambda^kK_n=\left(k+1\right)\binom nk`, options: { color: GREEN } },
        { latex: R`\operatorname{tr}\Lambda^kK_n=\left(k+2\right)\binom nk`, options: { color: RED } },
      ],
    },
  ],
}
