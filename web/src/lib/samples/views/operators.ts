// 数列・多項式の作用素のサンプル（文書 37 の LN7。計算エンジンは core/src/views/operators.rs）。欄の題名（samples.ts の SAMPLE_GROUPS の title）
// ごとに書くと、その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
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
      label: '1 つ左へ詰めると、先頭が消える — ▶ で棒が 1 つずつ左へ引っ越して、a₁ だけ行き場を失う。右へずらしてから戻すと元どおり。順番を逆にすると、もう戻らない',
      flat: true,
      view: { dims: 3, half: 5, xy: [-0.6, 9.4, -4.8, 4.8] },
      items: [
        { latex: R`T\left(a\right)=\left(a_2,a_3,\dots\right)`, options: { color: BLUE } },
        { latex: R`S\left(a\right)=\left(0,a_1,a_2,\dots\right)`, options: { visible: false, color: GREEN } },
        { latex: R`T\left(S\left(a\right)\right)=a` },
        { latex: R`S\left(T\left(a\right)\right)=a` },
      ],
    },
    {
      label: '微分と掛け算、どっちが先？ — 赤は「x を掛けてから微分」、青は「微分してから x を掛ける」。2 つのすき間は、いつも元の式（緑）とぴったり同じ。k で式を変えても崩れない',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 5, xy: [-4, 4, -5, 5] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(-2, 2, 0.25) },
        { latex: R`D\left(p\right)=p'`, options: { visible: false } },
        { latex: R`M\left(p\right)=xp`, options: { visible: false } },
        { latex: R`q\left(x\right)=\frac{x^3}{4}-kx`, options: { color: GREEN } },
        { latex: R`y=D\left(M\left(q\right)\right)`, options: { color: RED } },
        { latex: R`y=M\left(D\left(q\right)\right)`, options: { color: BLUE } },
        { latex: R`D\left(M\left(p\right)\right)-M\left(D\left(p\right)\right)=p` },
      ],
    },
    {
      label: '終わりの無い行列の、角をのぞく — 微分は「1 つ上へずらして、番号を掛ける」マス目だった。左上だけを切り取って計算すると、右下のすみに −3 というおつりが残る',
      flat: true,
      view: { dims: 3, half: 5, xy: [-0.8, 8.6, -8.2, 0.4] },
      items: [
        { latex: R`D\left(p\right)=p'`, options: { color: BLUE } },
        { latex: R`M\left(p\right)=xp`, options: { visible: false } },
        { latex: R`\left[D\right]_4\left[M\right]_4-\left[M\right]_4\left[D\right]_4`, options: { visible: false } },
        { latex: R`\left[DM-MD\right]_4=I_4` },
        { latex: R`\operatorname{tr}\left(\left[D\right]_4\left[M\right]_4-\left[M\right]_4\left[D\right]_4\right)=0` },
      ],
    },
    {
      label: '丸い波だけで、まっすぐな線をまねる — n を増やすと、赤い波が斜めの線に寄っていく。どの波をどれだけ混ぜるかは、線に「影」を落として決めている（端の角だけは、いつまでも頑固）',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 5, xy: [-4, 4, -4, 4] },
      items: [
        { latex: 'n=3', param: 'n', options: slider(1, 12, 1) },
        { latex: R`f\left(x\right)=x`, options: { color: BLUE } },
        { latex: R`s_k\left(x\right)=\sin\left(kx\right)`, options: { visible: false } },
        { latex: R`\left\langle f,g\right\rangle=\int_{-\pi}^{\pi}f\left(x\right)g\left(x\right)\,dx`, options: { visible: false } },
        { latex: R`y=\sum_{k=1}^{n}\frac{\left\langle f,s_k\right\rangle}{\left\langle s_k,s_k\right\rangle}s_k\left(x\right)`, options: { color: RED } },
      ],
    },
    {
      label: '終わりの無い棒を、全部つなぐと — c を下げると棒の減り方がゆるくなる。c が 1 まで下がると、つないだ長さが急に無限大に化ける。高さはどれも 0 に近づくのに',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 5, xy: [-1, 11, -3, 5] },
      items: [
        { latex: 'c=0.75', param: 'c', options: slider(0.25, 2, 0.25) },
        { latex: R`a_n=\frac{3}{n^c}`, options: { visible: false } },
        { latex: R`a\in\ell^{1}`, options: { color: PURPLE } },
        { latex: R`a\in\ell^{2}`, options: { visible: false, color: GREEN } },
        { latex: R`a\in c_{0}`, options: { visible: false } },
      ],
    },
  ],
}
