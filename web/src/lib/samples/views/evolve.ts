// 時間発展のサンプル（文書 25 の FV3）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 熱・弦（物理）、広がる生き物（生物）、車の流れ（交通）、壁に当たる波（量子）、自分の熱源を入れる例。1 つ 3 秒以内・題名は自分たちの言葉で。
// 計算する範囲と時間は行に書いてある（どの表示範囲で足しても同じ解になる）
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  '偏微分方程式の解': [
    {
      label: '熱方程式のディリクレ問題（固有関数ごとの減衰）',
      flat: true,
      view: { dims: 3, half: 1.8, xy: [-0.2, 3.4, -0.4, 1.6] },
      items: [
        { latex: String.raw`u_t=u_{xx},u\left(x,0\right)=\sin x+\frac12\sin5x,u\left(0,t\right)=0,u\left(\pi,t\right)=0,0\le t\le2`, options: { color: RED } },
      ],
    },
    {
      label: '固定端をもつ弦の振動（三角形の初期波形）',
      flat: true,
      view: { dims: 3, half: 1.8, xy: [-0.2, 3.4, -1.3, 1.3] },
      items: [
        {
          latex: String.raw`u_{tt}=u_{xx},u\left(x,0\right)=\min\left(x,\frac{\pi-x}{2}\right),u\left(0,t\right)=0,u\left(\pi,t\right)=0,0\le t\le2\pi`,
          options: { color: BLUE },
        },
      ],
    },
    {
      label: 'フィッシャー方程式（増殖と拡散による進行波）',
      flat: true,
      view: { dims: 3, half: 8, xy: [-8, 8, -1, 4] },
      items: [
        { latex: String.raw`u_t=\frac{1}{4}u_{xx}+u\left(3-u\right),u\left(x,0\right)=e^{-x^2},-8\le x\le8,0\le t\le4`, options: { color: GREEN } },
        { latex: String.raw`y=3`, options: { color: GRAY } },
      ],
    },
    {
      label: '交通流の保存則と衝撃波（渋滞の後尾）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -1, 4] },
      items: [
        {
          latex: String.raw`\rho_t+\left(\rho\left(3-\rho\right)\right)_x=0,\rho\left(x,0\right)=0.8+1.6e^{-x^2},-5\le x\le5,0\le t\le3`,
          options: { color: RED },
        },
      ],
    },
    {
      label: 'トンネル効果（シュレーディンガー方程式の波束）',
      flat: true,
      view: { dims: 3, half: 9, xy: [-9, 9, -4, 5] },
      items: [
        {
          latex: String.raw`i\psi_t=-\frac12\psi_{xx}+V\left(x\right)\psi,\psi\left(x,0\right)=2e^{-\frac{\left(x+5\right)^2}{2}+4ix},-12\le x\le12,0\le t\le3`,
          options: { color: PURPLE },
        },
        { latex: String.raw`V\left(x\right)=9\cdot\mathbf{1}_{\left[0,0.5\right]}\left(x\right)`, options: { color: GRAY, visible: false } },
      ],
    },
    {
      label: '熱源のある熱方程式（定常解への収束）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.8, xy: [-0.2, 3.4, -1.6, 1.6] },
      items: [
        { latex: 'a=9', param: 'a', options: slider(-10, 10, 0.5) },
        { latex: String.raw`f\left(x\right)=a\sin3x`, options: { color: GRAY, visible: false } },
        { latex: String.raw`u_t=u_{xx}+f\left(x\right),u\left(x,0\right)=0,u\left(0,t\right)=0,u\left(\pi,t\right)=0,0\le t\le1`, options: { color: RED } },
      ],
    },
  ],
}
