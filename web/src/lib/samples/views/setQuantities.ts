// 集合と関数の量（文書 36 の RG4: 像の等式・直径・有限集合の商・関数の内積・符号つき測度の全変動）のサンプル。欄の題名ごとに書くと、
// その欄の終わりに足される。題と式は自分たちのもの。どれも開いたときに ▶ を押せるスライダーが 1 つある
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const PURPLE = '#6042a6'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  集合の書き方: [
    {
      label: '重なりを写すと、像の重なりより小さい — x² で、A（青）と B（緑）の重なりだけを写したのが左の橙、別々に写して重なりを取ったのが右の赤。左右の符号違いが同じ値になるので右のほうが長く、b が左の端に着いて B が A を全部含んだときだけ等しい（b を ▶）',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 2.6, xy: [-3, 3, -0.7, 3] },
      items: [
        { latex: 'b=-0.6', param: 'b', options: slider(-1.5, 0, 0.05) },
        { latex: R`f\left(x\right)=x^2`, options: { color: GRAY } },
        { latex: R`A=\left\{x\mid-1.5\le x\le0\right\}`, options: { visible: false } },
        { latex: R`B=\left\{x\mid b\le x\le1.5\right\}`, options: { visible: false } },
        { latex: R`\left\{\left(x,-0.15\right)\mid x\in A\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: R`\left\{\left(x,-0.35\right)\mid x\in B\right\}`, options: { color: GREEN, lineWidth: 5 } },
        { latex: R`\left\{\left(-2.2,y\right)\mid y\in f\left(A\cap B\right)\right\}`, options: { color: ORANGE, lineWidth: 6 } },
        { latex: R`\left\{\left(2.2,y\right)\mid y\in f\left(A\right)\cap f\left(B\right)\right\}`, options: { color: RED, lineWidth: 6 } },
        { latex: R`f\left(A\cap B\right)\subseteq f\left(A\right)\cap f\left(B\right)`, options: { color: GRAY } },
        { latex: R`f\left(A\cap B\right)=f\left(A\right)\cap f\left(B\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: '余りが同じものを 1 つにまとめる — 0 から 11 までを、差が n で割り切れるものどうしで類に分けた商。同じ類は同じ色の弧でつながり、類の数はちょうど n 個（n を ▶。∼ の決まりを書き換えると、同値関係でない所を指して断る）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 6, xy: [-1, 12, -4.2, 4.2] },
      items: [
        { latex: 'n=3', param: 'n', options: slider(1, 6, 1) },
        { latex: R`A=\left\{0,1,2,3,4,5,6,7,8,9,10,11\right\}`, options: { visible: false } },
        { latex: R`x\sim y\Leftrightarrow n\mid x-y`, options: { visible: false } },
        { latex: R`A/{\sim}`, options: { color: BLUE } },
        { latex: R`\left|A/{\sim}\right|`, options: { color: GRAY, visible: false } },
      ],
    },
  ],
  凸と不等式: [
    {
      label: 'いちばん離れた 2 点が、縦から横へ乗り換える — 横の半径 a、縦の半径 1 の楕円板の直径（赤）。a が 1 より小さい間は縦の 2 で変わらず、1 を越えると横へ移って 2a になる（a を ▶）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 2.2, xy: [-3.2, 3.2, -1.9, 1.9] },
      items: [
        { latex: 'a=1.6', param: 'a', options: slider(0.3, 2.8, 0.05) },
        { latex: R`A=\left\{\left(x,y\right)\mid\frac{x^2}{a^2}+y^2\le1\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`\operatorname{diam}\left(A\right)`, options: { color: RED, lineWidth: 5 } },
      ],
    },
  ],
  '測度とルベーグ積分': [
    {
      label: '正と負が打ち消し合う前の大きさ — 符号の変わる重さ ν（青）と、負の所を折り返した |ν|（橙）。区間の全体の ν は正と負が相殺し、|ν| は両方をそのまま足す（c で符号の変わる所を動かす。▶）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2.6, xy: [-0.6, 3.6, -2.3, 2.7] },
      items: [
        { latex: 'c=1.2', param: 'c', options: slider(0, 3, 0.05) },
        { latex: R`d\nu=\left(x-c\right)\,dx-\frac12\delta_2,0\le x\le3`, options: { color: BLUE } },
        { latex: R`\mu=\left|\nu\right|`, options: { color: ORANGE } },
        { latex: R`\nu\left(\left[0,3\right]\right)`, options: { color: BLUE, visible: false } },
        { latex: R`\left|\nu\right|\left(\left[0,3\right]\right)`, options: { color: ORANGE, visible: false } },
        { latex: R`\nu^+\left(\left[0,3\right]\right)`, options: { color: RED, visible: false } },
        { latex: R`\nu^-\left(\left[0,3\right]\right)`, options: { color: GREEN, visible: false } },
      ],
    },
    {
      label: '波どうしの直交 — sin(kx) と sin(2x) の積（灰）を 1 周期で足した内積（赤い高さ）。k が 2 のときだけ大きく残り、ほかの整数では、積の山と谷がちょうど打ち消し合って 0 になる（k を ▶）',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 3.5, xy: [-0.4, 6.8, -1.8, 3.6] },
      items: [
        { latex: 'k=1.5', param: 'k', options: slider(0.5, 5, 0.05) },
        { latex: R`f\left(x\right)=\sin\left(kx\right)`, options: { color: BLUE, visible: false } },
        { latex: R`g\left(x\right)=\sin\left(2x\right)`, options: { color: PURPLE, visible: false } },
        { latex: R`y=f\left(x\right)g\left(x\right)`, options: { color: GRAY } },
        { latex: R`\left\{\left(x,y\right)\mid0\le x\le2\pi,\ 0\le y\le f\left(x\right)g\left(x\right)\right\}`, options: { color: BLUE, opacity: 0.3 } },
        { latex: R`\left\{\left(x,y\right)\mid0\le x\le2\pi,\ f\left(x\right)g\left(x\right)\le y\le0\right\}`, options: { color: ORANGE, opacity: 0.3 } },
        { latex: R`y=\left\langle f,g\right\rangle_{L^2\left(\left[0,2\pi\right]\right)}`, options: { color: RED, lineWidth: 5 } },
      ],
    },
  ],
}
