// 欄「離散数学」（文書 23 の ST9）。数え上げの数を連続の関数でつないだグラフ（Γ・積・和）、漸化式の点列、グラフの行列の固有値、
// 有限和の等式と組合せの数の値、符号・情報の式。整数の所の値が見どころなので、2D の表示範囲は整数の点が収まるようにしてある。
import type { SampleGroup } from '../samples'
import { BG1_SUMS } from './bg1.ts'
import { FV17B_DISCRETE } from './fv17b.ts'
import { knob, hidden, RED, BLUE, ORANGE, BLACK } from './live.ts'

const intSlider = (min: number, max: number) => ({ slider: { min, max, stepExpr: '1', step: 1, complex: false, stack: false } })

export const GROUP: SampleGroup = {
  field: '式と計算',
  title: '離散数学',
  samples: [
    {
      label: 'カタラン数を Γ でつないだ曲線 Γ(2x+1)/(Γ(x+2)Γ(x+1))（整数の所の点が 1, 1, 2, 5。小窓）— 右か下へ進む道の数を、斜めの線を越えないように数えると（k = 0）、斜めの線の上の升に 1, 1, 2, 5, 14, 42, … が並ぶ。▶ で線を k 升だけ越えてよいことにすると、二項係数の表に近づく',
      flat: true,
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 6, xy: [-0.9, 10.6, -8.6, 1] },
      items: [
        knob('k', 0, 0, 7, 1),
        {
          latex: String.raw`D\left(i,j\right)=\begin{cases}0&j>i+k\\D\left(i-1,j\right)+D\left(i,j-1\right)&\text{otherwise}\end{cases}`,
          options: { view: { rows: 8, cols: 8, color: 'log', play: 'none' } },
        },
        { latex: String.raw`D\left(i,0\right)=1`, options: hidden },
        { latex: String.raw`D\left(0,j\right)=\mathbf{1}_{j\le k}`, options: hidden },
        { latex: String.raw`\left(t,\frac{\Gamma(2t + 1)}{\Gamma(t + 2)\Gamma(t + 1)}\right)`, options: { color: RED, ranges: { t: ['-0.4', '4'] }, place: 'pane', pane: { range: ['-1', '4.5', '-0.5', '6'] } } },
        { latex: String.raw`\left[\left(0,1\right),\left(1,1\right),\left(2,2\right),\left(3,5\right)\right]`, options: { color: BLUE, place: 'pane' } },
      ],
    },
    {
      label: 'スターリングの近似 √(2πx)(x/e)ˣ と Γ(x+1)（緑の比は x が大きいほど 1 に近づく）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-0.5, 7.5, -0.5, 7] },
      items: [
        { latex: String.raw`y=\Gamma\left(x+1\right)`, options: { color: '#888888' } },
        { latex: String.raw`y = \sqrt{2\pi x}\left(\frac{x}{e}\right)^x`, options: { color: '#c74440' } },
        { latex: String.raw`y=\frac{\sqrt{2\pi x}\left(\frac{x}{e}\right)^x}{\Gamma\left(x+1\right)}`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '三角形のグラフのラプラシアンの固有値 eig（0 と 3 が 2 重。固有空間は直線と平面）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`\operatorname{eig}\begin{pmatrix} 2 & -1 & -1 \\ -1 & 2 & -1 \\ -1 & -1 & 2 \end{pmatrix}` }],
    },
    {
      label: '完全グラフ K₄ の彩色多項式 x(x−1)(x−2)(x−3)（0〜3 色では塗れない）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-1, 4.5, -1.5, 4] },
      items: [{ latex: String.raw`y = x(x - 1)(x - 2)(x - 3)`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'フィボナッチ数列 aₙ₊₂ = aₙ₊₁ + aₙ（a₀・a₁ を変える）',
      flat: true,
      view: { dims: 3, half: 12, xy: [-1, 10, -2, 25] },
      items: [
        { latex: 'a_0=0', param: 'a0', options: intSlider(-5, 5) },
        { latex: 'a_1=1', param: 'a1', options: intSlider(-5, 5) },
        { latex: String.raw`a_{n+2} = a_{n+1} + a_n`, options: { color: '#c74440', lineWidth: 6 } },
      ],
    },
    {
      label: '3 項の線形漸化式 aₙ₊₂ − 5aₙ₊₁ + 6aₙ = 0（解は 2ⁿ と 3ⁿ の組み合わせ。a₀ = 1 のまま a₁ = 2 で 2ⁿ、3 で 3ⁿ）',
      flat: true,
      view: { dims: 3, half: 16, xy: [-1, 7, -3, 35] },
      items: [
        { latex: 'a_0=1', param: 'a0', options: intSlider(-5, 5) },
        { latex: 'a_1=2', param: 'a1', options: intSlider(-5, 5) },
        { latex: String.raw`a_{n+2} - 5 a_{n+1} + 6 a_n = 0`, options: { color: '#2d70b3', lineWidth: 6 } },
      ],
    },
    {
      label: '10 項で切った積 ∏ 1/(1 − xᵏ)（灰色の無限積は |x| < 1 だけ。切った積は外でも値を持ち、0 に近づく）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-2.5, 2.5, -1, 4] },
      items: [
        { latex: String.raw`y=\frac{1}{\left(x;x\right)_{\infty}}`, options: { color: '#888888', lineWidth: 7 } },
        { latex: String.raw`y = \prod_{k=1}^{10} \frac{1}{1 - x^k}`, options: { color: '#6042a6', lineWidth: 2.5 } },
      ],
    },
    {
      label: '1 の 8 乗根の和の大きさ |Σ e^(−2πinx/8)|（x = 0, 8 で高さ 8 の山、ほかの整数で 0。小窓）— x = a での 8 本の矢印を順につなぐと、a が 0 と 8 のときだけまっすぐに伸び、ほかの整数では一回りして始めの点に戻る（▶ で a を動かす）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 5, xy: [-2.5, 8.5, -6, 4] },
      items: [
        knob('a', 1, 0, 8, 0.02),
        {
          latex: String.raw`\left\{\sum_{n=0}^{k-1}e^{-\frac{2\pi ina}{8}}+te^{-\frac{2\pi ika}{8}}\mid0\le t\le1,k\in\left\{0,\dots,7\right\}\right\}`,
          options: { color: ORANGE, lineWidth: 3 },
        },
        { latex: String.raw`\left(0,0\right)`, options: { color: BLACK } },
        { latex: String.raw`\sum_{n=0}^{7}e^{-\frac{2\pi ina}{8}}`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`y = \left|\sum_{n=0}^{7} e^{-2\pi i n x / 8}\right|`, options: { color: ORANGE, place: 'pane', pane: { range: ['-1', '9', '-1', '9'], size: 'm' } } },
        { latex: String.raw`\left(a,\left|\sum_{n=0}^{7}e^{-\frac{2\pi ina}{8}}\right|\right)`, options: { color: RED, lineWidth: 5, place: 'pane' } },
      ],
    },
    {
      label: '第 2 種スターリング数 S(n, k) を和で定義して S(5, 3) = 25 — n 個のものを k 組に分ける分け方の数を、n が縦・k が横の表に。m で割った余りで塗ると（▶ で m を変える）、パスカルの三角形とは違う入れ子の模様が出る',
      flat: true,
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 7, xy: [-1, 14, -13.5, 0.5] },
      items: [
        knob('m', 2, 2, 9, 1),
        { latex: String.raw`S(n, k) = \frac{1}{k!}\sum_{j=0}^{k} (-1)^{k-j}\binom{k}{j} j^n`, options: hidden },
        { latex: String.raw`c\left(n,k\right)=\operatorname{mod}\left(\operatorname{round}\left(S\left(n,k\right)\right),m\right)`, options: hidden },
        { latex: String.raw`\operatorname{table}\left(c,12,12\right)` },
        { latex: String.raw`S\left(5,3\right)` },
      ],
    },
    {
      label: '和の等式 Σ k·k! = (n+1)! − 1 を n ごとに確かめる（n を動かす）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'n=4', param: 'n', options: intSlider(1, 12) },
        { latex: String.raw`\sum_{k=1}^{n} k \cdot k! = (n + 1)! - 1` },
      ],
    },
    {
      label: '通信路の容量 log₂(1 + x)（1 + x が 2 倍になるごとに 1 ずつ増える。x は信号と雑音の強さの比）',
      flat: true,
      view: { dims: 3, half: 8, xy: [-1, 16, -1, 5] },
      items: [{ latex: String.raw`y = \log_2(1 + x)`, options: { color: '#388c46' } }],
    },
    {
      label: 'ジェンセン・シャノン情報量の曲面（x = y の谷で 0）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`z = \frac{1}{2}\left(x\ln\frac{2x}{x+y} + y\ln\frac{2y}{x+y}\right)`, options: { color: '#2d70b3' } }],
    },
    {
      label: '点の並び [(0, 0, 0), (1, 0, 1), (0, 1, 0), (1, 1, −1)]（空間に置いた 4 点）',
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`[(0,0,0), (1,0,1), (0,1,0), (1,1,-1)]`, options: { color: '#c74440' } }],
    },
    ...FV17B_DISCRETE,
    ...BG1_SUMS,
  ],
}
