// 欄「物理」（文書 23 の ST14。大分類「物理と応用」）: 力学と流体（ポテンシャル・流線・インボリュートの歯形）、
// 電磁気（双極子の等電位面・電位のラプラシアン）、光と波（干渉・回折）、量子と物性（ブロッホ球・軌道・トンネル・ファノ・グラフェン）、
// 統計力学（速さの分布）、相対論（フラムの放物面・回転するブラックホール）。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17B_PHYSICS } from './fv17b.ts'
import { knob, hidden, RED, BLUE, ORANGE, GRAY, BLACK } from './live.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, ...(step ? { step } : {}), complex: false, stack: false } })

export const GROUP: SampleGroup = {
  field: '物理と応用',
  title: '物理',
  samples: [
    // ---- 力学と流体 ----
    {
      label: '円柱まわりのポテンシャル流（循環 Γ と流線）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3 },
      play: 'C',
      items: [
        { latex: String.raw`\Gamma=2`, param: 'Gamma', options: slider(0, 8, 0.1) },
        { latex: String.raw`C=0.5`, param: 'C', options: slider(-2.5, 2.5, 0.05) },
        {
          latex: String.raw`z=y\left(1-\frac{1}{x^2+y^2}\right)+\frac{\Gamma}{2\pi}\ln\sqrt{x^2+y^2}`,
          options: { color: '#2d70b3', heightColor: 'viridis', bands: 16, opacity: 0.5 },
        },
        { latex: String.raw`y \left(1 - \frac{1}{x^2 + y^2}\right) + \frac{\Gamma}{2\pi}\ln\sqrt{x^2 + y^2} = C`, options: { color: '#c74440', lineWidth: 4 } },
        { latex: String.raw`x^2+y^2=1`, options: { color: '#000000', lineWidth: 2 } },
      ],
    },
    {
      label: '制限三体問題の有効ポテンシャルとラグランジュ点',
      flat: true,
      view: { dims: 3, half: 2.2, xy: [-1.8, 1.8, -1.5, 1.5] },
      items: [
        {
          latex: String.raw`z = -\frac{0.8}{\sqrt{(x+0.2)^2+y^2}} - \frac{0.2}{\sqrt{(x-0.8)^2+y^2}} - \frac{1}{2}(x^2 + y^2)`,
          options: { color: '#6042a6', heightColor: 'viridis', bands: 24 },
        },
      ],
    },
    {
      label: '円のインボリュートと糸の動き',
      openFolder: true,
      view: { dims: 3, half: 8 },
      play: 'a',
      items: [
        { latex: String.raw`a=3`, param: 'a', options: slider(0, 6.28, 0.01) },
        { latex: String.raw`(\cos t + t\sin t, \sin t - t\cos t, 0)`, options: { color: '#2d70b3', ranges: { t: ['0', String.raw`2\pi`] } } },
        { latex: String.raw`\left(\cos t,\sin t,0\right)`, options: { color: '#888888', ranges: { t: ['0', String.raw`2\pi`] } } },
        { latex: String.raw`\left(\cos a+ta\sin a,\sin a-ta\cos a,0\right)`, options: { color: '#c74440', lineWidth: 3, ranges: { t: ['0', '1'] } } },
      ],
    },
    // ---- 電磁気 ----
    {
      label: '正負の点電荷の等電位面',
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2.5 },
      items: [
        knob('c', 0.5, 0.2, 2, 0.01),
        { latex: String.raw`\frac{1}{\sqrt{(x-1)^2+y^2+z^2}} - \frac{1}{\sqrt{(x+1)^2+y^2+z^2}} = c`, options: { color: BLUE, opacity: 0.5 } },
        { latex: String.raw`\frac{1}{\sqrt{(x-1)^2+y^2+z^2}} - \frac{1}{\sqrt{(x+1)^2+y^2+z^2}} = -c`, options: { color: RED, opacity: 0.5 } },
        { latex: String.raw`\left(1,0,0\right),\left(-1,0,0\right)`, options: { color: BLACK, lineWidth: 6 } },
      ],
    },
    {
      label: 'ポアソン方程式と電位のラプラシアン',
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`\nabla^2 \left(\frac{1}{\sqrt{x^2 + y^2 + z^2 + 0.1}}\right)`, options: { color: '#c74440' } }],
    },
    // ---- 光と波 ----
    {
      label: '2 つの波源による干渉模様',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        {
          latex: String.raw`z = \left(\cos\left(6\sqrt{(x-1)^2+y^2}\right) + \cos\left(6\sqrt{(x+1)^2+y^2}\right)\right)^2`,
          options: { color: '#2d70b3', heightColor: 'viridis' },
        },
        { latex: String.raw`\left(1,0\right),\left(-1,0\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '二重スリットの干渉縞と回折',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 4, xy: [-4.5, 4.5, -2, 3] },
      items: [
        { latex: String.raw`f(x)=\operatorname{sinc}^2\left(0.8x\right)\cos^2\left(4x\right)\mathbf{1}_{\left[-4.5,4.5\right]}(x)`, options: hidden },
        { latex: String.raw`X\sim f`, options: { color: BLUE, view: { random: true, width: 0.1, n: 4000 } } },
        { latex: String.raw`y = \operatorname{sinc}^2(0.8 x) \cos^2(4 x)`, options: { color: RED } },
        { latex: String.raw`y=\operatorname{sinc}^2\left(0.8x\right)`, options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      label: 'エアリーディスク（円形開口の回折像）',
      flat: true,
      view: { dims: 3, half: 0.02, xy: [-12, 12, -12, 12] },
      items: [
        {
          latex: String.raw`z = \left( \frac{2 J_1\left(\sqrt{x^2 + y^2}\right)}{\sqrt{x^2 + y^2}} \right)^2`,
          options: { color: '#fa7e19', heightColor: 'viridis' },
        },
      ],
    },
    // ---- 量子と物性 ----
    {
      label: 'ブロッホ球とスピンの歳差運動',
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 1.3 },
      items: [
        knob('s', 1, 0, 6.28, 0.02),
        knob('a', 0.6, 0.05, 1.57, 0.01),
        { latex: String.raw`(\sin a\cos t, \sin a\sin t, \cos a)`, options: { color: ORANGE, lineWidth: 3, ranges: { t: ['0', String.raw`2\pi`] } } },
        { latex: String.raw`x^2+y^2+z^2=1`, options: { color: GRAY, opacity: 0.2 } },
        { latex: String.raw`\left(0,0,t\right)`, options: { color: BLUE, ranges: { t: ['-1.2', '1.2'] } } },
        { latex: String.raw`\left(t\sin a\cos s,t\sin a\sin s,t\cos a\right)`, options: { color: RED, lineWidth: 5, ranges: { t: ['0', '1'] } } },
        { latex: String.raw`\left(\sin a\cos s,\sin a\sin s,\cos a\right)`, options: { color: RED, lineWidth: 8 } },
        { latex: String.raw`y=\sin a\cos x\left\{0\le x\le2\pi\right\}`, options: { color: ORANGE, place: 'pane', pane: { range: ['-0.4', '6.6', '-1.5', '1.5'] } } },
        { latex: String.raw`\left(s,\sin a\cos s\right)`, options: { color: RED, lineWidth: 5, place: 'pane' } },
      ],
    },
    {
      label: '2p_z 軌道の角度分布 r = cos²φ',
      view: { dims: 3, half: 1.1 },
      items: [{ latex: String.raw`r = \cos^2\phi`, options: { color: '#6042a6' } }],
    },
    {
      label: 'トンネル効果の透過確率（高さ 2 の障壁）',
      flat: true,
      view: { dims: 3, half: 1.2, xy: [-0.1, 2.3, -0.1, 0.45] },
      items: [{ latex: String.raw`y = \frac{1}{1 + \frac{4\sinh^2\left(2\sqrt{2 - x}\right)}{4 x (2 - x)}}`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'ファノ共鳴の左右非対称な曲線',
      flat: true,
      view: { dims: 3, half: 4, xy: [-6, 6, -0.5, 4] },
      items: [
        { latex: String.raw`y = \frac{(1.5 + x)^2}{1 + x^2}`, options: { color: '#c74440' } },
        { latex: String.raw`\left(-1.5,0\right)`, options: { color: '#000000' } },
      ],
    },
    {
      label: 'グラフェンのエネルギーバンドとディラック錐',
      view: { dims: 3, half: 3.2, xy: [-6, 6, -6, 6] },
      items: [
        {
          latex: String.raw`z = \sqrt{1 + 4\cos\left(\frac{\sqrt{3}}{2}x\right)\cos\left(\frac{y}{2}\right) + 4\cos^2\left(\frac{y}{2}\right)}`,
          options: { color: '#2d70b3', heightColor: 'viridis' },
        },
        {
          latex: String.raw`z=-\sqrt{1+4\cos\left(\frac{\sqrt{3}}{2}x\right)\cos\left(\frac{y}{2}\right)+4\cos^2\left(\frac{y}{2}\right)}`,
          options: { color: '#888888' },
        },
      ],
    },
    {
      label: '対称性の自発的な破れ（メキシカンハット型ポテンシャル）',
      view: { dims: 3, half: 1.3 },
      items: [
        { latex: String.raw`z = (x^2 + y^2 - 1)^2`, options: { color: '#2d70b3', heightColor: 'viridis', opacity: 0.7 } },
        { latex: String.raw`\left(\cos t,\sin t,0.02\right)`, options: { color: '#c74440', lineWidth: 5, ranges: { t: ['0', String.raw`2\pi`] } } },
      ],
    },
    {
      label: 'レナード–ジョーンズ・ポテンシャルと原子の振動',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 2, xy: [0, 3.6, -1.7, 1.7] },
      items: [
        knob('a', 1.6, 1.13, 2.5, 0.01),
        { latex: String.raw`\left(t,4\left(\frac{1}{t^{12}} - \frac{1}{t^6}\right)\right)`, options: { color: BLUE, ranges: { t: ['0.9', '6'] } } },
        { latex: String.raw`\left(2^{\frac{1}{6}},-1\right)`, options: { color: BLACK } },
        {
          latex: String.raw`q'=p,p'=24\left(\frac{2}{q^{13}}-\frac{1}{q^{7}}\right),q(0)=a,p(0)=0,0\le t\le12`,
          options: { color: RED, view: { watch: '((p^(2))/(2))+4(((1)/(q^(12)))-((1)/(q^(6))))', watchLatex: String.raw`\frac{p^2}{2}+4\left(\frac{1}{q^{12}}-\frac{1}{q^{6}}\right)` } },
        },
      ],
    },
    // ---- 統計力学 ----
    {
      label: 'マクスウェル–ボルツマン分布と温度',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-0.3, 5, -0.2, 1] },
      items: [
        { latex: String.raw`T=1`, param: 'T', options: slider(0.2, 3, 0.05) },
        { latex: String.raw`y = 4\pi \left(\frac{1}{2\pi T}\right)^{3/2} x^2 e^{-x^2/(2T)}`, options: { color: '#c74440' } },
        { latex: String.raw`\int_0^{\infty}4\pi\left(\frac{1}{2\pi T}\right)^{3/2}x^2e^{-\frac{x^2}{2T}}dx` },
      ],
    },
    // ---- 相対論 ----
    {
      label: 'フラムの放物面（シュワルツシルト時空の空間）',
      view: { dims: 3, half: 5 },
      items: [
        { latex: String.raw`z = 2\sqrt{\sqrt{x^2 + y^2} - 1}`, options: { color: '#2d70b3', heightColor: 'viridis' } },
        { latex: String.raw`z=-2\sqrt{\sqrt{x^2+y^2}-1}`, options: { color: '#888888' } },
      ],
    },
    {
      label: 'カー・ブラックホールのエルゴ球と事象の地平面',
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 2.2 },
      items: [
        knob('a', 0.9, 0.5, 0.99, 0.01),
        { latex: String.raw`r = 1 + \sqrt{1 - a^2 \cos^2\phi}`, options: { color: BLUE, opacity: 0.3 } },
        { latex: String.raw`x^2+y^2+z^2=\left(1+\sqrt{1-a^2}\right)^2`, options: { color: ORANGE } },
      ],
    },
    ...FV17B_PHYSICS,
  ],
}
