// 欄「金融・生物・音・暗号」（文書 23 の ST14。大分類「物理と応用」）: オプションの価格と分散投資、生産関数、
// 個体数と感染症のモデル（ロジスティック・SIR・神経の興奮）、植物の葉の並び、音の波（変調・倍音の和）、署名に使う曲線。
// 題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17B_APPLIED } from './fv17b.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, ...(step ? { step } : {}), complex: false, stack: false } })
const hidden = { visible: false }

export const GROUP: SampleGroup = {
  field: '物理と応用',
  title: '金融・生物・音・暗号',
  samples: [
    // ---- 金融と経済 ----
    {
      label: 'ブラック・ショールズ式のコールの価格（金利 0。行使価格 1）— 曲線はいつも満期の払い max(x − 1, 0)（灰色）の上にあり、τ か σ を小さくすると折れ線に近づく',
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
      label: 'コールの価格の面（x が株価、y が満期までの年数。行使価格 1・金利 5 %・σ = 0.3）— y → 0 の縁で折れ線 max(x − 1, 0) に近づき、満期が遠いほど高い',
      view: { dims: 3, half: 2, xy: [0.01, 4, 0.01, 4] },
      items: [
        {
          latex: String.raw`z = x \cdot \frac{1}{2}\left(1 + \operatorname{erf}\left(\frac{\ln(x) + 0.095 y}{0.3\sqrt{2y}}\right)\right) - e^{-0.05 y}\cdot\frac{1}{2}\left(1 + \operatorname{erf}\left(\frac{\ln(x) + 0.005 y}{0.3\sqrt{2y}}\right)\right)`,
          options: { color: '#2d70b3', heightColor: 'viridis' },
        },
      ],
    },
    {
      label: '2 つの資産を x : 1 − x で持つときのばらつき（青）と見込みの利回り（灰色）— 相関 ρ が −1 に近いほど、混ぜるとばらつきが大きく下がり（−1 で 0 まで）、ρ を上げるほど下がり方が浅い',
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
      label: 'コブ・ダグラス型の生産関数 z = x^0.3·y^0.7 — 両方を 2 倍にすると z もちょうど 2 倍（規模に対して収穫一定）。色の段の境目（同じ量を作れる組の線）は双曲線に似た形',
      flat: true,
      view: { dims: 3, half: 4, xy: [0, 4, 0, 4] },
      items: [{ latex: String.raw`z = x^{0.3} y^{0.7}`, options: { color: '#388c46', heightColor: 'viridis', bands: 8 } }],
    },
    // ---- 生物 ----
    {
      label: 'ロジスティック方程式 y′ = ay(1 − y/K) — 初めの値 0.2・1・3 の解は、どれも収容力 K へ向かう（K より上からは下りてくる）。灰色は 0.2 から出る解の式',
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
      label: 'ロジスティック曲線 10/(1 + 9e^{−x}) — 初めは指数関数のように増え、y = 5 の所（x = ln 9）で増え方がいちばん速く、その後は上限 10（灰色）に近づく',
      flat: true,
      view: { dims: 3, half: 6, xy: [-3, 10, -1, 11] },
      items: [
        { latex: String.raw`y = \frac{10}{1 + 9 e^{-x}}`, options: { color: '#388c46' } },
        { latex: String.raw`y=10`, options: { color: '#888888', lineWidth: 1.5 } },
        { latex: String.raw`\left(\ln9,5\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: 'ロジスティック写像 xₙ₊₁ = r xₙ(1 − xₙ) の数列（世代ごとの個体数のモデル）— r = 2.8 では 1 つの値に落ち着き、3.2 で 2 つ、3.5 で 4 つを交互に、3.9 では不規則に跳ぶ',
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
      label: 'SIR モデルの相平面の軌道（R₀ = 2.5。x が未感染の割合、y が感染者の割合）— 感染者は x = 1/2.5 で最も多く（点）、流行が終わっても x は 0 にならず約 0.11 で止まる',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.05, 1.05, -0.1, 0.4] },
      items: [
        { latex: String.raw`y = 1 - x + \frac{1}{2.5}\ln(x)`, options: { color: '#c74440' } },
        { latex: String.raw`\left(0.4,0.6+0.4\ln0.4\right)`, options: { color: '#000000' } },
      ],
    },
    {
      label: 'フィッツヒュー・南雲モデルのヌルクライン — 3 次曲線 y = x − x³/3 + 0.5（青）と直線 y = 1.25x + 0.8（緑）が交わる 1 点（点）が平衡点',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: String.raw`\begin{cases} y = x - \frac{x^3}{3} + 0.5 \\ y = 1.25 x + 0.8 \end{cases}`, options: { color: '#000000' } },
        { latex: String.raw`y=x-\frac{x^3}{3}+0.5`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=1.25x+0.8`, options: { color: '#388c46' } },
      ],
    },
    {
      label: 'ひまわりの種の並び — フェルマーの螺旋 r = √θ（灰色。内側だけ）の上で、θ を黄金角 2.39996… ずつ進めた点を取ると、右回りと左回りの螺旋の列が何本も見える',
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
      label: '周波数変調（FM）の波 sin(10x + 3 sin 2x) — 振幅は変わらず、波の詰まり方だけが周期 π でゆっくり変わる（音の合成に使う）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -1.5, 1.5] },
      items: [{ latex: String.raw`y = \sin(10x + 3\sin(2x))`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'ディリクレ核 sin((N + ½)x)/sin(x/2)（cos kx を k = −N〜N で足したもの）— N を増やすと x = 0 の山は高さ 2N + 1 に伸びて細くなるが、まわりの揺れは小さくならない',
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
      label: '楕円曲線 y² = x³ + 7（電子署名に使う曲線と同じ式を、実数の平面で描いたもの）— x 軸について上下対称な 1 本の線で、閉じた輪の部分は無い',
      flat: true,
      view: { dims: 3, half: 6 },
      items: [{ latex: String.raw`y^2 - x^3 - 7 = 0`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'エドワーズ曲線 x² + y² = 1 − 30x²y²（電子署名の計算に使う形）— 単位円（灰色）を 4 つの斜めの向きから押しへこませた、星のような閉じた線',
      flat: true,
      view: { dims: 3, half: 1.3 },
      items: [
        { latex: String.raw`x^2 + y^2 = 1 - 30 x^2 y^2`, options: { color: '#c74440' } },
        { latex: String.raw`x^2+y^2=1`, options: { color: '#888888', lineWidth: 1.5 } },
      ],
    },
    ...FV17B_APPLIED,
  ],
}
