// 微分形式のサンプル（文書 39 の WF0〜WF4）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 引き戻しで出る面積の倍率・ベクトルを入れた値・自分で決めた演算・流れに沿った変化・計量で変わる勾配・星・縁の片ごとの寄与（円環・4 次元の箱・同じ縁の 2 枚の面）を、1 つずつ。どれも点をつかむかスライダーで動く
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const BLACK = '#222222'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

/** 図を、ほかの行の式で描いてあるサンプルの行（文書 39 の WF5 の図を重ねない） */
const DRAWN = { view: { formpic: 'none' } }

export const SAMPLES: ViewSamples = {
  積分定理: [
    {
      label: '微分形式の引き戻し（面積の拡大率）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-4.5, 6.5, -2.2, 5.2] },
      items: [
        { latex: 'a=1.2', param: 'a', options: slider(-2, 2, 0.1) },
        { latex: 'b=0.6', param: 'b', options: slider(0, 1.4, 0.1) },
        { latex: 'h=0.5', param: 'h', options: slider(0.1, 1, 0.05) },
        { latex: R`F\left(x,y\right)=\left(x^2-y^2,2xy\right)`, options: { visible: false } },
        { latex: R`F^{\ast}\left(dx\wedge dy\right)=4\left(x^2+y^2\right)\,dx\wedge dy` },
        { latex: R`\left(F^{\ast}\left(dx\wedge dy\right)\right)_{\left(a,b\right)}\left(\left(h,0\right),\left(0,h\right)\right)`, options: DRAWN },
        { latex: R`\left(a+hu,b+hv\right)\left\{0\le u\le1,0\le v\le1\right\}`, options: { color: BLUE, opacity: 0.6 } },
        { latex: R`\left(\left(a+hu\right)^2-\left(b+hv\right)^2,2\left(a+hu\right)\left(b+hv\right)\right)\left\{0\le u\le1,0\le v\le1\right\}`, options: { color: RED, opacity: 0.6 } },
        { latex: R`\left(a,b\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: '2 次微分形式 dx ∧ dy と符号付き面積',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -2.8, 2.8] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3, 3, 0.1) },
        { latex: 'b=0.5', param: 'b', options: slider(-2.4, 2.4, 0.1) },
        { latex: 'm=0.5', param: 'm', options: slider(-3, 3, 0.1) },
        { latex: 'n=1.5', param: 'n', options: slider(-2.4, 2.4, 0.1) },
        { latex: R`\left(dx\wedge dy\right)\left(\left(a,b\right),\left(m,n\right)\right)`, options: DRAWN },
        { latex: R`\left(dx\wedge dy\right)\left(\left(m,n\right),\left(a,b\right)\right)`, options: DRAWN },
        { latex: R`\left(as+mt,bs+nt\right)\left\{0\le s\le1,0\le t\le1\right\}`, options: { color: PURPLE, opacity: 0.35 } },
        { latex: R`\left(as,bs\right)\left\{0\le s\le1\right\}`, options: { color: RED, lineWidth: 4 } },
        { latex: R`\left(ms,ns\right)\left\{0\le s\le1\right\}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`\left(a,b\right)`, options: { color: RED } },
        { latex: R`\left(m,n\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: 'リー微分と流れによる面積の変化',
      flat: true,
      play: 's',
      view: { dims: 3, half: 4, xy: [-1.6, 5.6, -0.8, 4] },
      items: [
        { latex: 's=0.6', param: 's', options: slider(0, 1.2, 0.02) },
        { latex: 'k=-0.5', param: 'k', options: slider(-1, 1, 0.1) },
        { latex: R`X\left(x,y\right)=\left(x,ky\right)`, options: { color: PURPLE, opacity: 0.45 } },
        { latex: R`F\left(x,y\right)=\left(xe^s,ye^{ks}\right)`, options: { visible: false } },
        { latex: R`\mathcal{L}_X\left(dx\wedge dy\right)` },
        { latex: R`F^{\ast}\left(dx\wedge dy\right)`, options: DRAWN },
        { latex: R`\left(0.4+0.8u,0.4+0.8v\right)\left\{0\le u\le1,0\le v\le1\right\}`, options: { color: BLUE, opacity: 0.6 } },
        { latex: R`\left(\left(0.4+0.8u\right)e^s,\left(0.4+0.8v\right)e^{ks}\right)\left\{0\le u\le1,0\le v\le1\right\}`, options: { color: RED, opacity: 0.6 } },
      ],
    },
    {
      label: 'リーマン計量と勾配（♯ で定まるベクトル）',
      flat: true,
      play: 'b',
      view: { dims: 3, half: 4, xy: [-4.2, 4.2, -2.8, 2.8] },
      items: [
        { latex: 'b=0.5', param: 'b', options: slider(-0.8, 0.8, 0.05) },
        { latex: 'p=1.5', param: 'p', options: slider(-3, 3, 0.1) },
        { latex: 'q=0.8', param: 'q', options: slider(-2, 2, 0.1) },
        { latex: R`f\left(x,y\right)=\frac{x^2}{4}+\frac{y^2}{2}`, options: { visible: false } },
        { latex: R`g=dx^2+2b\,dx\,dy+dy^2`, options: DRAWN },
        { latex: R`V=\left(df\right)^{\sharp}`, options: { color: PURPLE, opacity: 0.4 } },
        { latex: R`\frac{x^2}{4}+\frac{y^2}{2}=\frac{p^2}{4}+\frac{q^2}{2}`, options: { color: BLUE } },
        { latex: R`\left(x-p\right)^2+2b\left(x-p\right)\left(y-q\right)+\left(y-q\right)^2=0.5`, options: { color: GREEN } },
        { latex: R`\left(p+u\frac{\frac{p}{2}-bq}{1-b^2},q+u\frac{q-\frac{bp}{2}}{1-b^2}\right)\left\{0\le u\le1\right\}`, options: { color: RED, lineWidth: 4 } },
        { latex: R`\left(p,q\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: 'ホッジ作用素 ⋆（1 次と 2 次の微分形式）',
      play: 'm',
      view: { dims: 3, half: 2 },
      items: [
        { latex: 'm=0.6', param: 'm', options: slider(0, 6.28, 0.04) },
        { latex: 'h=1.8', param: 'h', options: slider(0.2, 2.4, 0.1) },
        { latex: R`\alpha=0.8h\cos m\,dx+0.8h\sin m\,dy+0.6h\,dz`, options: { visible: false } },
        { latex: R`g=dx^2+dy^2+dz^2`, options: { visible: false } },
        { latex: R`\star\alpha` },
        { latex: R`\left\lVert\alpha\right\rVert` },
        { latex: R`\left(0.8hu\cos m,0.8hu\sin m,0.6hu\right)\left\{0\le u\le1\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: R`\left(\sqrt{\frac{h}{\pi}}u\left(0.6\cos m\cos v-\sin m\sin v\right),\sqrt{\frac{h}{\pi}}u\left(0.6\sin m\cos v+\cos m\sin v\right),-0.8\sqrt{\frac{h}{\pi}}u\cos v\right)\left\{0\le u\le1,0\le v\le2\pi\right\}`, options: { color: BLUE, opacity: 0.6, grid: { enabled: false, x: 1, y: 1, z: 0, u: 24, v: 12, w: 3, width: 1 } } },
      ],
    },
    {
      label: 'ストークスの定理（穴のある円板と 2 本の縁）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0, 1.8, 0.1) },
        { latex: R`\omega=x\,dy`, options: { visible: false } },
        { latex: R`M=\left\{\left(x,y\right)\mid a^2\le x^2+y^2\le4\right\}`, options: { visible: false } },
        { latex: R`\oint_{\partial M}\omega=\int_Md\omega`, options: DRAWN },
        { latex: R`\left(u\cos v,u\sin v\right)\left\{a\le u\le2,0\le v\le2\pi\right\}`, options: { color: BLUE, opacity: 0.35, grid: { enabled: false, x: 1, y: 1, z: 0, u: 1, v: 1, w: 1, width: 1 } } },
        { latex: R`\left(2\cos t,2\sin t\right)`, options: { color: GREEN, lineWidth: 5 } },
        { latex: R`\left(a\cos t,a\sin t\right)`, options: { color: RED, lineWidth: 5 } },
      ],
    },
    {
      label: '一般のストークスの定理（4次元の立方体の境界）',
      flat: false,
      play: 's',
      view: { dims: 3, half: 1.9 },
      items: [
        { latex: 's=0.5', param: 's', options: slider(0, 1, 0.05) },
        { latex: 'c=0.5', param: 'c', options: slider(-1, 2, 0.1) },
        { latex: R`\omega=x_1\,dx_2\wedge dx_3\wedge dx_4+cx_4\,dx_1\wedge dx_2\wedge dx_3`, options: { visible: false } },
        { latex: R`\int_{\partial\left[0,1\right]^4}\omega=\int_{\left[0,1\right]^4}d\omega`, options: DRAWN },
        { latex: R`\partial\left(\partial\left[0,1\right]^4\right)=0` },
        { latex: R`\max\left(\left|x\right|,\left|y\right|,\left|z\right|\right)=0.6+0.8s`, options: { color: RED, opacity: 0.25 } },
        { latex: R`\max\left(\left|x\right|,\left|y\right|,\left|z\right|\right)=1.4`, options: { color: BLUE, opacity: 0.12 } },
        { latex: R`\max\left(\left|x\right|,\left|y\right|,\left|z\right|\right)=0.6`, options: { color: GREEN, opacity: 0.8 } },
      ],
    },
    {
      label: 'ストークスの定理（同じ縁をもつドームと円板）',
      flat: false,
      play: 'h',
      view: { dims: 3, half: 1.8 },
      items: [
        { latex: 'h=1', param: 'h', options: slider(-1.5, 1.5, 0.1) },
        { latex: R`\omega=x\,dy+z^2\,dx`, options: { visible: false } },
        { latex: R`S=\left\{\left(x,y,z\right)\mid z=h\left(1-x^2-y^2\right),x^2+y^2\le1\right\}`, options: { color: BLUE, opacity: 0.5 } },
        { latex: R`T=\left\{\left(x,y,z\right)\mid z=0,x^2+y^2\le1\right\}`, options: { color: GREEN, opacity: 0.5 } },
        { latex: R`\int_{\partial S}\omega=\int_Sd\omega`, options: DRAWN },
        { latex: R`\int_{\partial S}\omega=\int_Td\omega`, options: DRAWN },
        { latex: R`\partial\left(S-T\right)=0` },
        { latex: R`\left(\cos t,\sin t,0\right)`, options: { color: RED, lineWidth: 4 } },
      ],
    },
    {
      label: '複素平面全体のガウス積分（∫_ℂ e^(−a|z|²) dA = π/a）',
      flat: false,
      play: 'a',
      view: { dims: 3, half: 2.4 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0.4, 3, 0.1) },
        { latex: R`z=e^{-a\left(x^2+y^2\right)}`, options: { color: BLUE, opacity: 0.8 } },
        { latex: R`\int_{\mathbb C}e^{-a\left|z\right|^2}\,dA=\frac{\pi}{a}` },
        { latex: R`\int_{\mathbb C}z^2e^{-a\left|z\right|^2}\,dA=0` },
        { latex: R`\int_{\mathbb C^2}e^{-a\left|z\right|^2-a\left|w\right|^2}\,dV=\frac{\pi^2}{a^2}` },
      ],
    },
    {
      label: 'ℂ² の単位球の体積（断面の球と π²/2）',
      flat: false,
      play: 'v',
      view: { dims: 3, half: 1.5 },
      items: [
        { latex: 'v=0.4', param: 'v', options: slider(-1, 1, 0.05) },
        { latex: R`x^2+y^2+z^2=1-v^2`, options: { color: BLUE, opacity: 0.7 } },
        { latex: R`\int_{\left\{\left(z,w\right)\in\mathbb C^2\mid\left|z\right|^2+\left|w\right|^2<1\right\}}dV=\frac{\pi^2}{2}` },
        { latex: R`\int_{-1}^{1}\frac{4\pi}{3}\left(1-t^2\right)^{\frac32}\,dt=\frac{\pi^2}{2}` },
      ],
    },
    {
      label: 'ベクトル場の交換子 [X, Y]（4 本の流れで閉じない四角形）',
      flat: true,
      play: 's',
      view: { dims: 3, half: 1.6, xy: [-0.6, 2, -0.5, 1.6] },
      items: [
        { latex: 's=0.8', param: 's', options: slider(0.1, 1.2, 0.05) },
        { latex: R`X=\partial_x` },
        { latex: R`Y=x\,\partial_y` },
        { latex: R`\left[X,Y\right]=\partial_y` },
        { latex: R`\left(st,0\right)\left\{0\le t\le1\right\}`, options: { color: RED, lineWidth: 4 } },
        { latex: R`\left(s,s^2t\right)\left\{0\le t\le1\right\}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`\left(s-st,s^2\right)\left\{0\le t\le1\right\}`, options: { color: GREEN, lineWidth: 4 } },
        { latex: R`\left(0,s^2t\right)\left\{0\le t\le1\right\}`, options: { color: PURPLE, lineWidth: 2 } },
        { latex: R`\left(0,0\right)`, options: { color: BLACK } },
        { latex: R`\left(0,s^2\right)`, options: { color: PURPLE } },
      ],
    },
  ],
  '関数や集合を渡す定義': [
    {
      label: 'ベクトル場の回転とグリーンの定理',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(-1, 2, 0.1) },
        { latex: R`K\left(P,Q\right)\left(x,y\right)=\frac{\partial Q}{\partial x}-\frac{\partial P}{\partial y}`, options: { visible: false } },
        { latex: R`P\left(x,y\right)=-y`, options: { visible: false } },
        { latex: R`Q\left(x,y\right)=kx`, options: { visible: false } },
        { latex: R`A=P\,dx+Q\,dy`, options: { color: PURPLE, opacity: 0.8 } },
        { latex: R`D=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`K\left(P,Q\right)\left(0,0\right)` },
        { latex: R`\oint_{\partial D}A`, options: { color: GREEN } },
        { latex: R`dA=K\left(P,Q\right)\left(x,y\right)\,dx\wedge dy` },
      ],
    },
  ],
}
