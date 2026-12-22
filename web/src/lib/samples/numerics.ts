// 欄「数値計算と信号」（文書 23 の ST11。大分類「解析」）: 反復で根に近づく数列・有理関数の近似、
// 時間を y の向きにとった偏微分方程式の解の面（熱・波・衝撃波・ブリーザー・調和関数）、フィルタの振幅・窓・ウェーブレット・べき乗の法則、
// 1 階・2 階の線形の常微分方程式、勾配・発散・回転の基本の場。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17A_NUMERICS } from './fv17a.ts'
import { FV17B_NUMERICS } from './fv17b.ts'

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
      label: '波動方程式の解（y が時間）— y = 0 で重なった山が、左右に同じ速さで分かれて進む',
      view: { dims: 3, half: 2.5, xy: [-5, 5, -0.5, 4.5] },
      items: [{ latex: String.raw`z = e^{-(x - y)^2} + e^{-(x + y)^2}`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'バーガース方程式の進む段（tanh の形。y が時間）— 2 から 0 へ下りる急な段が、形を保って速さ 1 で進む',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = 1 - \tanh(2(x - y))`, options: { color: '#c74440' } }],
    },
    {
      label: 'ブリーザー解 — サイン・ゴルドン方程式（y が時間）。その場で膨らんだりへこんだりを繰り返し、広がらない',
      view: { dims: 3, half: 3, xy: [-6, 6, -6, 6] },
      items: [{ latex: String.raw`z = 4\arctan\left(\frac{0.5 \sin(0.8 y)}{\cosh(0.6 x)}\right)`, options: { color: '#6042a6', heightColor: 'viridis' } }],
    },
    {
      label: '調和関数 r⁴cos 4θ（ラプラス方程式の解。原点のまわりに山と谷が 4 つずつ交互に並び、中は平ら）',
      view: { dims: 3, half: 1.2 },
      items: [{ latex: String.raw`z = r^4 \cos(4\theta)`, options: { color: '#388c46', heightColor: 'viridis' } }],
    },
    // ---- 信号とフィルタ ----
    {
      label: 'バターワースの低域フィルタ（4 次）の振幅 1/√(1 + x⁸) — 通す帯域はほぼ平らで、x = 1 で 1/√2、その先は急に落ちる',
      flat: true,
      view: { dims: 3, half: 2, xy: [-0.3, 3, -0.2, 1.3] },
      items: [
        { latex: String.raw`y = \frac{1}{\sqrt{1 + x^8}}`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=\frac{1}{\sqrt{2}}`, options: { color: '#888888' } },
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
      label: 'ハン窓 (1 − cos 2πx)/2 とハミング窓（灰色）— 区間 [0, 1] の両端へなめらかに 0 へ下げる（ハミングは端に 0.08 を残す）',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.25, 1.25, -0.2, 1.2] },
      items: [
        { latex: String.raw`y = 0.5\left(1 - \cos(2\pi x)\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=0.54-0.46\cos\left(2\pi x\right)\left\{0\le x\le1\right\}`, options: { color: '#888888' } },
      ],
    },
    {
      label: '単位円の上の周波数応答 |H(eˣⁱ)|（零点 0.5、極 0.8e^{0.5i}）— 周波数 x が極の向き 0.5 に来ると鋭い山になる（極が円に近いほど鋭い）',
      flat: true,
      view: { dims: 3, half: 3.5, xy: [-3.5, 3.5, -0.5, 3.5] },
      items: [{ latex: String.raw`y = \left|\frac{e^{ix} - 0.5}{e^{ix} - 0.8 e^{0.5i}}\right|`, options: { color: '#c74440' } }],
    },
    {
      label: 'メキシカンハットのウェーブレット (1 − x²)e^{−x²/2}（ガウス関数の 2 階微分の符号を変えた形。中央の山と両側の浅い谷）',
      flat: true,
      view: { dims: 3, half: 2, xy: [-5, 5, -1, 1.5] },
      items: [{ latex: String.raw`y = (1 - x^2) e^{-x^2 / 2}`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'モルレーのウェーブレット（実部）e^{−x²/2}cos 5x — ガウス関数の包み（灰色）の中で振れる波の束',
      flat: true,
      view: { dims: 3, half: 2, xy: [-5, 5, -1.5, 1.5] },
      items: [
        { latex: String.raw`y = e^{-x^2/2}\cos(5x)`, options: { color: '#c74440' } },
        { latex: String.raw`y=\pm e^{-\frac{x^2}{2}}`, options: { color: '#888888' } },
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
      // 2 行目は足した行（11 個の等間隔の点を通る 10 次の補間多項式。係数は手で求めたもの）
      label: 'ルンゲの関数 1/(1 + 25x²) — [−1, 1] の 11 個の等間隔の点を通る 10 次の多項式（灰色）は、真ん中では合うのに両端で 2 近くまで振れる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.2, xy: [-1.2, 1.2, -0.6, 2.1] },
      items: [
        { latex: String.raw`y = \frac{1}{1 + 25 x^2}`, options: { color: '#c74440', lineWidth: 3 } },
        {
          latex: String.raw`y=1+\frac{-29800x^2+218100x^4-674375x^6+875000x^8-390625x^{10}}{1768}\left\{-1\le x\le1\right\}`,
          options: { color: '#9a9aa2' },
        },
      ],
    },
    {
      label: '2 次遅れの系のナイキスト線図 1/((iω)² + 0.5iω + 1)（ω を媒介変数 t に）— ω = 0 の点 1 から出て、ω = 1 で −2i を通り、原点へ巻き込む',
      flat: true,
      view: { dims: 3, half: 2.5, xy: [-2, 2.5, -2.5, 1] },
      items: [{ latex: String.raw`\frac{1}{(i t)^2 + 0.5 i t + 1}`, options: { color: '#2d70b3', lineWidth: 3 } }],
    },
    {
      // 2 行目は足した行（縦を 1/10 にした同じ線。2D は縦横の縮尺が同じなので、そのままでは崖のように見える）
      label: '同じ 2 次の系のボーデ線図（ゲイン）— 横は log₁₀ω、縦は dB。x = 0 の共振で約 8 dB の山、その先は 1 桁ごとに 40 dB 下がる（赤は縦を 1/10 にした同じ線）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-3, 3, -5, 1.5] },
      items: [
        { latex: String.raw`y = -10\log_{10}\left((1 - 10^{2x})^2 + (0.4 \cdot 10^x)^2\right)`, options: { color: '#2d70b3', lineWidth: 2 } },
        { latex: String.raw`y=-\log_{10}\left(\left(1-10^{2x}\right)^2+\left(0.4\cdot10^x\right)^2\right)`, options: { color: '#c74440', lineWidth: 3 } },
      ],
    },
    {
      label: '根軌跡を実軸で — x³ + 4x² + 5x + y = 0 の y をゲイン K と読むと、横に引いた線 y = K との交点が s³ + 4s² + 5s + K = 0 の実根',
      flat: true,
      view: { dims: 3, half: 3, xy: [-4, 1, -2, 4] },
      items: [{ latex: String.raw`x^3 + 4x^2 + 5x + y = 0`, options: { color: '#6042a6', lineWidth: 3 } }],
    },
    {
      label: 'ガボールフィルタ e^{−(x² + y²)/2} cos(4x + 2y) — ガウスの山に斜めの縞を掛けた形（縞の向きは (4, 2)、遠くでは平ら）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = e^{-(x^2 + y^2)/2} \cos(4x + 2y)`, options: { color: '#1a9ea0' } }],
    },
    ...FV17A_NUMERICS,
    ...FV17B_NUMERICS,
  ],
}
