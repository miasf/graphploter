// 欄「数値計算と信号」（文書 23 の ST11。大分類「解析」）: 反復で根に近づく数列・有理関数の近似、
// 時間を y の向きにとった偏微分方程式の解の面（熱・波・衝撃波・ブリーザー・調和関数）、フィルタの振幅・窓・ウェーブレット・べき乗の法則、
// 1 階・2 階の線形の常微分方程式、勾配・発散・回転の基本の場。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV16A_NUMERICS } from './fv16a.ts'
import { FV17A_NUMERICS } from './fv17a.ts'
import { FV17B_NUMERICS } from './fv17b.ts'
import { knob, hidden, RED, BLUE, PURPLE, ORANGE, GRAY, BLACK } from './live.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, ...(step ? { step } : {}), complex: false, stack: false } })

export const GROUP: SampleGroup = {
  field: '解析',
  title: '数値計算と信号',
  samples: [
    // ---- 反復と近似 ----
    {
      label: 'ニュートン法による √2 の近似（漸化式）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-0.5, 10, -0.5, 3.5] },
      items: [
        { latex: String.raw`a_1=1`, param: 'a1', options: slider(0.1, 3, 0.1) },
        { latex: String.raw`a_{n+1} = \frac{1}{2}\left(a_n + \frac{2}{a_n}\right)`, options: { color: '#c74440' } },
        { latex: String.raw`y=\sqrt{2}`, options: { color: '#888888' } },
      ],
    },
    {
      label: 'パデ近似 [2/2]（指数関数の有理関数近似）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-6, 4, -1, 8] },
      items: [
        { latex: String.raw`y = \frac{1 + \frac{x}{2} + \frac{x^2}{12}}{1 - \frac{x}{2} + \frac{x^2}{12}}`, options: { color: '#c74440' } },
        { latex: String.raw`y=e^x`, options: { color: '#888888' } },
      ],
    },
    // ---- 偏微分方程式の解（y を時間として見る） ----
    {
      label: '熱方程式のフーリエ級数解（矩形波の平滑化）',
      view: { dims: 3, half: 1.5, xy: [0, 3.2, 0, 1.6] },
      items: [
        {
          latex: String.raw`z = \sum_{k=0}^{5} \frac{4}{(2k+1)\pi} e^{-(2k+1)^2 y} \sin((2k+1)x)`,
          options: { color: '#fa7e19', heightColor: 'viridis' },
        },
      ],
    },
    {
      label: 'ダランベールの公式（左右に進む 2 つの波）',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 5, xy: [-6, 6, -1.5, 3] },
      items: [
        knob('s', 3, 0, 4, 0.1),
        { latex: String.raw`y = e^{-(x - s)^2} + e^{-(x + s)^2}`, options: { color: GRAY, lineWidth: 5 } },
        { latex: String.raw`u_{tt}=u_{xx},u\left(x,0\right)=2e^{-x^2},-8\le x\le8,0\le t\le4`, options: { color: BLUE } },
      ],
    },
    {
      label: '粘性バーガース方程式の進行波（tanh の形）',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 4, xy: [-3, 6, -2, 4] },
      items: [
        knob('s', 3, 0, 4, 0.1),
        { latex: String.raw`y = 1 - \tanh\left(2x - 2s\right)`, options: { color: GRAY, lineWidth: 5 } },
        { latex: String.raw`u_t+uu_x=\frac{1}{4}u_{xx},u\left(x,0\right)=1-\tanh\left(2x\right),u\left(-4,t\right)=2,u\left(8,t\right)=0,0\le t\le4`, options: { color: RED } },
      ],
    },
    {
      label: 'サイン・ゴルドン方程式のブリーザー解',
      view: { dims: 3, half: 3, xy: [-6, 6, -6, 6] },
      items: [{ latex: String.raw`z = 4\arctan\left(\frac{0.75 \sin(0.8 y)}{\cosh(0.6 x)}\right)`, options: { color: '#6042a6', heightColor: 'viridis' } }],
    },
    {
      label: '調和関数 r⁴cos 4θ（極座標の変数分離解）',
      view: { dims: 3, half: 1.2 },
      items: [{ latex: String.raw`z = r^4 \cos(4\theta)`, options: { color: '#388c46', heightColor: 'viridis' } }],
    },
    // ---- 信号とフィルタ ----
    {
      label: 'バターワースフィルタの次数と遮断特性',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 2, xy: [-0.3, 3, -0.2, 1.3] },
      items: [
        knob('n', 4, 1, 12, 1),
        { latex: String.raw`y = \frac{1}{\sqrt{1 + x^2}}`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`y = \frac{1}{\sqrt{1 + x^{2n}}}`, options: { color: BLUE } },
        { latex: String.raw`y=\frac{1}{\sqrt{2}}`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`\left(1,\frac{1}{\sqrt2}\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: 'チェビシェフフィルタとバターワースフィルタの比較',
      flat: true,
      view: { dims: 3, half: 2, xy: [-0.3, 3, -0.2, 1.3] },
      items: [
        { latex: String.raw`y = \frac{1}{\sqrt{1 + 0.1 T_4(x)^2}}`, options: { color: '#c74440' } },
        { latex: String.raw`y = \frac{1}{\sqrt{1 + x^8}}`, options: { color: '#888888' } },
      ],
    },
    {
      label: 'ハン窓とハミング窓によるスペクトルの漏れの抑制',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 5, xy: [-0.5, 12.5, -7.5, 2.5] },
      items: [
        knob('b', 5, 2, 7, 0.05),
        { latex: String.raw`f(x)=\operatorname{sinc}\left(\pi x\right)`, options: hidden },
        { latex: String.raw`y=\log_{10}\left(\left|f\left(x-b\right)\right|+10^{-5}\right)`, options: { color: RED } },
        { latex: String.raw`y=\log_{10}\left(\left|f\left(x-b\right)+\frac{f\left(x-b-1\right)+f\left(x-b+1\right)}{2}\right|+10^{-5}\right)`, options: { color: BLUE } },
        { latex: String.raw`y = 0.5\left(1 - \cos(2\pi x)\right)\left\{0\le x\le1\right\}`, options: { color: BLUE, place: 'pane', pane: { range: ['-0.25', '1.25', '-0.1', '1.1'] } } },
        { latex: String.raw`y=0.54-0.46\cos\left(2\pi x\right)\left\{0\le x\le1\right\}`, options: { color: GRAY, place: 'pane' } },
      ],
    },
    {
      label: '離散時間系の周波数応答と極の位置',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 3.5, xy: [-3.5, 3.5, -3, 6.5] },
      items: [
        knob('a', 0.8, 0, 0.9, 0.01),
        { latex: String.raw`y = \left|\frac{e^{ix} - 0.5}{e^{ix} - a e^{0.5i}}\right|`, options: { color: RED } },
        { latex: String.raw`x=0.5`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`\left(\cos t,\sin t\right)`, options: { color: GRAY, ranges: { t: ['0', String.raw`2\pi`] }, place: 'pane', pane: { range: ['-1.4', '1.4', '-1.2', '1.2'], size: 'm' } } },
        { latex: String.raw`\left(t\cos0.5,t\sin0.5\right)`, options: { color: GRAY, lineWidth: 1, ranges: { t: ['0', '1'] }, place: 'pane' } },
        { latex: String.raw`\left(a\cos0.5,a\sin0.5\right)`, options: { color: RED, lineWidth: 5, place: 'pane' } },
        { latex: String.raw`\left(0.5,0\right)`, options: { color: BLUE, lineWidth: 5, place: 'pane' } },
      ],
    },
    {
      label: 'メキシカンハット・ウェーブレットによる段差の検出',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 6, xy: [-7, 7, -5, 5] },
      items: [
        knob('s', 0.5, 0.2, 1.5, 0.05),
        { latex: String.raw`f(x)=2\cdot\mathbf{1}_{\left[-4,0\right]}(x)+\mathbf{1}_{\left(0,3\right]}(x)`, options: { color: GRAY } },
        { latex: String.raw`g(x)=\frac{1}{s}\left(1-\frac{x^2}{s^2}\right)e^{-\frac{x^2}{2s^2}}`, options: hidden },
        { latex: String.raw`y=\left(f\ast g\right)\left(x\right)`, options: { color: RED } },
        { latex: String.raw`y = (1 - x^2) e^{-x^2 / 2}`, options: { color: BLUE, place: 'pane', pane: { range: ['-4', '4', '-1', '1.5'] } } },
      ],
    },
    {
      label: 'モルレー・ウェーブレットの時間幅と周波数幅',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2, xy: [-5, 5, -2.5, 1.5] },
      items: [
        knob('c', 1, 0.3, 3, 0.01),
        { latex: String.raw`y = e^{-\frac{x^2}{2c^2}}\cos(5x)`, options: { color: RED } },
        { latex: String.raw`y=\pm e^{-\frac{x^2}{2c^2}}`, options: { color: GRAY } },
        { latex: String.raw`y=ce^{-\frac{c^2\left(x-5\right)^2}{2}}`, options: { color: BLUE, place: 'pane', pane: { range: ['0', '10', '-0.5', '3.2'], size: 'm' } } },
      ],
    },
    {
      label: 'べき乗則 y = x⁻⁵ᐟ³（乱流のエネルギースペクトル）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-0.5, 6, -0.5, 3] },
      items: [{ latex: String.raw`y = x^{-5/3}`, options: { color: '#6042a6' } }],
    },
    // ---- 常微分方程式 ----
    {
      label: '1 階線形微分方程式（y′ + P(x)y = Q(x)）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: String.raw`P\left(x\right)=2x`, options: { color: '#888888', visible: false } },
        { latex: String.raw`Q\left(x\right)=x`, options: { color: '#888888', visible: false } },
        { latex: String.raw`y' + P(x)y = Q(x)`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '減衰振動と臨界減衰（減衰比 ζ）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-1, 10, -2, 2] },
      items: [
        { latex: String.raw`\zeta=0.2`, param: 'zeta', options: slider(0, 2, 0.05) },
        { latex: String.raw`\omega_0=2`, param: 'omega0', options: slider(0.5, 4, 0.1) },
        { latex: String.raw`y'' + 2\zeta \omega_0 y' + \omega_0^2 y = 0`, options: { color: '#2d70b3' } },
      ],
    },
    // ---- 勾配・発散・回転 ----
    {
      label: 'ベクトル場の発散と回転（3 つの基本の場）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: String.raw`\nabla\left(xy\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left(x,y\right)`, options: { color: '#c74440', visible: false } },
        { latex: String.raw`\left(-y,x\right)`, options: { color: '#388c46', visible: false } },
        { latex: String.raw`\nabla\cdot\left(x,y\right)` },
        { latex: String.raw`\nabla\times\left(-y,x,0\right)` },
      ],
    },
    {
      label: '余弦関数 −2t cos(ax) とその導関数',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: String.raw`t=1`, param: 't', options: slider(0, 2, 0.1) },
        { latex: String.raw`a=1`, param: 'a', options: slider(0.5, 3, 0.1) },
        { latex: String.raw`y=-2t\cos\left(ax\right)\left\{-\frac{\pi}{a}\le x\le\frac{\pi}{a}\right\}`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=2ta\sin\left(ax\right)\left\{-\frac{\pi}{a}\le x\le\frac{\pi}{a}\right\}`, options: { color: '#c74440' } },
      ],
    },

    // ---- 補間・制御・画像（文書 23 の ST13） ----
    {
      label: 'ルンゲ現象とチェビシェフ点',
      flat: true,
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 1.2, xy: [-1.2, 1.2, -0.6, 2.1] },
      items: [
        knob('s', 0, 0, 1, 0.01),
        { latex: String.raw`f(x) = \frac{1}{1 + 25 x^2}`, options: { color: GRAY, lineWidth: 3 } },
        { latex: String.raw`g(x)=\left(1-s\right)\frac{x-5}{5}-s\cos\frac{\pi x}{10}`, options: hidden },
        {
          latex: String.raw`P=\left[${[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((k) => String.raw`\left(g(${k}),f(g(${k}))\right)`).join(',')}\right]`,
          options: hidden,
        },
        { latex: 'P', options: { color: BLUE } },
        { latex: String.raw`p(x)=\operatorname{interp}\left(P\right)`, options: hidden },
        { latex: String.raw`\left(t,p(t)\right)`, options: { color: RED, ranges: { t: ['-1', '1'] } } },
      ],
    },
    {
      label: '二次遅れ系のナイキスト線図',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 2.5, xy: [-1.6, 3.4, -3.2, 1] },
      items: [
        knob('b', 0.8, 0.1, 3, 0.01),
        knob('c', 0.5, 0.4, 2, 0.01),
        { latex: String.raw`\frac{1}{(i t)^2 + c i t + 1}`, options: { color: BLUE, lineWidth: 3, ranges: { t: ['0', '20'] } } },
        { latex: String.raw`t\frac{1}{(i b)^2 + c i b + 1}`, options: { color: RED, lineWidth: 2, ranges: { t: ['0', '1'] } } },
        { latex: String.raw`\frac{1}{(i b)^2 + c i b + 1}`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`y=\cos\left(bx\right)`, options: { color: GRAY, place: 'pane', pane: { range: ['0', '9', '-3', '3'], size: 'm' } } },
        { latex: String.raw`y=\operatorname{Re}\left(\frac{e^{ibx}}{(i b)^2 + c i b + 1}\right)`, options: { color: RED, place: 'pane' } },
      ],
    },
    {
      label: '二次系のボード線図（ゲインと減衰）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 3, xy: [-2.5, 2.5, -4, 2.2] },
      items: [
        knob('c', 0.4, 0.1, 3, 0.01),
        { latex: String.raw`y=-\log_{10}\left(\left(1-10^{2x}\right)^2+\left(c\cdot10^x\right)^2\right)`, options: { color: RED, lineWidth: 3 } },
        { latex: String.raw`y=\min\left(0,-4x\right)`, options: { color: GRAY } },
        { latex: String.raw`\left(0,-2\log_{10}c\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: '根軌跡と安定限界（K = 20）',
      flat: true,
      openFolder: true,
      play: 'K',
      view: { dims: 3, half: 3, xy: [-4.8, 3.6, -4.2, 3] },
      items: [
        knob('K', 1, 0, 30, 0.1),
        { latex: String.raw`y\left(3x^2+8x+5-y^2\right)=0`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`s\in\mathbb C` },
        { latex: 's^3+4s^2+5s+K=0', options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`x^3 + 4x^2 + 5x + y = 0`, options: { color: PURPLE, lineWidth: 3, place: 'pane', pane: { range: ['-4', '1', '-1', '3'] } } },
        { latex: String.raw`y=K`, options: { color: ORANGE, place: 'pane' } },
      ],
    },
    {
      label: 'ガボールフィルタ（ガウス関数と平面波の積）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = e^{-(x^2 + y^2)/2} \cos(4x + 2y)`, options: { color: '#1a9ea0' } }],
    },
    ...FV16A_NUMERICS,
    ...FV17A_NUMERICS,
    ...FV17B_NUMERICS,
  ],
}
