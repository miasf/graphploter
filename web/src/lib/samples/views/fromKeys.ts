// 数式キーボードの長押しの候補から移した例（2026-12-25）。候補は入力の部品だけにして、定理や定義の全文は、動かせる例としてここに置く
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const BLACK = '#000000'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  積分の見せ方: [
    {
      label: '穴のあいた波でも、広さは 0 から測れる — sin t / t は t = 0 で 0 ÷ 0。それでも 0 から x までの広さ（赤）は、とぎれずに 0 から始まる。a を ▶ で右へ動かすと、波を越えるたびに増えて減って、π/2 に落ち着く',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 8, xy: [-7, 13, -2.6, 2.8] },
      items: [
        { latex: 'a=3', param: 'a', options: slider(0, 12, 0.1) },
        { latex: R`y=\frac{\sin x}{x}`, options: { color: BLUE } },
        { latex: R`\int_0^a\frac{\sin t}{t}\,dt`, options: { color: BLUE } },
        { latex: R`S\left(x\right)=\int_0^x\frac{\sin t}{t}\,dt`, options: { color: RED } },
        { latex: R`\left(a,S\left(a\right)\right)`, options: { color: BLACK } },
        { latex: R`y=\frac{\pi}{2}`, options: { color: GREEN, opacity: 0.5 } },
      ],
    },
  ],
  積分定理: [
    {
      label: '外の輪から、内の輪を 2 回引く — 向きのついた輪どうしを足し引きした K に沿って回る。▶ で内の輪の広さ b を増やすと、b = 2 で合計がちょうど 0 になる',
      flat: true,
      play: 'b',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 'b=1', param: 'b', options: slider(0.1, 3.5, 0.1) },
        { latex: R`\omega=x\,dy`, options: hidden },
        { latex: R`\gamma_1\left(t\right)=\left(2\cos t,2\sin t\right)`, options: hidden },
        { latex: R`\gamma_2\left(t\right)=\left(\sqrt{b}\cos t,\sqrt{b}\sin t\right)`, options: hidden },
        { latex: R`K=\gamma_1-2\gamma_2`, options: hidden },
        { latex: R`\int_K\omega`, options: { color: GREEN } },
      ],
    },
    {
      label: '4 歩で 1 周したのに、出発点に戻らない — 横・縦・横の逆・縦の逆と、同じ幅 k で 4 回ずらす。どちらの向きも 1 つずつなら戻るのに、混ぜるとずれる。ずれの素は A ∧ A（k を ▶）',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 3, xy: [-1.2, 4.2, -1.2, 2.4] },
      items: [
        { latex: 'k=0.5', param: 'k', options: slider(0, 1, 0.02) },
        { latex: R`A=\begin{pmatrix}0&dx\\dy&0\end{pmatrix}`, options: hidden },
        { latex: R`dA` },
        { latex: R`dA+A\wedge A`, options: { color: PURPLE } },
        { latex: R`\left(1+kt,1\right)\left\{0\le t\le1\right\}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`\left(1+k,1+k\left(1+k\right)t\right)\left\{0\le t\le1\right\}`, options: { color: GREEN, lineWidth: 4 } },
        { latex: R`\left(1+k-k\left(1+k+k^2\right)t,1+k+k^2\right)\left\{0\le t\le1\right\}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`\left(1-k^2-k^3,1+k+k^2-k\left(1-k^2-k^3\right)t\right)\left\{0\le t\le1\right\}`, options: { color: GREEN, lineWidth: 4 } },
        { latex: R`\left(1,1\right)`, options: { color: BLACK } },
        { latex: R`\left(1-k^2-k^3,1+k^2+k^3+k^4\right)`, options: { color: RED } },
      ],
    },
  ],
  極限: [
    {
      label: '横線が 2 回当たったら、1 対 1 ではない — 1 対 1 の定義を自分で書いて、文で判定させる。a が 0 を越えると曲線に山と谷ができ、答えが「偽」に変わって、同じ高さになる 2 つの点が出る',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3, 3, -3, 3] },
      items: [
        { latex: 'a=-1', param: 'a', options: slider(-1.5, 2, 0.25) },
        { latex: 'c=0', param: 'c', options: slider(-2, 2, 0.1) },
        { latex: R`f\left(x\right)=x^3-ax`, options: { color: BLUE, lineWidth: 3 } },
        { latex: R`y=c`, options: { color: RED } },
        { latex: R`\operatorname{Inj}\left(g\right):\Leftrightarrow\forall x\in\mathbb{R}\,\forall y\in\mathbb{R}\left(g\left(x\right)=g\left(y\right)\Rightarrow x=y\right)`, options: hidden },
        { latex: R`\operatorname{Inj}\left(f\right)`, options: { color: GREEN } },
      ],
    },
  ],
}
