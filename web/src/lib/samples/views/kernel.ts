// 両端の決まった積分方程式と積分核のサンプル（計算エンジンは core/src/textbook/fredholm.rs、図は core/src/views/kernel.rs）。
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GRAY = '#8a8f98'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })

export const SAMPLES: ViewSamples = {
  '積分方程式・作用素・階段図': [
    {
      label: '自分の合計から決まる直線 — u(x) = x + λ∫₀¹(1 + xy)u(y)dy の答えはいつも直線。λ が 0.79 に近づくと無限に傾き、通りすぎると下から戻る。λ = 1 では水平な −2',
      flat: true,
      play: 'lambda',
      view: { dims: 3, half: 4, xy: [-1.6, 2.6, -5, 5] },
      items: [
        { latex: R`\lambda=1`, param: 'lambda', options: slider(0, 2, 0.05) },
        { latex: R`u\left(x\right)=x+\lambda\int_0^1\left(1+xy\right)u\left(y\right)\,dy`, options: { color: RED, lineWidth: 4 } },
        { latex: 'y=x', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: R`\int_0^1u\left(x\right)\,dx` },
      ],
    },
    {
      label: '数値で解いた曲線と、式の答えが重なる — 核 min(x, y) は掛け算の和に分かれないので、点を増やしながら近似で解く。灰色は、同じ問題を微分方程式に直した答え',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 1.5, xy: [-0.4, 1.4, -0.5, 4.5] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0.1, 1.3, 0.05) },
        { latex: R`u\left(x\right)=1+k^2\int_0^1\min\left(x,y\right)u\left(y\right)\,dy`, options: { color: BLUE, lineWidth: 6 } },
        { latex: R`y=\cos\left(kx\right)+\tan\left(k\right)\sin\left(kx\right)`, options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      label: '積分は、行列の 1 行をなめらかにしたもの — 棒の高さは K(x₀, yⱼ)u(yⱼ)、幅は重み wⱼ。青と赤で正と負。x₀ の点をつかんで動かす。⚙ で棒の数と、点の取り方を替えられる',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.3, 3.5, -2.2, 2.6] },
      items: [
        {
          latex: R`u\left(x\right)=1+\frac{1}{\pi}\int_0^{\pi}\cos\left(x-y\right)u\left(y\right)\,dy`,
          options: { color: BLUE, view: { ikShow: 'row', ikBars: true, ikN: 8, ikX: 0.6 } },
        },
      ],
    },
    {
      label: '山の尾根を、掛け算の面だけで積み上げる — 離れるほど弱まる核 e^{−3|x−y|} を、大きい順に n 個の σu(x)v(y) の和でまねる。⚙ で「選んだ 1 項」「元との差」に替えても、場所と色はそのまま',
      play: 'n',
      view: { dims: 3, half: 0.9, center: [0.5, 0.5, 0.4] },
      items: [
        { latex: 'n=2', param: 'n', options: slider(1, 12, 1) },
        {
          latex: R`u\left(x\right)=1+\int_0^1e^{-3\left|x-y\right|}u\left(y\right)\,dy`,
          options: { color: BLUE, view: { ikShow: 'svd', ikPart: 'sum' }, fieldExprs: { 'view.ikR': 'n' } },
        },
      ],
    },
  ],
}
