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
      label: '2 変量正規分布の密度（相関係数 0.6）',
      view: { dims: 3, half: 0.25, xy: [-3, 3, -3, 3] },
      items: [
        {
          latex: String.raw`z = \frac{1}{2\pi\sqrt{1-0.6^2}} \exp\left(-\frac{x^2 - 1.2xy + y^2}{2(1-0.6^2)}\right)`,
          options: { color: '#2d70b3', heightColor: 'viridis', bands: 8 },
        },
      ],
    },
    {
      label: 'コーシー分布の密度と標本平均（標準正規分布との比較）',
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
      label: 't 分布の密度（自由度 ν と標準正規分布）',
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
      label: 'ディリクレ分布の密度（パラメータ (2, 3, 2)）',
      view: { dims: 3, half: 6, xy: [-0.2, 1.2, -0.2, 1.2] },
      items: [
        {
          latex: String.raw`\begin{cases} z = 360 x y^2 (1 - x - y) \\ x \ge 0 \\ y \ge 0 \\ x + y \le 1 \end{cases}`,
          options: { color: '#388c46', heightColor: 'viridis' },
        },
      ],
    },
    {
      label: '3 変量正規分布の楕円体（標本と確率）',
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
      label: '点の座標のリスト（負の数と小数を含む 4 点）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`[(0,0,0), (1,1,1), (2,0.5,-1), (3,-1,0.5)]`, options: { color: '#c74440', lineWidth: 9 } }],
    },
    // ---- 情報量 ----
    {
      label: '2 値エントロピー関数と KL 情報量の等高線',
      flat: true,
      view: { dims: 3, half: 1.2, xy: [-0.1, 1.1, -0.1, 1.1] },
      items: [
        { latex: String.raw`y=-x\log_2x-\left(1-x\right)\log_2\left(1-x\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`x\ln\frac{x}{y}+\left(1-x\right)\ln\frac{1-x}{1-y}=0.2`, options: { color: '#c74440' } },
      ],
    },
    {
      label: 'ベルヌーイ分布の KL 情報量（非対称性）',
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
      label: '平均場近似の自由エネルギーと相転移',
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
      label: '線形計画法（多面体の頂点と最適解）',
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
      label: '多目的最適化のパレート最適面',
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
      label: 'ボロノイ領域の境界（距離の最小値による等式）',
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
