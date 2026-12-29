// 教科書の値と文の残り（文書 33）のサンプル。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const GRAY = '#888888'
const BLACK = '#000000'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: '重なった 2 つの円の広さを、二重に数えない — 右の円の位置 d を ▶ で動かすと、離れているときは 2π、重なるほど減り、ぴったり重なると π。d = 1 で止めると、右下に π と √3 の入った正確な値',
      flat: true,
      play: 'd',
      view: { dims: 3, half: 3, xy: [-1.6, 4.4, -2.1, 2.1] },
      items: [
        { latex: 'd=1', param: 'd', options: slider(0, 3, 0.25) },
        { latex: R`A=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`, options: { color: BLUE } },
        { latex: R`B=\left\{\left(x,y\right)\mid\left(x-d\right)^2+y^2\le1\right\}`, options: { color: GREEN } },
        { latex: R`\iint_{A\cup B}1\,dA`, options: { color: BLACK } },
        { latex: R`\iint_{A\cap B}1\,dA`, options: { color: RED } },
      ],
    },
  ],
  '極限': [
    {
      label: '1 点での傾き方だけで、曲線をまねる — ln(1 + x) を、x = 0 で何回も微分した値だけから作り直す。n を ▶ で増やすと −1 から 1 までは重なるのに、その先は増やすほど外れる。緑は限りなく足した和で、届くのは 1 まで',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 3, xy: [-1.8, 3.2, -2.6, 2.2] },
      items: [
        { latex: 'n=3', param: 'n', options: slider(1, 12, 1) },
        { latex: R`f\left(x\right)=\ln\left(1+x\right)`, options: { color: GRAY, lineWidth: 2 } },
        { latex: R`y=\sum_{k=0}^{\infty}\frac{f^{(k)}\left(0\right)}{k!}x^k`, options: { color: GREEN, lineWidth: 6 } },
        { latex: R`y=\sum_{k=0}^{n}\frac{f^{(k)}\left(0\right)}{k!}x^k`, options: { color: RED } },
      ],
    },
    {
      label: '大きい方の曲線に乗り換えると、角ができる — c を ▶ で動かすと、放物線と直線のうち高い方だけをたどる赤い曲線の角が動く。下のグラフは傾きで、角の所で段になる。止めると右下に、区間ごとの式と、傾きの決まらない点',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 3, xy: [-2.4, 3.2, -3.4, 4] },
      items: [
        { latex: 'c=0', param: 'c', options: slider(-1, 0.25, 0.05) },
        { latex: R`g\left(x\right)=\max\left(x,x^2+c\right)`, options: hidden },
        { latex: R`y=x^2+c`, options: { color: GRAY, lineWidth: 1 } },
        { latex: R`y=x`, options: { color: GRAY, lineWidth: 1 } },
        { latex: R`y=g\left(x\right)`, options: { color: RED, lineWidth: 4 } },
        { latex: R`y=g'\left(x\right)`, options: { color: PURPLE } },
      ],
    },
  ],
  '数列': [
    {
      label: '足し続けても 2 には届かない — 青い点は 1/k² を n 個足した和（横は n/10）。赤い線の高さ c を動かすと「どの n でも c より小さい」の真偽が変わる。境目は π²/6（紫）で、そこから上は、比べる和ではさんで真と言える',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 10, xy: [-0.25, 2.25, 0.85, 2.15] },
      items: [
        { latex: 'c=2', param: 'c', options: slider(1.2, 2, 0.05) },
        { latex: R`\left\{\left(\frac{n}{10},\sum_{k=1}^{n}\frac{1}{k^2}\right)\mid n\in\left\{1,\dots,20\right\}\right\}`, options: { color: BLUE } },
        { latex: R`y=\frac{\pi^2}{6}`, options: { color: PURPLE, lineWidth: 1 } },
        { latex: 'y=c', options: { color: RED, lineWidth: 3 } },
        { latex: R`\forall n\in\mathbb N,\ \sum_{k=1}^{n}\frac{1}{k^2}<c`, options: { color: BLACK } },
      ],
    },
    {
      label: '掛け算のならしは、4/e に落ち着く — 1 から 2 までを n 等分した目盛りの数を全部掛けて、n 乗根でならす（横は n/10）。点は赤い線 4/e = 1.4715… へ下りていく。c で終わりの目盛りを変えると、落ち着く高さも変わる',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 10, xy: [-0.25, 3.3, 0.7, 2.7] },
      items: [
        { latex: 'c=1', param: 'c', options: slider(0.25, 2, 0.25) },
        { latex: R`\left\{\left(\frac{n}{10},\left(\prod_{k=1}^{n}\left(1+\frac{ck}{n}\right)\right)^{\frac{1}{n}}\right)\mid n\in\left\{1,\dots,30\right\}\right\}`, options: { color: BLUE } },
        { latex: R`y=e^{\int_0^1\ln\left(1+cx\right)dx}`, options: { color: RED } },
        { latex: R`\lim_{n\to\infty}\left(\prod_{k=1}^{n}\left(1+\frac{k}{n}\right)\right)^{\frac{1}{n}}`, options: { color: BLACK, visible: false } },
      ],
    },
  ],
  'ベクトル・行列': [
    {
      label: '同じ行列を掛け続けると、渦を巻く — 点 v に、角 q だけ回して s 倍する行列 A を何度も掛ける。s が 1 より小さければ真ん中へ吸い込まれ、1 を超えると外へ飛んでいく。s = 1 では円の上を回るだけ（s を ▶）',
      flat: true,
      play: 's',
      view: { dims: 3, half: 5, xy: [-6, 6, -4.5, 4.5] },
      items: [
        { latex: 's=0.95', param: 's', options: slider(0.8, 1.05, 0.01) },
        { latex: 'q=0.4', param: 'q', options: slider(0.1, 3, 0.1) },
        { latex: R`A=s\begin{pmatrix}\cos q&-\sin q\\\sin q&\cos q\end{pmatrix}`, options: hidden },
        { latex: R`v=\left(4,0\right)`, options: { color: RED } },
        { latex: R`\left\{A^nv\mid n\in\mathbb N\right\}`, options: { color: BLUE } },
      ],
    },
  ],
}
