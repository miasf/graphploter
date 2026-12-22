// 欄「対称性と群」（文書 23 の ST13。大分類「幾何と位相」）: 群が働いて形を変えない様子を、鏡の線の格子・回転で重なる曲線・
// 対称な多項式の曲面で見せる。モジュラー群の基本領域、トーラスの上の無理数の傾きの線、SL(2, ℝ) の切り口も。
// 題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV16C_SYMMETRY } from './fv16c.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const GROUP: SampleGroup = {
  field: '幾何と位相',
  title: '対称性と群',
  samples: [
    // ---- 平面の鏡と回転 ----
    {
      label: '正三角形の格子 sin 2πx · sin π(x + √3y) · sin π(x − √3y) = 0 — 60° ずつ向きの違う 3 組の鏡の線（A₂ のワイル群）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [{ latex: String.raw`\sin(2\pi x)\sin\left(\pi(x+\sqrt{3}y)\right)\sin\left(\pi(x-\sqrt{3}y)\right) = 0`, options: { color: '#388c46' } }],
    },
    {
      label: '正三角形の格子に横の線 sin 2πy を掛ける — 縦・横・±30° の 4 方向の線で、三角形が細かく割れる',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`\sin(2\pi x)\sin\left(\pi(x+\sqrt{3}y)\right)\sin\left(\pi(x-\sqrt{3}y)\right)\sin(2\pi y) = 0`, options: { color: '#6042a6' } },
      ],
    },
    {
      label: '6 回の対称をもつ曲線 r = 1 + cos(6θ)/4 — 60° 回しても、6 本の鏡で折り返しても重なる（二面体群 D₆）',
      flat: true,
      view: { dims: 3, half: 1.5 },
      items: [{ latex: String.raw`r = 1 + 0.25 \cos(6\theta)`, options: { color: '#c74440' } }],
    },
    {
      label: 'モジュラー群の基本領域 |z| ≥ 1, |x| ≤ 1/2, y > 0 — z ↦ z + 1 と z ↦ −1/z で写した写しが上半平面を隙間なく埋める（下の縁は単位円の弧）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.6, xy: [-1.6, 1.6, -0.4, 2.6] },
      items: [
        { latex: String.raw`\begin{cases} x^2 + y^2 \ge 1 \\ -\frac{1}{2} \le x \le \frac{1}{2} \\ y > 0 \end{cases}`, options: { color: '#fa7e19' } },
        { latex: 'x^2+y^2=1', options: { color: '#9a9aa2', lineWidth: 1.5 } },
      ],
    },

    // ---- 立体の対称 ----
    {
      label: 'T₄(x) + T₄(y) + T₄(z) = 0（チェビシェフ多項式）— 立方体と同じ 48 通りの対称をもつ穴あきの箱',
      view: { dims: 3, half: 1.3 },
      items: [{ latex: String.raw`T_4(x) + T_4(y) + T_4(z) = 0`, options: { color: '#2d70b3' } }],
    },
    {
      label: '正二十面体の対称をもつ 6 次曲面 (φ²x² − y²)(φ²y² − z²)(φ²z² − x²) = 0.05（φ は黄金比）— 原点を通る 6 枚の平面がわずかに離れる',
      view: { dims: 3, half: 2 },
      items: [
        {
          latex: String.raw`\left(\left(\frac{1+\sqrt{5}}{2}\right)^2 x^2 - y^2\right)\left(\left(\frac{1+\sqrt{5}}{2}\right)^2 y^2 - z^2\right)\left(\left(\frac{1+\sqrt{5}}{2}\right)^2 z^2 - x^2\right) = 0.05`,
          options: { color: '#1a9ea0' },
        },
      ],
    },

    // ---- 連続な群 ----
    {
      label: 'SL(2, ℝ) を c = 1 で切る — 行列 (a b; 1 d) の行列式が 1 の所は、x = a, y = b, z = d として鞍の面 xz − y = 1',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`x z - y = 1`, options: { color: '#b5651d' } }],
    },
    {
      label: 'トーラスの上の傾き √2 の線 — 傾きが無理数なので閉じずに巻き続け、面をむらなく埋めていく（t の終わり T を ▶）',
      openFolder: true,
      play: 'T',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 'T=40', param: 'T', options: slider(1, 150) },
        {
          latex: String.raw`\left( (2+\cos t)\cos(\sqrt{2}t), (2+\cos t)\sin(\sqrt{2}t), \sin t \right)`,
          options: { color: '#c74440', lineWidth: 2, ranges: { t: ['0', 'T'] } },
        },
        {
          latex: String.raw`\left((2+\cos u)\cos v,(2+\cos u)\sin v,\sin u\right)`,
          options: { color: '#9a9aa2', opacity: 0.25, ranges: { u: ['0', String.raw`2\pi`], v: ['0', String.raw`2\pi`] } },
        },
      ],
    },
    ...FV16C_SYMMETRY,
  ],
}
