// ブロック行列・もう決めた行列の等式・複素の空間・部分空間や商からの写像・行列族の続きのサンプル（文書 37 の LN9）。欄の題名
// （samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。画面の欄は placement.ts。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const GRAY = '#888888'
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '大きな表の行列式を、小さな割り算で片づける — 右下のマスだけを x にした 3 × 3 の表。行列式（灰色）は x のまっすぐな式で、左上の 2 × 2 を先に片づけた式の値（赤い点）が、ぴったり乗る。0 になる所（青）が、右下から引かれる数',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 6, xy: [-4, 8, -6, 6] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(-2, 2, 0.05) },
        { latex: R`A=\begin{pmatrix}2&1\\1&1\end{pmatrix}`, options: hidden },
        { latex: R`b=\begin{pmatrix}1\\k\end{pmatrix}`, options: hidden },
        { latex: R`y=\det\begin{pmatrix}A&b\\b^{\mathsf T}&x\end{pmatrix}`, options: { color: GRAY, lineWidth: 3 } },
        { latex: R`\left[\left(-1,\det A\left(-1-b^{\mathsf T}A^{-1}b\right)\right),\left(1,\det A\left(1-b^{\mathsf T}A^{-1}b\right)\right),\left(3,\det A\left(3-b^{\mathsf T}A^{-1}b\right)\right),\left(5,\det A\left(5-b^{\mathsf T}A^{-1}b\right)\right),\left(7,\det A\left(7-b^{\mathsf T}A^{-1}b\right)\right)\right]`, options: { color: RED } },
        { latex: R`\left(b^{\mathsf T}A^{-1}b,0\right)`, options: { color: BLUE } },
        { latex: R`\det\begin{pmatrix}A&b\\b^{\mathsf T}&3\end{pmatrix}=\det A\left(3-b^{\mathsf T}A^{-1}b\right)` },
      ],
    },
    {
      label: '正しい向きを選ばないと、組み立て直せない — 青は行列 A で写した円。赤は、2 つの矢印の向きに 3 倍と 1 倍だけして組み立てた形 PDP⁻¹。k を −1 に合わせた瞬間だけ重なって、下の等式が真に変わる',
      flat: true,
      view: { dims: 3, half: 4, xy: [-5, 5, -4, 4] },
      items: [
        { latex: 'k=-2', param: 'k', options: slider(-3, 0, 0.25) },
        { latex: R`A=\begin{pmatrix}2&1\\1&2\end{pmatrix}`, options: hidden },
        { latex: R`P=\begin{pmatrix}1&1\\1&k\end{pmatrix}`, options: hidden },
        { latex: R`D=\begin{pmatrix}3&0\\0&1\end{pmatrix}`, options: hidden },
        { latex: R`PDP^{-1}\left(\cos t,\sin t\right)`, options: { color: RED } },
        { latex: R`A\left(\cos t,\sin t\right)`, options: { color: BLUE, lineWidth: 5 } },
        { latex: R`A=PDP^{-1}`, options: { view: { line: true } } },
      ],
    },
    {
      label: '同じ 2 本でも、使える倍率で広さが変わる — i を掛けるのは、直角に回すこと。v と iv は別の矢印なのに、複素数の倍率を許すと「同じ 1 本」に数える。だから次元は、実数の倍率なら 2、複素数の倍率なら 1',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3.5, 3.5, -3, 3] },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(0, 6.25, 0.05) },
        { latex: R`p=\begin{pmatrix}2\cos a\\2\sin a\end{pmatrix}`, options: { color: BLUE } },
        { latex: R`q=\begin{pmatrix}-2\sin a\\2\cos a\end{pmatrix}`, options: { color: RED } },
        { latex: R`U=\operatorname{span}_{\mathbb{C}}\left\{\left(1,i\right),\left(i,-1\right)\right\}`, options: hidden },
        { latex: R`W=\operatorname{span}_{\mathbb{R}}\left\{\left(1,i\right),\left(i,-1\right)\right\}`, options: hidden },
        { latex: R`\dim_{\mathbb{C}}U=1` },
        { latex: R`\dim_{\mathbb{R}}W=2` },
        { latex: R`\dim_{\mathbb{R}}U=2` },
      ],
    },
    {
      label: '線 1 本に、数を 1 つずつ配る — 斜めの線の上なら、どの点から計算しても x − y は同じ。だから「点の関数」が、そのまま「線の関数」になる。▶ で点を線に沿って動かすと、右の値は止まったまま',
      flat: true,
      view: { dims: 3, half: 5, xy: [-6, 6, -5, 5] },
      items: [
        { latex: R`W=\operatorname{span}\left\{\left(1,1\right)\right\}`, options: hidden },
        { latex: R`f:\mathbb{R}^{2}/W\to\mathbb{R},\ \left[\left(x,y\right)\right]\mapsto x-y`, options: { color: BLUE } },
        { latex: R`\dim\ker f=0` },
        { latex: R`\left(3,1\right)+W=\left(4,2\right)+W` },
        { latex: R`\left(3,1\right)+W=\left(4,1\right)+W` },
      ],
    },
    {
      label: '端のマス 1 つで、行列式の育ち方が決まる — 2 と −1 の表の、左上だけを a に替えた。a = 1 なら、どれだけ大きくしても行列式はずっと 1。a を動かすと、大きさに合わせてまっすぐ増えたり減ったりする',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 9, -3, 7] },
      play: 'a',
      items: [
        { latex: 'a=1', param: 'a', options: slider(0.5, 1.5, 0.05) },
        { latex: R`T_n=\left(\begin{cases}a&i=j=1\\2&i=j\\-1&\left|i-j\right|=1\\0\end{cases}\right)_{i,j=1}^{n}`, options: hidden },
        { latex: R`y=1+\left(a-1\right)x`, options: { color: GRAY } },
        { latex: R`\left[\left(1,\det T_1\right),\left(2,\det T_2\right),\left(3,\det T_3\right),\left(4,\det T_4\right),\left(5,\det T_5\right),\left(6,\det T_6\right)\right]`, options: { color: RED } },
        { latex: R`S_n=\left(\begin{cases}c&i=j=1\\2&i=j\\-1&\left|i-j\right|=1\\0\end{cases}\right)_{i,j=1}^{n}`, options: hidden },
        { latex: R`\det S_n=1+n\left(c-1\right)` },
      ],
    },
    {
      label: '九九の表は、1 行分の中身しか無い — どの行も 1 行目の何倍か。だから m 行 n 列にどれだけ広げても、独立な行は 1 本だけ。足し算の表なら 2 本。どちらも、大きさを決めないまま言い切れる',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1.5, 12, -1, 11] },
      items: [
        { latex: 'm=5', param: 'm', options: slider(1, 9, 1) },
        { latex: 'n=9', param: 'n', options: slider(1, 9, 1) },
        { latex: R`B_{m,n}=\left(ij\right)_{1\le i\le m,1\le j\le n}`, options: { color: GREEN } },
        { latex: R`\operatorname{rank}B_{p,q}=1` },
        { latex: R`A_{m,n}=\left(i+j\right)_{1\le i\le m,1\le j\le n}`, options: hidden },
        { latex: R`\operatorname{rank}A_{p,q}\le2` },
        { latex: R`\operatorname{rank}A_{p,q}\le1` },
      ],
    },
  ],
}
