// 量が近づく極限のサンプル（文書 28 の RL3・RL6。まとめて足すのは RL8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const PURPLE = '#6042a6'

export const SAMPLES: ViewSamples = {
  '極限': [
    {
      label: '原点へ向かう向きで値が変わる — 輪 x² + y² = δ を縮めても、輪の上の値は −1/2 から 1 まで残る（直線 y = mx に沿えば 1 つの値。m を動かす）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1 },
      items: [
        { latex: 'm=0.5', param: 'm', options: { slider: { min: -4, max: 4, complex: false, stack: false } } },
        { latex: String.raw`\lim_{x^2+y^2\to0}\frac{x^2-y^2}{x^2+2y^2}`, options: { color: RED } },
        { latex: String.raw`y=mx`, options: { color: BLUE } },
        { latex: String.raw`\frac{1-m^2}{1+2m^2}`, options: { color: BLUE } },
      ],
    },
    {
      label: '正と負を行き来しながら 0 に近づく数列で e を作る — 点 (aₙ, 値) が両側から e^c の高さに集まる（c を動かす）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2, xy: [-0.6, 0.6, -0.4, 5] },
      items: [
        { latex: 'c=1', param: 'c', options: { slider: { min: 0.2, max: 1.5, complex: false, stack: false } } },
        { latex: String.raw`a_n=\frac{\left(-1\right)^n}{n}`, options: { visible: false } },
        { latex: String.raw`\lim_{a_n\to0}\left(1+ca_n\right)^{\frac{1}{a_n}}`, options: { color: RED } },
        { latex: String.raw`y=e^c`, options: { color: GREEN } },
      ],
    },
    {
      label: '値の広がりの帯が閉じる・閉じない — 分母の y⁴ を y⁶ に変えただけで、曲線 x = y³ に沿った値 1/2 がいつまでも消えない',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1 },
      items: [
        { latex: String.raw`\lim_{x^2+y^2\to0}\frac{xy^3}{x^2+y^4}`, options: { color: BLUE } },
        { latex: String.raw`\lim_{x^2+y^2\to0}\frac{xy^3}{x^2+y^6}`, options: { color: RED } },
        { latex: String.raw`x=y^3`, options: { color: GREEN } },
      ],
    },
    {
      label: '限りなく遠くでの値 — 原点から離れるほど 1/(x² + y²) は消えるが、横と縦の重みが違うと向きの差が残る（c = 1 のときだけ 1 つの値に決まる）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'c=0.5', param: 'c', options: { slider: { min: 0, max: 2, complex: false, stack: false, step: 0.1, stepExpr: '0.1' } } },
        { latex: String.raw`\lim_{\left\|\left(x,y\right)\right\|\to\infty}\frac{cx^2+y^2+5}{x^2+y^2}`, options: { color: RED } },
      ],
    },
  ],
  // 分割の幅を 0 に近づける極限（RL6）
  'リーマン和とリーマン積分': [
    {
      label: '【定積分・リーマン和の極限】でたらめに選んでも、行き着く先は同じ — 幅のそろわない分割と乱数の代表点。▶ で細かくすると、選び方で動ける帯がつぶれて 1 つの面積になる（山の高さ c・分割の点を動かす）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2.4, xy: [-0.4, 4.4, -0.4, 2.8] },
      items: [
        { latex: 'c=1.2', param: 'c', options: { slider: { min: 0.2, max: 2, complex: false, stack: false } } },
        { latex: String.raw`f\left(x\right)=\frac{x}{4}+c\sin^2\left(x\right)`, options: { color: RED } },
        { latex: String.raw`\Delta=\left[0,1.1,1.6,3,4\right]`, options: { color: BLUE } },
        { latex: String.raw`\zeta_k\in\left[x_{k-1},x_k\right]`, options: { visible: false, view: { pick: 'random' } } },
        { latex: String.raw`\lim_{\left|\Delta\right|\to0}R\left(f,\Delta,\zeta\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '【リーマン積分できない】いくら刻んでも選び方が残る — 有理数の所だけ h だけ高い坂。代表点は任意なので、短冊の高さは下の坂から上の坂まで動ける。帯が閉じるのは h を 0 にしたときだけ',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1, xy: [-0.15, 1.15, -0.2, 1.7] },
      items: [
        { latex: 'h=1', param: 'h', options: { slider: { min: 0, max: 1, complex: false, stack: false, step: 0.1, stepExpr: '0.1' } } },
        { latex: String.raw`\Delta=\left[0,0.3,0.6,1\right]`, options: { color: BLUE } },
        { latex: String.raw`\zeta_k\in\left[x_{k-1},x_k\right]`, options: { visible: false, view: { pick: 'any' } } },
        { latex: String.raw`\lim_{\left|\Delta\right|\to0}R\left(\frac{x}{2}+h\mathbf{1}_{\mathbb{Q}}\left(x\right),\Delta,\zeta\right)`, options: { color: ORANGE } },
        { latex: String.raw`y=\frac{x}{2}`, options: { color: GREEN } },
        { latex: String.raw`y=\frac{x}{2}+h`, options: { color: RED } },
      ],
    },
    {
      label: '【定積分・リーマン和の極限】個数は増えるのに、幅は縮まない — 左の半分を割らず、右の半分だけを n 等分した分割。n → ∞ でも左の半分は幅 1/2・高さ 0 の短冊 1 枚のままで、幅 → 0 の極限より小さい値になる',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1, xy: [-0.15, 1.15, -0.2, 1.2] },
      items: [
        { latex: 'n=4', param: 'n', options: { slider: { min: 1, max: 40, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x\right)=x^2`, options: { color: RED } },
        { latex: String.raw`x_k=\begin{cases}0&k=0\\\frac{1}{2}+\frac{k-1}{2n}&k>0\end{cases}`, options: { visible: false } },
        { latex: String.raw`\Delta=\left\{x_k\right\}_{k=0}^{n+1}`, options: { color: BLUE } },
        { latex: String.raw`R\left(f,\Delta\right)`, options: { color: ORANGE } },
        { latex: String.raw`\lim_{n\to\infty}R\left(f,\Delta\right)`, options: { color: PURPLE, view: { show: 'none' } } },
        { latex: String.raw`\lim_{\left|\Delta\right|\to0}R\left(f,\Delta\right)`, options: { color: GREEN, view: { show: 'none' } } },
      ],
    },
  ],
}
