// ベクトル解析のサンプル（文書 36 の RG2）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 積分の範囲に等式をじかに・微分形式・未定乗数・偏微分の文・端 2 つの条件の行を、1 つずつ。どれもスライダーか ▶ で動く
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

export const SAMPLES: ViewSamples = {
  積分定理: [
    {
      label: '渦の場の循環（原点を囲む円と囲まない円）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-4, 4, -2.6, 2.6] },
      items: [
        { latex: 'a=0.3', param: 'a', options: slider(-2.9, 2.9, 0.2) },
        { latex: R`\left(\frac{-y}{x^2+y^2},\frac{x}{x^2+y^2}\right)`, options: { color: PURPLE, opacity: 0.7 } },
        { latex: R`\left(x-a\right)^2+y^2=1`, options: { color: RED } },
        { latex: R`\oint_{\left(x-a\right)^2+y^2=1}\frac{-y\,dx+x\,dy}{x^2+y^2}`, options: { color: GREEN } },
      ],
    },
    {
      label: '微分形式によるグリーンの定理（円板と縁）',
      flat: true,
      play: 'R',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 'R=1.5', param: 'R', options: slider(0.5, 2.2, 0.1) },
        { latex: R`\omega=x\,dy-y\,dx`, options: { color: PURPLE, opacity: 0.7 } },
        { latex: R`D=\left\{\left(x,y\right)\mid x^2+y^2\le R^2\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`d\omega` },
        { latex: R`\oint_{\partial D}\omega`, options: { color: GREEN } },
        { latex: R`\int_{D}d\omega`, options: { color: RED } },
      ],
    },
  ],
  '連立方程式・不等式': [
    {
      label: 'ラグランジュの未定乗数法（楕円上の 1 次関数の極値）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 4, xy: [-4, 4, -2.8, 2.8] },
      items: [
        { latex: 'a=0.7', param: 'a', options: slider(0, 6.2, 0.1) },
        { latex: R`f\left(x,y\right)=x\cos a+y\sin a`, options: { visible: false } },
        { latex: R`g\left(x,y\right)=\frac{x^2}{4}+y^2-1`, options: { visible: false } },
        { latex: R`\nabla f=\lambda\nabla g,\ g\left(x,y\right)=0`, options: { color: BLUE } },
      ],
    },
  ],
  偏微分方程式の解: [
    {
      label: '熱方程式の解の検算（減衰率 k の条件）',
      flat: true,
      play: 's',
      view: { dims: 3, half: 4, xy: [-0.4, 6.7, -1.6, 1.6] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0.5, 2, 0.5) },
        { latex: 's=0', param: 's', options: slider(0, 3, 0.05) },
        { latex: R`u\left(x,t\right)=e^{-kt}\sin x`, options: { visible: false } },
        { latex: R`y=u\left(x,s\right)`, options: { color: RED } },
        { latex: R`u_t=u_{xx}` },
      ],
    },
  ],
  常微分方程式: [
    {
      label: 'スツルム–リウビル型の境界値問題（係数 1 + ax）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 0.7, xy: [-0.15, 1.15, -0.62, 0.15] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(0, 8, 0.2) },
        { latex: R`\left(\left(1+ax\right)u'\right)'=4,\ u\left(0\right)=0,\ u\left(1\right)=0,\ 0\le x\le1`, options: { color: BLUE } },
      ],
    },
  ],
}
