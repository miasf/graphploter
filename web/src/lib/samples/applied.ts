// 欄「金融・生物・音・暗号」（文書 23 の ST14。大分類「物理と応用」）: オプションの価格と分散投資、生産関数、
// 個体数と感染症のモデル（ロジスティック・SIR・神経の興奮）、植物の葉の並び、音の波（変調・倍音の和）、署名に使う曲線。
// 題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17B_APPLIED } from './fv17b.ts'
import { knob, RED, BLUE, GREEN, PURPLE, ORANGE, GRAY, BLACK } from './live.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, ...(step ? { step } : {}), complex: false, stack: false } })
const hidden = { visible: false }

export const GROUP: SampleGroup = {
  field: '物理と応用',
  title: '金融・生物・音・暗号',
  samples: [
    // ---- 金融と経済 ----
    {
      label: 'ブラック–ショールズ式とコールの価格（金利 0）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-0.2, 2.5, -0.3, 1.6] },
      items: [
        { latex: String.raw`\sigma=0.3`, param: 'sigma', options: slider(0.05, 1, 0.01) },
        { latex: String.raw`\tau=0.5`, param: 'tau', options: slider(0.01, 3, 0.01) },
        { latex: String.raw`N\left(d\right)=\frac12\left(1+\operatorname{erf}\left(\frac{d}{\sqrt2}\right)\right)`, options: hidden },
        {
          latex: String.raw`y=xN\left(\frac{\ln x+\frac{\sigma^2\tau}{2}}{\sigma\sqrt{\tau}}\right)-N\left(\frac{\ln x-\frac{\sigma^2\tau}{2}}{\sigma\sqrt{\tau}}\right)`,
          options: { color: '#2d70b3' },
        },
        { latex: String.raw`y=\max\left(x-1,0\right)`, options: { color: '#888888', lineWidth: 1.5 } },
      ],
    },
    {
      label: 'コールオプションの価格曲面（株価と満期）',
      view: { dims: 3, half: 2, xy: [0.01, 4, 0.01, 4] },
      items: [
        {
          latex: String.raw`z = x \cdot \frac{1}{2}\left(1 + \operatorname{erf}\left(\frac{\ln(x) + 0.095 y}{0.3\sqrt{2y}}\right)\right) - e^{-0.05 y}\cdot\frac{1}{2}\left(1 + \operatorname{erf}\left(\frac{\ln(x) + 0.005 y}{0.3\sqrt{2y}}\right)\right)`,
          options: { color: '#2d70b3', heightColor: 'viridis' },
        },
      ],
    },
    {
      label: '2 資産の分散投資と相関係数',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.05, 0.3] },
      items: [
        { latex: String.raw`\rho=-0.9`, param: 'rho', options: slider(-1, 1, 0.05) },
        { latex: String.raw`y=\sqrt{0.01x^2+0.04\left(1-x\right)^2+0.04\rho x\left(1-x\right)}\left\{0\le x\le1\right\}`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=0.04x+0.08\left(1-x\right)\left\{0\le x\le1\right\}`, options: { color: '#888888' } },
      ],
    },
    {
      label: 'コブ–ダグラス型生産関数と規模の収穫',
      flat: true,
      view: { dims: 3, half: 4, xy: [0, 4, 0, 4] },
      items: [{ latex: String.raw`z = x^{0.3} y^{0.7}`, options: { color: '#388c46', heightColor: 'viridis', bands: 8 } }],
    },
    // ---- 生物 ----
    {
      label: 'ロジスティック方程式と環境収容力 K',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-1, 8, -0.5, 3.5] },
      items: [
        { latex: String.raw`a=1`, param: 'a', options: slider(0.1, 3, 0.05) },
        { latex: String.raw`K=2`, param: 'K', options: slider(0.5, 3.5, 0.05) },
        { latex: String.raw`y'=ay\left(1-\frac{y}{K}\right),\ y\left(0\right)=\left\{0.2,1,3\right\}`, options: { color: '#388c46' } },
        { latex: String.raw`y=\frac{K}{1+\left(\frac{K}{0.2}-1\right)e^{-ax}}`, options: { color: '#888888', lineWidth: 6, opacity: 0.5 } },
      ],
    },
    {
      label: 'ロジスティック曲線の当てはめと上限の推定',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 6, xy: [-3, 12, -1, 13] },
      items: [
        knob('c', 6.7, 5.9, 7.2, 0.01),
        { latex: String.raw`y = \frac{10}{1 + 9 e^{-x}}`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`P=\left[\left(0,1.1\right),\left(0.5,1.5\right),\left(1,2.3\right),\left(1.5,3.4\right),\left(2,4.4\right),\left(2.5,5.8\right),\left(3,c\right)\right]`, options: hidden },
        { latex: 'P', options: { color: BLUE } },
        { latex: String.raw`f(x)=\operatorname{fit}\left(P,\frac{K}{1+me^{-kx}}\right)`, options: { color: GREEN } },
        { latex: String.raw`y=f(60)`, options: { color: PURPLE, lineWidth: 1.5 } },
      ],
    },
    {
      label: 'ロジスティック写像の数列（周期 2・周期 4・カオス）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1, xy: [-0.5, 12, -0.2, 1.1] },
      items: [
        { latex: String.raw`x_1=0.2`, param: 'x1' },
        { latex: String.raw`r=3.2`, param: 'r', options: { slider: { min: 2.5, max: 4, step: 0.01, complex: false, stack: false, added: true } } },
        { latex: String.raw`x_{n+1} = r x_n (1 - x_n)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: 'SIR モデルの相平面と基本再生産数',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 1, xy: [-0.05, 1.05, -0.25, 0.65] },
      items: [
        knob('b', 2.5, 1.05, 6, 0.05),
        { latex: String.raw`y = 1 - x + \frac{1}{b}\ln(x)`, options: { color: GRAY, lineWidth: 5 } },
        { latex: String.raw`S'=-bSI,I'=bSI-I,S(0)=0.999,I(0)=0.001,0\le t\le30`, options: { color: RED } },
        { latex: String.raw`\left(\frac1b,1-\frac1b-\frac{\ln b}{b}\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: 'フィッツヒュー–南雲モデルのヌルクラインと振動',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 3, xy: [-3, 3, -2, 3] },
      items: [
        knob('c', 0.5, 0, 1.6, 0.01),
        { latex: String.raw`y=x-\frac{x^3}{3}+c`, options: { color: BLUE } },
        { latex: String.raw`y=1.25x+0.8`, options: { color: GREEN } },
        { latex: String.raw`V'=V-\frac{V^3}{3}-W+c,W'=0.08\left(V+0.64-0.8W\right),V(0)=-0.5,W(0)=-0.3,0\le t\le120`, options: { color: RED } },
        { latex: String.raw`\begin{cases} y = x - \frac{x^3}{3} + c \\ y = 1.25 x + 0.8 \end{cases}`, options: { color: BLACK } },
      ],
    },
    {
      label: 'ひまわりの種の配列（フェルマーの螺旋と黄金角）',
      flat: true,
      view: { dims: 3, half: 25 },
      items: [
        { latex: String.raw`r = \sqrt{\theta}`, options: { color: '#888888', lineWidth: 1, angleRanges: { theta: ['0', '40'] } } },
        { latex: String.raw`U_0=\sqrt{2.39996}\cos\left(2.39996\right)`, param: 'U0' },
        { latex: String.raw`V_0=\sqrt{2.39996}\sin\left(2.39996\right)`, param: 'V0' },
        {
          latex: String.raw`U_{n+1}=\sqrt{1+\frac{2.39996}{U_n^2+V_n^2}}\left(U_n\cos\left(2.39996\right)-V_n\sin\left(2.39996\right)\right)`,
          options: hidden,
        },
        {
          latex: String.raw`V_{n+1}=\sqrt{1+\frac{2.39996}{U_n^2+V_n^2}}\left(U_n\sin\left(2.39996\right)+V_n\cos\left(2.39996\right)\right)`,
          options: hidden,
        },
        { latex: String.raw`\operatorname{orbitpoints}\left(U_0,V_0,250\right)`, options: { color: '#fa7e19', lineWidth: 5 } },
      ],
    },
    // ---- 音と信号 ----
    {
      label: '周波数変調（FM）と倍音',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -2.5, 2.5] },
      items: [
        knob('b', 3, 0, 8, 0.1),
        { latex: String.raw`f(x)=\sin(10x + b\sin(2x))`, options: { color: BLUE } },
        { latex: String.raw`y=\frac{f\left(138x\right)}{100}`, options: { color: PURPLE, view: { 'panel.sound': true }, place: 'pane', pane: { range: ['0', '0.05', '-0.02', '0.02'] } } },
      ],
    },
    {
      label: 'ディリクレ核（中央の山と周囲の振動）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 12, xy: [-7, 7, -5, 23] },
      items: [
        { latex: String.raw`N=5`, param: 'N', options: slider(1, 10, 1) },
        { latex: String.raw`y = \frac{\sin((N + 0.5)x)}{\sin(x/2)}`, options: { color: '#6042a6' } },
      ],
    },
    // ---- 暗号 ----
    {
      label: '有限体の上の楕円曲線（y² = x³ + 7）',
      flat: true,
      openFolder: true,
      play: 'p',
      view: { dims: 3, half: 24, xy: [-2, 62, -8, 45] },
      items: [
        knob('p', 37, 5, 43, 2),
        {
          latex: String.raw`\left\{\left(x,y\right)\in\mathbb{Z}^2\mid\operatorname{mod}\left(y^2-x^3-7,p\right)=0,0\le x<p,0\le y<p\right\}`,
          options: { color: RED },
        },
        { latex: String.raw`y=\frac{p}{2}`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`y^2 - x^3 - 7 = 0`, options: { color: BLUE, place: 'pane', pane: { range: ['-3', '5', '-6', '6'] } } },
      ],
    },
    {
      label: 'エドワーズ曲線の加法（点の 2 倍）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 1.3 },
      items: [
        knob('c', 30, 0, 60, 1),
        knob('a', 0.35, 0, 6.28, 0.01),
        { latex: String.raw`g(s)=\sqrt{\frac{2}{1+\sqrt{1+c\sin^2\left(2s\right)}}}`, options: hidden },
        { latex: String.raw`x^2 + y^2 = 1 - c x^2 y^2`, options: { color: ORANGE } },
        { latex: String.raw`x^2+y^2=1`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`\left(g(a)\sin a,g(a)\cos a\right)`, options: { color: RED, lineWidth: 5 } },
        {
          latex: String.raw`\left(\frac{g(a)^2\sin\left(2a\right)}{1-\frac{c}{4}g(a)^4\sin^2\left(2a\right)},\frac{g(a)^2\cos\left(2a\right)}{1+\frac{c}{4}g(a)^4\sin^2\left(2a\right)}\right)`,
          options: { color: BLUE, lineWidth: 5 },
        },
      ],
    },
    ...FV17B_APPLIED,
  ],
}
