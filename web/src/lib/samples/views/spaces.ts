// 空間と写像のサンプル（文書 37 の LN5。計算エンジンの core/src/space.rs と core/src/views/subspaces/spaces.rs）。欄の題名
// （samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '違う点なのに、同じところへ行く — v を斜めの線に沿って動かしても、右の行き先はぴくりとも動かない（▶）。左の線 1 本が、右の点 1 つに化ける。v はつかめる',
      flat: true,
      view: { dims: 3, half: 7, xy: [-9, 9, -5, 5] },
      items: [
        { latex: R`T\left(x,y\right)=\left(x+y,\frac{x+y}{2}\right)`, options: { visible: false } },
        { latex: R`\mathbb{R}^{2}/\ker T\simeq\operatorname{Im}T`, options: { color: BLUE } },
        { latex: R`\ker T`, options: { visible: false } },
        { latex: R`\dim\ker T+\dim\operatorname{Im}T=2` },
      ],
    },
    {
      label: '3 本の矢印をつなぐと、いつも出発点に戻る — 下の棒で倍率を変えても、三角形は閉じたまま。閉じる倍率の組は、まっすぐな 1 本の線に並んでいる',
      flat: true,
      view: { dims: 3, half: 5, xy: [-6, 6, -5, 5] },
      items: [
        { latex: R`v_1=\left(2,0\right)`, options: { visible: false } },
        { latex: R`v_2=\left(1,2\right)`, options: { visible: false } },
        { latex: R`v_3=\left(-1,1\right)`, options: { visible: false } },
        { latex: R`\operatorname{relations}\left(v_1,v_2,v_3\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: '2 枚の紙が交わるところ — 平面と平面は、たいてい 1 本の線で交わる。k を 1 にした瞬間だけ 2 枚が重なって、線が面に化ける（次元が 1 から 2 へ）',
      flat: false,
      play: 'k',
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'k=-1', param: 'k', options: slider(-2, 2, 0.25) },
        { latex: R`U=\operatorname{span}\left\{\left(1,0,1\right),\left(0,1,1\right)\right\}`, options: { visible: false, color: GREEN } },
        { latex: R`W=\operatorname{span}\left\{\left(1,0,1\right),\left(0,1,k\right)\right\}`, options: { visible: false, color: PURPLE } },
        { latex: R`U\cap W`, options: { color: RED } },
        { latex: R`\dim\left(U+W\right)=\dim U+\dim W-\dim\left(U\cap W\right)` },
      ],
    },
    {
      label: '矢印でなく「線」を 1 つの数と思う — 平行な線の 1 本 1 本が、1 つの元。v をつかんで動かすと、乗り移る線が選ばれる。線どうしも、ちゃんと足せる',
      flat: true,
      view: { dims: 3, half: 5, xy: [-6, 6, -5, 5] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(-3, 3, 0.25) },
        { latex: R`U=\operatorname{span}\left\{\left(2,k\right)\right\}`, options: { visible: false } },
        { latex: R`\mathbb{R}^{2}/U`, options: { color: BLUE } },
        { latex: R`\left(3,1\right)+U=\left(5,1+k\right)+U` },
      ],
    },
    {
      label: '微分も、行列だった — 多項式を「係数の並び」と見れば、微分はマス目の掛け算。3 回掛けると、どんな 2 次式も消えてなくなる',
      flat: true,
      view: { dims: 3, half: 5, xy: [-4, 4, -3, 5] },
      items: [
        { latex: R`V=\mathbb{R}\left[t\right]_{\le2}`, options: { color: BLUE } },
        { latex: R`D:V\to V,\ p\mapsto p'` },
        { latex: R`\mathcal{B}=\left(1,t,t^{2}\right)`, options: { visible: false } },
        { latex: R`\left[D\right]_{\mathcal{B}}`, options: { visible: false } },
        { latex: R`D^{3}=O` },
        { latex: R`D^{2}=O` },
        { latex: R`\ker D=\operatorname{span}\left\{1\right\}` },
      ],
    },
    {
      label: '掛け算を「足し算」と呼んでみる — 2 ⊕ 3 = 6、2 ⊙ 3 = 9。それでも足し算の約束は全部守られていて、0 の役は 1 がする。約束を 1 つ壊すと、どこが破れたかが出る',
      flat: true,
      view: { dims: 3, half: 5, xy: [-2, 8, -2, 6] },
      items: [
        { latex: R`x\oplus y=xy` },
        { latex: R`a\odot x=x^{a}` },
        { latex: R`V=\left(\mathbb{R}_{>0},\oplus,\odot\right)`, options: { color: BLUE } },
        { latex: R`2\odot\left(3\oplus4\right)=2\odot3\oplus2\odot4` },
        { latex: R`\dim V=1` },
        { latex: R`y=2^{x}`, options: { color: RED } },
      ],
    },
  ],
}
