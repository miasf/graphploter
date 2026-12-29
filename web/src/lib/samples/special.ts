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
      label: '誤差関数と相補誤差関数の積',
      view: { dims: 3, half: 2.5, xy: [-3, 3, -3, 3] },
      items: [{ latex: String.raw`z = \operatorname{erf}(x)\operatorname{erfc}(y)`, options: { color: '#2d70b3', heightColor: 'signed' } }],
    },
    {
      label: 'クロソイド曲線（フレネル積分）',
      view: { dims: 3, half: 1 },
      items: [
        {
          latex: String.raw`(\operatorname{FresnelC}(t), \operatorname{FresnelS}(t), 0.1 t)`,
          options: { color: '#c74440', lineWidth: 3, ranges: { t: ['-8', '8'] } },
        },
      ],
    },
    {
      label: 'ベッセル関数 J₀ と Y₁ を合わせた同心円状の波',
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
      label: '球面調和関数 Y₃² の絶対値（回転体）',
      view: { dims: 3, half: 0.5 },
      items: [{ latex: String.raw`r = \left| Y_3^2(\phi, \theta) \right|`, options: { color: '#6042a6' } }],
    },
    {
      label: '水素原子の 3d 軌道の等値面（3z² − r²）',
      view: { dims: 3, half: 35 },
      items: [{ latex: String.raw`(3z^2 - (x^2+y^2+z^2)) e^{-\sqrt{x^2+y^2+z^2}/3} = 0.05`, options: { color: '#fa7e19' } }],
    },

    // ---- 直交多項式 ----
    {
      label: 'エルミート関数（調和振動子の固有関数）',
      flat: true,
      view: { dims: 3, half: 14, xy: [-6, 6, -14, 14] },
      items: [{ latex: String.raw`y = H_4(x) e^{-x^2 / 2}`, options: { color: '#c74440' } }],
    },
    {
      label: 'チェビシェフ多項式 T₇',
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
      label: 'ルジャンドル多項式 P₅',
      flat: true,
      view: { dims: 3, half: 1.3 },
      items: [{ latex: String.raw`y = \frac{1}{8}(63x^5 - 70x^3 + 15x)`, options: { color: '#388c46' } }],
    },
    {
      label: 'ラゲール多項式 L₃ と指数関数の積',
      flat: true,
      view: { dims: 3, half: 2, xy: [-1, 16, -2, 2] },
      items: [{ latex: String.raw`y = \frac{1}{6}(6 - 18x + 9x^2 - x^3)e^{-x/2}`, options: { color: '#6042a6' } }],
    },

    // ---- 楕円関数・楕円積分・超幾何関数 ----
    {
      label: 'ヤコビの楕円関数 sn と cn の積',
      view: { dims: 3, half: 3, xy: [-8, 8, -8, 8] },
      items: [{ latex: String.raw`z = \operatorname{sn}(x, 0.7) \operatorname{cn}(y, 0.7)`, options: { color: '#2d70b3', heightColor: 'signed' } }],
    },
    {
      label: '超幾何関数 ₂F₁(½, ½; 1; x)',
      flat: true,
      view: { dims: 3, half: 2, xy: [-3, 1.5, -0.5, 3] },
      items: [{ latex: String.raw`y = {}_2F_1\left(\frac{1}{2}, \frac{1}{2}; 1; x\right)`, options: { color: '#c74440' } }],
    },
    {
      // 2 行目は足した行（同じ級数を超幾何関数で閉じた形）
      label: '完全楕円積分 K の級数の部分和（11 項）',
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
      label: 'ベータ関数（ガンマ関数による表示）',
      view: { dims: 3, half: 4, xy: [0.05, 4, 0.05, 4] },
      items: [{ latex: String.raw`z = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)}`, options: { color: '#fa7e19' } }],
    },
    {
      label: 'ディガンマ関数（ガンマ関数の対数微分）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [{ latex: String.raw`y = \frac{\Gamma'(x)}{\Gamma(x)}`, options: { color: '#2d70b3' } }],
    },

    // ---- 複素数の特殊関数 ----
    {
      label: 'ランベルトの W 関数（主枝の実部）',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = \operatorname{Re}\left(W(x + iy)\right)`, options: { color: '#388c46' } }],
    },
    {
      label: '二重対数関数 Li₂ の虚部と分岐切断',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = \operatorname{Im}\left(\operatorname{Li}_2(x + iy)\right)`, options: { color: '#6042a6' } }],
    },

    // ---- 板の振動・波 ----
    {
      label: 'クラドニ図形（正方形板の節線の近似）',
      flat: true,
      view: { dims: 3, half: 1 },
      items: [{ latex: String.raw`\cos(3\pi x)\cos(5\pi y) - \cos(5\pi x)\cos(3\pi y) = 0`, options: { color: '#2d70b3' } }],
    },
    {
      label: 'KdV 方程式の 2 ソリトン解（追い越しと位相のずれ）',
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
      label: 'プランク分布 x³/(eˣ − 1) とウィーンの変位則',
      flat: true,
      view: { dims: 3, half: 1, xy: [-1, 12, -0.3, 1.6] },
      items: [{ latex: String.raw`y = \frac{x^3}{e^x - 1}`, options: { color: '#c74440' } }],
    },
    {
      label: 'フェルミ–ディラック分布と温度',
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
      label: 'ボース–アインシュタイン分布と発散',
      flat: true,
      view: { dims: 3, half: 3, xy: [-2, 6, -3, 3] },
      items: [{ latex: String.raw`y = \frac{1}{e^{x - 1} - 1}`, options: { color: '#388c46' } }],
    },
    {
      label: 'ルジャンドル多項式の母関数',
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
