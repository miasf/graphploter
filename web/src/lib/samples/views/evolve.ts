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
      label: '両端を冷やした棒の温度（▶ で時間）— 細かい山 sin 5x は 25 倍の速さで消え、大きな山 sin x だけが残って低くなる',
      flat: true,
      view: { dims: 3, half: 1.8, xy: [-0.2, 3.4, -0.4, 1.6] },
      items: [
        { latex: String.raw`u_t=u_{xx},u\left(x,0\right)=\sin x+\frac12\sin5x,u\left(0,t\right)=0,u\left(\pi,t\right)=0,0\le t\le2`, options: { color: RED } },
      ],
    },
    {
      label: 'つまんで離した弦（▶ で時間）— 三角の山が左右へ分かれて進み、端で裏返って戻り、2π ごとに元の形になる',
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
      label: '増えながら広がる生き物（▶ で時間）— 中は満杯の 1 まで増えて止まり、両側の先端はほぼ一定の速さ（2 に近づく）で進む',
      flat: true,
      view: { dims: 3, half: 30, xy: [-30, 30, -0.2, 1.4] },
      items: [
        { latex: String.raw`u_t=u_{xx}+u\left(1-u\right),u\left(x,0\right)=e^{-x^2},-30\le x\le30,0\le t\le12`, options: { color: GREEN } },
        { latex: String.raw`y=1`, options: { color: GRAY } },
      ],
    },
    {
      label: '車の流れと渋滞（▶ で時間）— 車の濃さ ρ が濃い所ほど遅いので、なだらかな濃い所の後ろ側が切り立って段（渋滞の尻尾）になる',
      flat: true,
      view: { dims: 3, half: 10, xy: [-10, 10, -0.1, 1.1] },
      items: [
        {
          latex: String.raw`\rho_t+\left(\rho\left(1-\rho\right)\right)_x=0,\rho\left(x,0\right)=0.3+0.5e^{-\frac{x^2}{4}},-10\le x\le10,0\le t\le12`,
          options: { color: RED },
        },
      ],
    },
    {
      label: '壁に当たる量子の波（▶ で時間）— 右へ進む波の束が高さ 9 の薄い壁 V で分かれ、一部は跳ね返り、一部は通り抜ける（太い線が見つけやすさ |ψ|²）',
      flat: true,
      view: { dims: 3, half: 15, xy: [-15, 15, -1.2, 1.2] },
      items: [
        {
          latex: String.raw`i\psi_t=-\frac12\psi_{xx}+V\left(x\right)\psi,\psi\left(x,0\right)=e^{-\frac{\left(x+6\right)^2}{4}+4ix},-15\le x\le15,0\le t\le3`,
          options: { color: PURPLE },
        },
        { latex: String.raw`V\left(x\right)=9\cdot\mathbf{1}_{\left[0,0.5\right]}\left(x\right)`, options: { color: GRAY, visible: false } },
      ],
    },
    {
      label: '自分の熱源 f(x) を入れる — f を好きな式に書き換えると、棒の温度が落ち着く形が変わる（今は a sin 3x。a = 9 なら、最後は sin 3x に）',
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
