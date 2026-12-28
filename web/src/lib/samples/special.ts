// 欄「特殊関数と直交多項式」（文書 23 の ST15。大分類「複素解析とフラクタル」）: 誤差関数・フレネル積分・ベッセル関数・球面調和関数・
// 楕円関数と楕円積分・超幾何関数・ガンマとベータ・ディガンマ・ランベルトの W・多重対数、直交多項式（エルミート・チェビシェフ・
// ルジャンドル・ラゲール）、板の節線・ソリトン・統計力学の分布の形。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17A_SPECIAL } from './fv17a.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const GRAY = '#888888'

export const GROUP: SampleGroup = {
  field: '複素解析とフラクタル',
  title: '特殊関数と直交多項式',
  samples: [
    // ---- 誤差関数・フレネル積分・ベッセル関数 ----
    {
      label: 'erf x · erfc y の面 — x の向きには −1 から 1 へ、y の向きには 2 から 0 へ、なめらかな段が 2 つ掛け合わさる',
      view: { dims: 3, half: 2.5, xy: [-3, 3, -3, 3] },
      items: [{ latex: String.raw`z = \operatorname{erf}(x)\operatorname{erfc}(y)`, options: { color: '#2d70b3', heightColor: 'signed' } }],
    },
    {
      label: 'クロソイド (C(t), S(t)) を高さ 0.1t で持ち上げた曲線 — 曲率が t に比例して増え、両端は (±½, ±½) のまわりを巻きながら近づく',
      view: { dims: 3, half: 1 },
      items: [
        {
          latex: String.raw`(\operatorname{FresnelC}(t), \operatorname{FresnelS}(t), 0.1 t)`,
          options: { color: '#c74440', lineWidth: 3, ranges: { t: ['-8', '8'] } },
        },
      ],
    },
    {
      label: 'ベッセル関数を混ぜた同心の波 J₀(r) − ½Y₁(r + ½) — 中心で盛り上がり、外へ行くほど振れ幅が 1/√r で小さくなる',
      view: { dims: 3, half: 2, xy: [-12, 12, -12, 12] },
      items: [
        {
          latex: String.raw`z = J_0\left(\sqrt{x^2 + y^2}\right) - 0.5 Y_1\left(\sqrt{x^2 + y^2} + 0.5\right)`,
          options: { color: '#1a9ea0', heightColor: 'signed' },
        },
      ],
    },

    // ---- 球面調和関数と原子の軌道 ----
    {
      label: '|Y₃²| を半径にした面 — 大きさだけを取ると φ による回り方が消え、z 軸のまわりの回転体（上下 2 つの輪）になる',
      view: { dims: 3, half: 0.5 },
      items: [{ latex: String.raw`r = \left| Y_3^2(\phi, \theta) \right|`, options: { color: '#6042a6' } }],
    },
    {
      label: '水素原子の 3d_{z²} の形 (3z² − r²)e^{−r/3} = 0.05 — 値が正の側の等値面は、z 軸に沿った上下 2 つの細長い房（節の円錐 3z² = r² の内側。腰の輪の側は負の値）',
      view: { dims: 3, half: 35 },
      items: [{ latex: String.raw`(3z^2 - (x^2+y^2+z^2)) e^{-\sqrt{x^2+y^2+z^2}/3} = 0.05`, options: { color: '#fa7e19' } }],
    },

    // ---- 直交多項式 ----
    {
      label: 'エルミート関数 H₄(x)e^{−x²/2} — 零点が 4 つの振動を、ガウスの包みが外側で 0 に押さえる（調和振動子の 4 番目の励起状態）',
      flat: true,
      view: { dims: 3, half: 14, xy: [-6, 6, -14, 14] },
      items: [{ latex: String.raw`y = H_4(x) e^{-x^2 / 2}`, options: { color: '#c74440' } }],
    },
    {
      label: 'チェビシェフ多項式 T₇ — [−1, 1] では零点が 7 つ、±1（灰色）に 8 回同じ振れ幅で触れ、その外では急に伸びる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: String.raw`y = T_7(x)`, options: { color: '#2d70b3' } },
        { latex: 'y=1', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: 'y=-1', options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      label: 'ルジャンドル多項式 P₅ = (63x⁵ − 70x³ + 15x)/8 — [−1, 1] に零点が 5 つ、端では P₅(±1) = ±1',
      flat: true,
      view: { dims: 3, half: 1.3 },
      items: [{ latex: String.raw`y = \frac{1}{8}(63x^5 - 70x^3 + 15x)`, options: { color: '#388c46' } }],
    },
    {
      label: 'ラゲール多項式 L₃ に e^{−x/2} を掛けた関数 — x > 0 に零点が 3 つ（約 0.42・2.29・6.29）あり、その後ゆっくり 0 へ',
      flat: true,
      view: { dims: 3, half: 2, xy: [-1, 16, -2, 2] },
      items: [{ latex: String.raw`y = \frac{1}{6}(6 - 18x + 9x^2 - x^3)e^{-x/2}`, options: { color: '#6042a6' } }],
    },

    // ---- 楕円関数・楕円積分・超幾何関数 ----
    {
      label: 'ヤコビの楕円関数の積 sn(x, 0.7)·cn(y, 0.7) — sin x cos y に似た、縦横に周期的な山と谷の並び',
      view: { dims: 3, half: 3, xy: [-8, 8, -8, 8] },
      items: [{ latex: String.raw`z = \operatorname{sn}(x, 0.7) \operatorname{cn}(y, 0.7)`, options: { color: '#2d70b3', heightColor: 'signed' } }],
    },
    {
      label: '超幾何関数 ₂F₁(½, ½; 1; x) — x = 0 で 1、x → 1 で対数のようにゆっくり無限大へ（x < 1 の所だけ）',
      flat: true,
      view: { dims: 3, half: 2, xy: [-3, 1.5, -0.5, 3] },
      items: [{ latex: String.raw`y = {}_2F_1\left(\frac{1}{2}, \frac{1}{2}; 1; x\right)`, options: { color: '#c74440' } }],
    },
    {
      // 2 行目は足した行（同じ級数を超幾何関数で閉じた形）
      label: '完全楕円積分 K の級数を 11 項で止めたもの — |x| < 0.9 ほどでは本当の値（灰色。(π/2)₂F₁(½, ½; 1; x²)）と重なるが、本当の値が無限大になる x = ±1 では有限のまま',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-1.3, 1.3, 0, 4] },
      items: [
        {
          latex: String.raw`y = \frac{\pi}{2}\sum_{n=0}^{10} \left(\frac{(2n)!}{2^{2n}(n!)^2}\right)^2 x^{2n}`,
          options: { color: '#c74440', lineWidth: 3 },
        },
        { latex: String.raw`y=\frac{\pi}{2}{}_2F_1\left(\frac{1}{2},\frac{1}{2};1;x^2\right)`, options: { color: GRAY, lineWidth: 2 } },
      ],
    },

    // ---- ガンマ・ベータ・ディガンマ ----
    {
      label: 'ベータ関数 B(x, y) = Γ(x)Γ(y)/Γ(x + y) — 正の所では軸に近づくと無限大、x と y を入れ替えても同じ（y = x の面で鏡映し）',
      view: { dims: 3, half: 4, xy: [0.05, 4, 0.05, 4] },
      items: [{ latex: String.raw`z = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)}`, options: { color: '#fa7e19' } }],
    },
    {
      label: 'ディガンマ関数 ψ = Γ′/Γ — 0, −1, −2, … に極があり、極の間に零点が 1 つずつ（正の零点は Γ の最小の所 x ≈ 1.46）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`y = \frac{\Gamma'(x)}{\Gamma(x)}`, options: { color: '#2d70b3' } }],
    },

    // ---- 複素数の特殊関数 ----
    {
      label: 'ランベルトの W 関数（主枝）の実部 Re W(x + iy) — 負の実軸の −1/e より左が枝の切れ目。実部は続くが面に折れ目ができる（虚部は跳ぶ）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = \operatorname{Re}\left(W(x + iy)\right)`, options: { color: '#388c46' } }],
    },
    {
      label: '二重対数 Li₂(x + iy) の虚部 — 実軸の 1 より右に枝の切れ目があり、上下で値が ±π ln x ずつ食い違う',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = \operatorname{Im}\left(\operatorname{Li}_2(x + iy)\right)`, options: { color: '#6042a6' } }],
    },

    // ---- 板の振動・波 ----
    {
      label: '正方形の板の節線（クラドニ図形）— 振動の型 (3, 5) と (5, 3) の差が 0 になる線。対角線 y = x も必ず節線になる',
      flat: true,
      view: { dims: 3, half: 1 },
      items: [{ latex: String.raw`\cos(3\pi x)\cos(5\pi y) - \cos(5\pi x)\cos(3\pi y) = 0`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'KdV 方程式の 2 つのソリトン（t を ▶）— 高く速い波が低い波に追いつき、重なった後も形を保って抜ける（抜けた後、高い波は少し前へ、低い波は少し後ろへずれる）',
      play: 't',
      openFolder: true,
      view: { dims: 3, half: 2.5, xy: [-12, 12, -2, 2] },
      items: [
        { latex: 't=-0.4', param: 't', options: slider(-0.4, 0.4, 0.01) },
        {
          latex: String.raw`z = 2 \frac{3 + 4\cosh(2x - 8t) + \cosh(4x - 64t)}{\left(3\cosh(x - 28t) + \cosh(3x - 36t)\right)^2}`,
          options: { color: '#1a9ea0' },
        },
      ],
    },

    // ---- 統計力学の分布の形 ----
    {
      label: 'プランクの放射の形 x³/(eˣ − 1) — 山は x ≈ 2.82（ウィーンの変位則）、遠くでは eˣ に負けて 0 へ',
      flat: true,
      view: { dims: 3, half: 1, xy: [-1, 12, -0.3, 1.6] },
      items: [{ latex: String.raw`y = \frac{x^3}{e^x - 1}`, options: { color: '#c74440' } }],
    },
    {
      label: 'フェルミ・ディラック分布 1/(e^{(x − 1)/T} + 1) — 温度 T を 0 に近づけると x = 1 での段に、上げるとなだらかに（どの T でも x = 1 で ½）',
      flat: true,
      openFolder: true,
      play: 'T',
      view: { dims: 3, half: 1, xy: [-1, 3, -0.3, 1.3] },
      items: [
        { latex: 'T=0.2', param: 'T', options: slider(0.02, 1, 0.02) },
        { latex: String.raw`y = \frac{1}{e^{(x - 1)/T} + 1}`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: 'ボース・アインシュタイン分布 1/(e^{x − 1} − 1) — x = 1 に近づくと無限大（x < 1 の側は負の値の枝）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-2, 6, -3, 3] },
      items: [{ latex: String.raw`y = \frac{1}{e^{x - 1} - 1}`, options: { color: '#388c46' } }],
    },
    {
      label: 'ルジャンドル多項式を母関数から — 1/√(1 − 2xt + t²) を t で展開した tⁿ の係数が Pₙ(x)。n を動かしても、いつも (1, 1) を通り、[−1, 1] では −1 と 1 の間に収まる',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.5, xy: [-1.6, 1.6, -1.6, 1.6] },
      items: [
        { latex: 'n=4', param: 'n', options: slider(0, 8, 1) },
        { latex: String.raw`y=\left[t^n\right]\frac{1}{\sqrt{1-2xt+t^2}}`, options: { color: '#2d70b3', lineWidth: 3 } },
        { latex: String.raw`\left(1,1\right)`, options: { color: '#c74440', lineWidth: 5 } },
      ],
    },
    ...FV17A_SPECIAL,
  ],
}
