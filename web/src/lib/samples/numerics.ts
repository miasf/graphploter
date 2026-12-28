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
      label: 'ニュートン法で √2 を求める数列 a_{n+1} = (a_n + 2/a_n)/2（数回で 1.41421… に着く。初めの値 a₁ を動かしても同じ所へ）',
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
      label: 'パデ近似 [2/2] — 分子・分母が 2 次の有理関数で eˣ（灰色）をまねる。原点の近くでよく合い、遠くでは離れる',
      flat: true,
      view: { dims: 3, half: 4, xy: [-6, 4, -1, 8] },
      items: [
        { latex: String.raw`y = \frac{1 + \frac{x}{2} + \frac{x^2}{12}}{1 - \frac{x}{2} + \frac{x^2}{12}}`, options: { color: '#c74440' } },
        { latex: String.raw`y=e^x`, options: { color: '#888888' } },
      ],
    },
    // ---- 偏微分方程式の解（y を時間として見る） ----
    {
      label: '熱方程式の解（フーリエ級数の 6 項。y が時間）— 初めの四角い波の角が、時間とともに丸く低くなる',
      view: { dims: 3, half: 1.5, xy: [0, 3.2, 0, 1.6] },
      items: [
        {
          latex: String.raw`z = \sum_{k=0}^{5} \frac{4}{(2k+1)\pi} e^{-(2k+1)^2 y} \sin((2k+1)x)`,
          options: { color: '#fa7e19', heightColor: 'viridis' },
        },
      ],
    },
    {
      label: '波動方程式の解 — 初めに重なった山が、左右に同じ速さで分かれて進む。▶ は方程式 uₜₜ = uₓₓ を初めの形から解いた動き。灰色は、同じ解を式 e^{−(x − s)²} + e^{−(x + s)²} で書いた時刻 s の形で、▶ がそこを通るとき重なる',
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
      label: 'バーガース方程式の進む段（tanh の形）— 2 から 0 へ下りる急な段が、形を保って速さ 1 で進む。▶ は方程式 uₜ + u uₓ = uₓₓ/4 を解いた動き、灰色は式 1 − tanh 2(x − s) の時刻 s の形で、▶ がそこを通るとき重なる',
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
      label: 'ブリーザー解 — サイン・ゴルドン方程式（y が時間）。その場で膨らんだりへこんだりを繰り返し、広がらない',
      view: { dims: 3, half: 3, xy: [-6, 6, -6, 6] },
      items: [{ latex: String.raw`z = 4\arctan\left(\frac{0.75 \sin(0.8 y)}{\cosh(0.6 x)}\right)`, options: { color: '#6042a6', heightColor: 'viridis' } }],
    },
    {
      label: '調和関数 r⁴cos 4θ（ラプラス方程式の解。原点から 4 つの向きに上り、その間の 4 つの向きに下る。原点の近くは平ら）',
      view: { dims: 3, half: 1.2 },
      items: [{ latex: String.raw`z = r^4 \cos(4\theta)`, options: { color: '#388c46', heightColor: 'viridis' } }],
    },
    // ---- 信号とフィルタ ----
    {
      label: 'バターワースの低域フィルタ（n 次）の振幅 1/√(1 + x²ⁿ) — 次数 n を ▶ で上げると、通す帯域は平らなまま、x = 1 から先が崖になる。どの次数も x = 1 で 1/√2（黒い点）を通る',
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
      label: 'チェビシェフのフィルタ（4 次）の振幅 — |x| ≤ 1 では 1 と 0.95 の間を波打ち、その外でバターワースより速く落ちる',
      flat: true,
      view: { dims: 3, half: 2, xy: [-0.3, 3, -0.2, 1.3] },
      items: [
        { latex: String.raw`y = \frac{1}{\sqrt{1 + 0.1 T_4(x)^2}}`, options: { color: '#c74440' } },
        { latex: String.raw`y = \frac{1}{\sqrt{1 + x^8}}`, options: { color: '#888888' } },
      ],
    },
    {
      label: 'ハン窓 (1 − cos 2πx)/2 とハミング窓（灰色）— 区間 [0, 1] の両端へなめらかに 0 へ下げる（ハミングは端に 0.08 を残す。小窓）。周波数 b の波をそのまま切り取ると、遠くの周波数までもれる（赤）。ハン窓を掛けると、山は太るが、もれは速く消える（青）。縦は大きさの常用対数',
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
      label: '単位円の上の周波数応答 |H(eˣⁱ)|（零点 0.5、極 a e^{0.5i}）— 周波数 x が極の向き 0.5（灰色の縦線）に来ると山になる。▶ で極（小窓の赤い点）を単位円に近づけると、山が鋭く高くなる',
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
      label: 'メキシカンハットのウェーブレット (1 − x²)e^{−x²/2}（ガウス関数の 2 階微分の符号を変えた形。中央の山と両側の浅い谷。小窓）— ▶ で段のある信号 f（灰色）の上をすべらせて重ねると、平らな所では 0 になり、段の所だけが揺れて残る（赤）。幅は s',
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
      label: 'モルレーのウェーブレット（実部）e^{−x²/2c²}cos 5x — ガウス関数の包み（灰色）の中で振れる波の束。c を ▶ で広げると波の数が増え、周波数の山（小窓）は 5 に細く集まる。時刻と周波数の両方は細くできない',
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
      label: 'べき乗の法則 y = x^{−5/3}（乱流のエネルギーの分布の傾き。x を 2 倍にすると y は約 0.31 倍）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-0.5, 6, -0.5, 3] },
      items: [{ latex: String.raw`y = x^{-5/3}`, options: { color: '#6042a6' } }],
    },
    // ---- 常微分方程式 ----
    {
      label: '1 階線形の常微分方程式 y′ + P(x)y = Q(x)（P(x) = 2x, Q(x) = x。どの解も y = 1/2 に近づく）',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: String.raw`P\left(x\right)=2x`, options: { color: '#888888', visible: false } },
        { latex: String.raw`Q\left(x\right)=x`, options: { color: '#888888', visible: false } },
        { latex: String.raw`y' + P(x)y = Q(x)`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '減衰振動 y″ + 2ζω₀y′ + ω₀²y = 0（減衰の割合 ζ が 1 未満で振れながら、1 以上で振れずに 0 へ）',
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
      label: '基本の場 ∇(xy)・(x, y)・(−y, x)（湧き出す場の発散は 2、回る場の回転は (0, 0, 2)）',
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
      label: '−2t cos(ax) とその導関数 2ta sin(ax)（1 周期 |x| ≤ π/a の所だけ。a を上げると周期が縮み、傾きの振れが大きくなる）',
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
      label: 'ルンゲの関数 1/(1 + 25x²) — [−1, 1] の 11 個の点を通る 10 次の多項式（赤）は、点が等間隔（s = 0）だと両端で 2 近くまで振れる。s を ▶ で 1 に近づけて点を両端に寄せると（チェビシェフの点）、振れが消える',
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
      label: '2 次遅れの系のナイキスト線図 1/((iω)² + c iω + 1)（ω を媒介変数 t に）— ω = 0 の点 1 から出て、原点へ巻き込む。▶ で周波数 b を上げると、線の上を進む点の長さと向きが、小窓の出力の波（赤）の大きさと遅れになる（灰色が入力の波）',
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
      label: '同じ 2 次の系のボーデ線図（ゲイン）— 横は log₁₀ω、縦は dB の 1/10。減衰 c を ▶ で小さくすると x = 0 の共振の山が伸び、大きくすると消える。遠くではどの c でも同じ 2 本の直線（灰色。1 桁ごとに 40 dB）に沿う',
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
      label: '根軌跡を実軸で — x³ + 4x² + 5x + y = 0 の y をゲイン K と読むと、横線 y = K との交点が s³ + 4s² + 5s + K = 0 の実根（小窓）。複素平面では K を ▶ で上げると 3 つの根（赤）が灰色の道を動き、K = 20 で 2 つが虚軸を右へ越えて不安定になる',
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
      label: 'ガボールフィルタ e^{−(x² + y²)/2} cos(4x + 2y) — ガウスの山に縞を掛けた形（縞は (4, 2) の向きに並ぶ。遠くでは平ら）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = e^{-(x^2 + y^2)/2} \cos(4x + 2y)`, options: { color: '#1a9ea0' } }],
    },
    ...FV16A_NUMERICS,
    ...FV17A_NUMERICS,
    ...FV17B_NUMERICS,
  ],
}
