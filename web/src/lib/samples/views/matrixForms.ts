// 微分形式の応用のサンプル（文書 39 の WF7）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 接する面の作れない平面の場・面積を変えない流れ・穴で決まる周期・三角形の網の上の外微分（行列の行だけ）。どれも ▶ かつかんで動く
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const PURPLE = '#6042a6'
const BLACK = '#222222'
const GRAY = '#8a8f98'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })
const hidden = { visible: false }

/** 平面 dz = x dy の板 1 枚（中心は x 軸の上の (c, 0, 0)） */
const plate = (c: number) => ({
  latex: R`\left(${c}+u,v,${c}v\right)\left\{-0.35\le u\le0.35,-0.35\le v\le0.35\right\}`,
  options: { color: GRAY, opacity: 0.45 },
})

/** 図を、ほかの行の式で描いてあるサンプルの行（文書 39 の WF5 の図を重ねない） */
const DRAWN = { view: { formpic: 'none' } }

export const SAMPLES: ViewSamples = {
  積分定理: [
    {
      label: 'ぴったり沿って一周したのに、元の高さに戻らない — 赤い板の傾きに合わせて歩く。s を ▶ で 1 周させると、足もとが円の面積の分だけ上がっている',
      play: 's',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 's=4', param: 's', options: slider(0, 6.28, 0.02) },
        { latex: 'a=1.2', param: 'a', options: slider(0.3, 1.6, 0.05) },
        { latex: R`\alpha=dz-x\,dy`, options: hidden },
        { latex: R`\alpha\wedge d\alpha=0` },
        { latex: R`H\left(t\right)=a^2\left(\frac{t}{2}+\frac{\sin2t}{4}\right)`, options: hidden },
        { latex: R`\left(a\cos t,a\sin t,H\left(t\right)\right)\left\{0\le t\le s\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: R`\left(a\cos t,a\sin t,0\right)\left\{0\le t\le2\pi\right\}`, options: { color: GRAY, lineWidth: 2 } },
        { latex: R`\left(a\cos s+u,a\sin s+v,H\left(s\right)+av\cos s\right)\left\{-0.4\le u\le0.4,-0.4\le v\le0.4\right\}`, options: { color: RED, opacity: 0.75 } },
        { latex: R`\left(a\cos s,a\sin s,t\right)\left\{0\le t\le H\left(s\right)\right\}`, options: { color: ORANGE, lineWidth: 3 } },
        plate(-2.4),
        plate(-1.6),
        plate(-0.8),
        plate(0),
        plate(0.8),
        plate(1.6),
        plate(2.4),
      ],
    },
    {
      label: '渦に巻かれても、面積は変わらない — 青い四角が s の ▶ で赤いらせんに伸びる。k を 0 より大きくすると流れが縮み、等式が「偽」に変わる',
      flat: true,
      play: 's',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 's=1', param: 's', options: slider(0, 2, 0.02) },
        { latex: 'k=0', param: 'k', options: slider(0, 0.5, 0.05) },
        {
          latex: R`F\left(x,y\right)=\left(e^{-ks}\left(x\cos\left(s\left(x^2+y^2\right)\right)-y\sin\left(s\left(x^2+y^2\right)\right)\right),e^{-ks}\left(x\sin\left(s\left(x^2+y^2\right)\right)+y\cos\left(s\left(x^2+y^2\right)\right)\right)\right)`,
          options: hidden,
        },
        { latex: R`F^{\ast}\left(dx\wedge dy\right)=dx\wedge dy` },
        { latex: R`F^{\ast}\left(dx\wedge dy\right)`, options: DRAWN },
        { latex: R`\left(u,v\right)\left\{0.6\le u\le2,-0.5\le v\le0.5\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`\left(e^{-ks}\left(u\cos\left(s\left(u^2+v^2\right)\right)-v\sin\left(s\left(u^2+v^2\right)\right)\right),e^{-ks}\left(u\sin\left(s\left(u^2+v^2\right)\right)+v\cos\left(s\left(u^2+v^2\right)\right)\right)\right)\left\{0.6\le u\le2,-0.5\le v\le0.5\right\}`, options: { color: RED, opacity: 0.6 } },
      ],
    },
    {
      label: '輪が何を囲んだか、数だけで当てる — 緑の輪の中心をつかんで動かす。黒い穴を囲めば 1、紫の穴なら 2、両方で 3、どちらも外なら 0',
      flat: true,
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 'a=-1', param: 'a', options: slider(-2.5, 2.5, 0.1) },
        { latex: 'b=0.3', param: 'b', options: slider(-1.5, 1.5, 0.1) },
        { latex: 'c=0.8', param: 'c', options: slider(0.3, 2, 0.1) },
        { latex: R`\omega=\frac{\left(x+1\right)dy-y\,dx}{\left(x+1\right)^2+y^2}+\frac{2\left(\left(x-1\right)dy-y\,dx\right)}{\left(x-1\right)^2+y^2}`, options: hidden },
        { latex: R`d\omega=0` },
        { latex: R`\gamma\left(t\right)=\left(a+c\cos t,b+c\sin t\right)`, options: { color: GREEN, lineWidth: 4 } },
        { latex: R`\frac{1}{2\pi}\int_{\gamma}\omega` },
        { latex: R`\left(-1,0\right)`, options: { color: BLACK } },
        { latex: R`\left(1,0\right)`, options: { color: PURPLE } },
        { latex: R`\left(a,b\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '一周して 0 にならない段差は、どんな坂にも作れない — 青い三角を a・b で傾けても、一周の合計はいつも 0。k で赤い道に段差を足すと、道が閉じなくなる',
      view: { dims: 3, half: 2.4 },
      items: [
        { latex: 'a=0.8', param: 'a', options: slider(-1.5, 1.5, 0.1) },
        { latex: 'b=1.2', param: 'b', options: slider(-1.5, 1.5, 0.1) },
        { latex: 'k=0.6', param: 'k', options: slider(0, 1, 0.1) },
        { latex: R`d_0=\begin{pmatrix}-1&1&0&0\\-1&0&1&0\\0&-1&1&0\\0&-1&0&1\\0&0&-1&1\end{pmatrix}`, options: hidden },
        { latex: R`d_1=\begin{pmatrix}1&-1&1&0&0\\0&0&1&-1&1\end{pmatrix}`, options: hidden },
        { latex: R`d_1d_0=O` },
        { latex: R`f=\begin{pmatrix}0\\a\\b\\1\end{pmatrix}`, options: hidden },
        { latex: R`g=d_0f+k\begin{pmatrix}0\\0\\1\\0\\0\end{pmatrix}`, options: hidden },
        { latex: R`d_1g=O` },
        { latex: R`\left(-1+2u,-1+2v,au+bv\right)\left\{0\le u\le1,0\le v\le1-u\right\}`, options: { color: BLUE, opacity: 0.6 } },
        { latex: R`\left(1-2u,1-2v,1+\left(b-1\right)u+\left(a-1\right)v\right)\left\{0\le u\le1,0\le v\le1-u\right\}`, options: { color: GREEN, opacity: 0.6 } },
        { latex: R`\left(-1+2t,-1,at\right)\left\{0\le t\le1\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: R`\left(1-2t,-1+2t,a+\left(b-a+k\right)t\right)\left\{0\le t\le1\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: R`\left(-1,1-2t,\left(b+k\right)-bt\right)\left\{0\le t\le1\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: R`\left(-1,-1,0\right)`, options: { color: BLACK } },
        { latex: R`\left(-1,-1,k\right)`, options: { color: BLACK } },
      ],
    },
  ],
}
