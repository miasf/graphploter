// 欄「確率・統計・情報」（文書 23 の ST11。大分類「解析」）: 確率の密度（正規・コーシー・t・ディリクレ）、二次形式の楕円体、
// 情報量（エントロピー・KL 情報量）、平均場の自由エネルギー、最適化の図（実行できる多面体・トレードオフの面・ボロノイの境目）、点の群。
// 題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17B_PROBABILITY } from './fv17b.ts'
import { knob, hidden, RED, BLUE, PURPLE, ORANGE, GRAY } from './live.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, ...(step ? { step } : {}), complex: false, stack: false } })

export const GROUP: SampleGroup = {
  field: '解析',
  title: '確率・統計・情報',
  samples: [
    // ---- 確率の密度 ----
    {
      label: '2 変数の正規分布の密度（相関 0.6。山の等高線が y = x の向きに伸びた楕円になる）',
      view: { dims: 3, half: 0.25, xy: [-3, 3, -3, 3] },
      items: [
        {
          latex: String.raw`z = \frac{1}{2\pi\sqrt{1-0.6^2}} \exp\left(-\frac{x^2 - 1.2xy + y^2}{2(1-0.6^2)}\right)`,
          options: { color: '#2d70b3', heightColor: 'viridis', bands: 8 },
        },
      ],
    },
    {
      label: 'コーシー分布の密度 1/(π(1 + x²)) — 標準正規分布（灰色）より頂きが低く、裾がずっと厚い（平均が決まらない。小窓）。標本を n 個まで平均した値は、正規分布（灰色の点）ならすぐ 0 に寄るのに、コーシー分布（赤）では何個目でも突然跳ぶ（1 行目の「引き直す」で別の標本に）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 12, xy: [-2, 30, -15, 12] },
      items: [
        { latex: String.raw`U_k\sim U\left(0,1\right)`, options: hidden },
        { latex: String.raw`X_k\sim N\left(0,1\right)`, options: hidden },
        { latex: String.raw`b_n=\frac{1}{n}\sum_{k=1}^{n}X_k`, options: { color: GRAY } },
        { latex: String.raw`a_n=\frac{1}{n}\sum_{k=1}^{n}\tan\left(\pi\left(U_k-\frac12\right)\right)`, options: { color: RED, view: { copies: 6 } } },
        { latex: String.raw`y = \frac{1}{\pi(1 + x^2)}`, options: { color: RED, place: 'pane', pane: { range: ['-2', '2', '-0.5', '1'], size: 'm' } } },
        { latex: String.raw`y=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`, options: { color: GRAY, place: 'pane' } },
      ],
    },
    {
      label: 't 分布の密度（自由度 ν）— ν = 1 でコーシー分布、ν を大きくすると標準正規分布（灰色）に近づく',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-3, 3, -0.2, 0.6] },
      items: [
        { latex: String.raw`\nu=1`, param: 'nu', options: slider(0.5, 30, 0.5) },
        {
          latex: String.raw`y = \frac{\Gamma\left(\frac{\nu+1}{2}\right)}{\sqrt{\nu\pi}\Gamma\left(\frac{\nu}{2}\right)}\left(1 + \frac{x^2}{\nu}\right)^{-\frac{\nu+1}{2}}`,
          options: { color: '#c74440' },
        },
        { latex: String.raw`y=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`, options: { color: '#888888' } },
      ],
    },
    {
      label: '三角形の上のディリクレ分布の密度 120xy²(1 − x − y)（確率の単体の外は不等式で切り取る。頂きは (1/4, 1/2)）',
      view: { dims: 3, half: 2, xy: [-0.2, 1.2, -0.2, 1.2] },
      items: [
        {
          latex: String.raw`\begin{cases} z = 120 x y^2 (1 - x - y) \\ x \ge 0 \\ y \ge 0 \\ x + y \le 1 \end{cases}`,
          options: { color: '#388c46', heightColor: 'viridis' },
        },
      ],
    },
    {
      label: '二次形式が一定の楕円体 2x² + 3y² + z² + xy − 0.5yz = c（共分散のある 3 変数の信頼の範囲。交差の項で軸が傾く）— c を ▶ で大きくすると、標本の点（青）を多く包む。下の値が、包まれる確率',
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 3 },
      items: [
        knob('c', 5.99, 0.5, 10, 0.01),
        { latex: String.raw`A,B,C\sim N\left(0,1\right)`, options: hidden },
        { latex: String.raw`\left(0.707A-0.147B-0.022C,0.59B+0.088C,1.011C\right)`, options: { color: BLUE, view: { n: 600 } } },
        { latex: String.raw`2x^2 + 3y^2 + z^2 + xy - 0.5yz = c`, options: { color: PURPLE, opacity: 0.35 } },
        { latex: String.raw`P\left(A^2+B^2+C^2\le c\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: '点の群 — 3 次元の 4 つの点を組のリストで置く',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`[(0,0,0), (1,1,1), (2,0.5,-1), (3,-1,0.5)]`, options: { color: '#c74440', lineWidth: 9 } }],
    },
    // ---- 情報量 ----
    {
      label: '2 値のエントロピー H(x)（x = 1/2 で最大の 1 ビット）と、KL 情報量が 0.2 になる (x, y) の曲線（右の面の高さ 0.2 の等高線）',
      flat: true,
      view: { dims: 3, half: 1.2, xy: [-0.1, 1.1, -0.1, 1.1] },
      items: [
        { latex: String.raw`y=-x\log_2x-\left(1-x\right)\log_2\left(1-x\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`x\ln\frac{x}{y}+\left(1-x\right)\ln\frac{1-x}{1-y}=0.2`, options: { color: '#c74440' } },
      ],
    },
    {
      label: 'ベルヌーイ分布どうしの KL 情報量 D(x‖y) を高さの段で塗った図（対角線 x = y で 0。y が 0・1 に近づくと急に大きくなり、対角線に対して対称でない）',
      flat: true,
      view: { dims: 3, half: 0.6, xy: [0, 1, 0, 1] },
      items: [
        {
          latex: String.raw`z = x \ln\frac{x}{y} + (1 - x) \ln\frac{1 - x}{1 - y}`,
          options: { color: '#fa7e19', heightColor: 'viridis', bands: 10 },
        },
      ],
    },
    {
      label: '平均場の自由エネルギー (1 − T)x²/2 + x⁴/12 — T が 1 を越えると谷が 2 つに分かれ、x = 0 が山になる（対称性の破れ）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-4, 4, -2, 2] },
      items: [
        { latex: String.raw`T=1.6`, param: 'T', options: slider(0, 2.5, 0.05) },
        { latex: String.raw`y = \frac{1-T}{2}x^2 + \frac{1}{12}x^4`, options: { color: '#c74440' } },
      ],
    },
    // ---- 最適化 ----
    {
      label: '線形計画の実行できる範囲 — 不等式 5 本で切った凸の多面体（x + y + z ≤ 4, 2x + y ≤ 5, x, y, z ≥ 0）。もうけ 3x + y + 2z = c の平面（橙）を ▶ で上げていくと、最後に触れるのは角の点（赤。c = 10.5）',
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 4.5, xy: [-1, 4.5, -1, 4.5] },
      items: [
        knob('c', 7, 0, 10.5, 0.05),
        {
          latex: String.raw`\begin{cases} x + y + z \le 4 \\ 2x + y \le 5 \\ x \ge 0 \\ y \ge 0 \\ z \ge 0 \end{cases}`,
          options: { color: '#1a9ea0', opacity: 0.6 },
        },
        { latex: String.raw`3x+y+2z=c`, options: { color: ORANGE, opacity: 0.45 } },
        { latex: String.raw`\left(2.5,0,1.5\right)`, options: { color: RED, lineWidth: 8 } },
      ],
    },
    {
      label: '3 つの目的のトレードオフの面 — 単位球面の x, y, z ≥ 0 の部分（どの点も、ある目的を良くするとほかが悪くなる）。3 つの目的の重み（矢印の向き。a と b）を決めると、面の上の一番よい 1 点が決まる',
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 1.3 },
      items: [
        knob('a', 0.6, 0, 1.57, 0.01),
        knob('b', 0.6, 0, 1.57, 0.01),
        {
          latex: String.raw`\begin{cases} x^2 + y^2 + z^2 = 1 \\ x \ge 0 \\ y \ge 0 \\ z \ge 0 \end{cases}`,
          options: { color: BLUE, opacity: 0.45 },
        },
        { latex: String.raw`\left(t\cos b\cos a,t\cos b\sin a,t\sin b\right)`, options: { color: ORANGE, lineWidth: 4, ranges: { t: ['0', '1'] } } },
        {
          latex: String.raw`\left(\cos b\cos a-u\sin a-v\sin b\cos a,\cos b\sin a+u\cos a-v\sin b\sin a,\sin b+v\cos b\right)`,
          options: { color: ORANGE, opacity: 0.5, ranges: { u: ['-0.4', '0.4'], v: ['-0.4', '0.4'] } },
        },
        { latex: String.raw`\left(\cos b\cos a,\cos b\sin a,\sin b\right)`, options: { color: RED, lineWidth: 8 } },
      ],
    },
    {
      label: 'ボロノイの境目 — 点 (a, b) までの距離が、ほかの 2 点への近い方の距離と等しい曲線（赤）。塗った所は (a, b) がいちばん近い場所で、赤い点をつかんで動かすと、陣地の形が変わる',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 3 },
      items: [
        knob('a', 0, -2.5, 2.5, 0.01),
        knob('b', -1, -2.5, 2.5, 0.01),
        { latex: String.raw`\sqrt{(x-a)^2+(y-b)^2}\le\min\left(\sqrt{(x-1)^2+y^2},\sqrt{(x+1)^2+(y-1)^2}\right)`, options: { color: RED, opacity: 0.2 } },
        { latex: String.raw`\min\left(\sqrt{(x-1)^2+y^2}, \sqrt{(x+1)^2+(y-1)^2}\right) = \sqrt{(x-a)^2+(y-b)^2}`, options: { color: RED } },
        { latex: String.raw`\left[\left(1,0\right),\left(-1,1\right)\right]`, options: { color: BLUE } },
        { latex: String.raw`\left(a,b\right)`, options: { color: RED } },
      ],
    },
    ...FV17B_PROBABILITY,
  ],
}
