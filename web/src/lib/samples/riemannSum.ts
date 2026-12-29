// 欄「リーマン和とリーマン積分」（大分類「解析」。2026-12-23 に利用者の依頼で「測度とルベーグ積分」から分けた）: x の側を刻んで足すほうの積分。
// 分割 Δ・代表点 ζ・上の和と下の和・スティルチェス積分・|Δ| → 0 の極限のサンプルは samples/views/ の partition・choice・darboux・riemann・netlimit が足す
import type { SampleGroup } from '../samples'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const GROUP: SampleGroup = {
  field: '解析',
  title: 'リーマン和とリーマン積分',
  samples: [
    {
      label: '中点のリーマン和（1次関数の定積分との一致）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2.5, xy: [-1.5, 2.5, -1.5, 2.5] },
      items: [
        { latex: String.raw`y=x`, options: { color: '#2d70b3' } },
        { latex: String.raw`\Delta=\left[-1,-0.4,0.8,2\right]`, options: { color: '#9a9aa2' } },
        { latex: String.raw`\zeta_k\in\left[x_{k-1},x_k\right]`, options: { color: '#fa7e19', view: { pick: 'middle' } } },
        { latex: String.raw`R\left(x,\Delta,\zeta\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: 'リーマン和の記法（R(f, Δ) と Σ による表示）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.25, xy: [-0.25, 1.25, -0.25, 1.25] },
      items: [
        { latex: String.raw`f\left(x\right)=x^2`, options: { color: '#9a9aa2' } },
        { latex: String.raw`\Delta=\left[0,0.25,0.4,0.7,1\right]`, options: { color: '#9a9aa2' } },
        { latex: String.raw`R\left(f,\Delta\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`\sum_{k=1}^{n}f\left(x_{k-1}\right)\left(x_k-x_{k-1}\right)`, options: { color: '#c74440' } },
        { latex: String.raw`\lim_{\left|\Delta\right|\to0}R\left(f,\Delta\right)`, options: { color: '#388c46', visible: false } },
      ],
    },
    {
      label: '回転放物面の下の体積（水平な円板の和）',
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 1.2 },
      items: [
        { latex: 'm=3', param: 'm', options: slider(1, 14, 1) },
        { latex: String.raw`\left\{\left(x,y,z\right)\mid0\le z\le\frac1m\left\lfloor m\left(1-x^2-y^2\right)\right\rfloor\right\}`, options: { color: BLUE } },
        { latex: String.raw`z=1-x^2-y^2\left\{x^2+y^2\le1\right\}`, options: { color: RED, opacity: 0.35 } },
      ],
    },
    {
      label: '積分関数の増減（y = x を −1 から積分する）',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 1.6, xy: [-1.6, 1.6, -1.2, 1.6] },
      items: [
        { latex: String.raw`b=0.4`, param: 'b', options: slider(-1, 1.5) },
        { latex: String.raw`y=x`, options: { color: '#9a9aa2' } },
        { latex: String.raw`\int_{\left[-1,b\right]}x\,d\lambda`, options: { color: '#c74440' } },
        { latex: String.raw`y=\int_{-1}^{x}s\,ds,-1\le x\le1.5`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left(b,\int_{-1}^{b}s\,ds\right)`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '広義積分の収束と発散（e⁻ˣ と 1/(1 + x)）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 12.5, xy: [-0.6, 12.5, -0.6, 3] },
      items: [
        { latex: String.raw`c=4`, param: 'c', options: slider(0.5, 12) },
        { latex: String.raw`\int_{\left[0,c\right]}e^{-x}\,d\lambda`, options: { color: '#2d70b3' } },
        { latex: String.raw`\int_{\left[0,c\right]}\frac{1}{1+x}\,d\lambda`, options: { color: '#c74440' } },
        { latex: String.raw`y=\ln\left(1+x\right),0\le x\le12`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{[0,\infty)}e^{-x}\,d\lambda`, options: { color: '#2d70b3', visible: false } },
        { latex: String.raw`\int_{[0,\infty)}\frac{1}{1+x}\,d\lambda`, options: { color: '#c74440', visible: false } },
      ],
    },
    {
      label: '線積分と曲線の向き（逆回りと速さの変更）',
      flat: true,
      integral: 1,
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`\oint_{\left\{\left(\cos t,\sin t\right)\mid0\le t\le2\pi\right\}}\left(-y,x\right)\cdot d\mathbf{r}`, options: { color: '#388c46' } },
        { latex: String.raw`\oint_{\left\{\left(\cos t,-\sin t\right)\mid0\le t\le2\pi\right\}}\left(-y,x\right)\cdot d\mathbf{r}`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{\left\{\left(\cos t^2,\sin t^2\right)\mid0\le t\le\sqrt{2\pi}\right\}}1\,ds`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '複素数値関数の積分（e^(ix) と円の軌跡）',
      flat: true,
      openFolder: true,
      play: 'T',
      view: { dims: 3, half: 2.5, xy: [-2.5, 2.5, -0.5, 2.5] },
      items: [
        { latex: 'T=1', param: 'T', options: slider(0, 6.2832) },
        { latex: String.raw`\left(\sin t,1-\cos t\right)\ \left(0\le t\le T\right)`, options: { color: BLUE } },
        { latex: String.raw`\int_0^Te^{ix}dx`, options: { color: RED } },
      ],
    },
    {
      label: '極座標変換（長方形から円板への変形）',
      flat: true,
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 7, xy: [-1, 7, -1, 7] },
      items: [
        { latex: 's=0', param: 's', options: slider(0, 1) },
        {
          latex: String.raw`\left(su\cos v+\left(1-s\right)u,su\sin v+\left(1-s\right)v\right)\ \left(0\le u\le1,0\le v\le2\pi\right)`,
          options: { color: BLUE },
        },
      ],
    },
    // ---- 値の状態と、順番の入れ替え（文書 41 の CG3） ----
    {
      label: '極限と積分の順序交換ができない例（n²xe⁻ⁿˣ）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 2.5, xy: [-0.4, 4, -0.5, 3.9] },
      items: [
        { latex: 'n=2', param: 'n', options: slider(1, 10, 1) },
        { latex: String.raw`\left\{\left(x,y\right)\mid0\le y\le n^2xe^{-nx}\right\}`, options: { color: BLUE } },
        { latex: String.raw`\int_0^{\infty}n^2xe^{-nx}\,dx`, options: { color: BLUE } },
        { latex: String.raw`\int_0^{\infty}\lim_{m\to\infty}m^2xe^{-mx}\,dx=0`, options: { color: RED } },
        { latex: String.raw`\lim_{m\to\infty}\int_0^{\infty}m^2xe^{-mx}\,dx=\int_0^{\infty}\lim_{m\to\infty}m^2xe^{-mx}\,dx`, options: { color: GRAY } },
      ],
    },
    {
      label: '累次積分の順序交換ができない例',
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
      items: [
        { latex: 'a=0.1', param: 'a', options: slider(0.05, 0.6, 0.05) },
        { latex: String.raw`z=\frac{x-y}{\left(x+y\right)^3}\left\{a\le x\le1,a\le y\le1\right\}`, options: { color: '#2d70b3', heightColor: 'signed' } },
        { latex: String.raw`\int_0^1\int_0^1\frac{x-y}{\left(x+y\right)^3}\,dy\,dx`, options: { color: BLUE } },
        { latex: String.raw`\int_0^1\int_0^1\frac{x-y}{\left(x+y\right)^3}\,dx\,dy`, options: { color: RED } },
        { latex: String.raw`\int_a^1\int_a^1\frac{x-y}{\left(x+y\right)^3}\,dy\,dx=\int_a^1\int_a^1\frac{x-y}{\left(x+y\right)^3}\,dx\,dy`, options: { color: GRAY } },
      ],
    },
    {
      label: '広義積分の収束条件（1/xᵖ の 1 から ∞ まで）',
      flat: true,
      openFolder: true,
      play: 'p',
      view: { dims: 3, half: 4, xy: [-0.5, 8.5, -1.5, 4] },
      items: [
        { latex: 'p=2', param: 'p', options: slider(0.25, 3, 0.25) },
        { latex: String.raw`\left\{\left(x,y\right)\mid x\ge1,0\le y\le\frac1{x^p}\right\}`, options: { color: BLUE } },
        { latex: String.raw`y=\frac1{x^p}\left\{x>0\right\}`, options: { color: BLUE } },
        // p が 1 以下になると極限のパネルが開くので、値の行は最後（ほかの行が動かないように）
        { latex: String.raw`\int_1^{\infty}\frac1{x^p}\,dx=\infty`, options: { color: RED } },
        { latex: String.raw`\int_1^{\infty}\frac1{x^p}\,dx`, options: { color: BLUE } },
      ],
    },
    // 文書 41 の CG9（波の掛かった広義積分）
    {
      label: '減衰する |sin x| の広義積分',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 8, xy: [-0.8, 13.2, -1, 7.4] },
      items: [
        { latex: 'a=0.2', param: 'a', options: slider(0, 1, 0.05) },
        { latex: String.raw`\left\{\left(x,y\right)\mid x\ge0,0\le y\le e^{-ax}\left|\sin x\right|\right\}`, options: { color: BLUE } },
        { latex: String.raw`y=\int_0^xe^{-at}\left|\sin t\right|\,dt\left\{x\ge0\right\}`, options: { color: ORANGE } },
        // a = 0 では極限のパネルが開くので、値の行は最後（ほかの行が動かないように）
        { latex: String.raw`\int_0^{\infty}e^{-ax}\left|\sin x\right|\,dx=\infty`, options: { color: RED } },
        { latex: String.raw`\int_0^{\infty}e^{-ax}\left|\sin x\right|\,dx`, options: { color: BLUE } },
      ],
    },
    // 文書 41 の CG4（とびとびの積分・分数階の微分）
    {
      label: '時間尺度上の積分（離散点の和と通常の積分）',
      flat: true,
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 3, xy: [-0.6, 2.8, -0.5, 4.6] },
      items: [
        { latex: 'm=3', param: 'm', options: slider(1, 24, 1) },
        { latex: String.raw`\mathbb{T}=\frac1m\mathbb{Z}`, options: { color: ORANGE } },
        { latex: String.raw`\left\{\left(x,y\right)\mid0\le x<2,\ 0\le y\le4-\frac{\left\lfloor mx\right\rfloor^2}{m^2}\right\}`, options: { color: BLUE } },
        { latex: String.raw`y=4-x^2\left\{0\le x\le2\right\}`, options: { color: RED } },
        { latex: String.raw`\int_0^2\left(4-t^2\right)\Delta t`, options: { color: BLUE, visible: false } },
        { latex: String.raw`\int_0^2\left(4-t^2\right)dt`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '分数階微分（sin x の 0 階から 1 階まで）',
      flat: true,
      openFolder: true,
      play: 'alpha',
      view: { dims: 3, half: 4, xy: [-0.7, 9.5, -1.9, 1.9] },
      items: [
        { latex: String.raw`\alpha=0.5`, param: 'alpha', options: slider(0, 1, 0.01) },
        { latex: String.raw`f\left(x\right)=\sin x`, options: { visible: false } },
        { latex: String.raw`y=f\left(x\right)\left\{x\ge0\right\}`, options: { color: GRAY } },
        { latex: String.raw`y=f'\left(x\right)\left\{x\ge0\right\}`, options: { color: GREEN } },
        { latex: String.raw`y=D^{\alpha}f\left(x\right)`, options: { color: RED } },
      ],
    },
    {
      label: '定数の分数階微分（リーマン–リウヴィルとカプート）',
      flat: true,
      openFolder: true,
      play: 'alpha',
      view: { dims: 3, half: 4, xy: [-0.6, 6, -0.6, 3.2] },
      items: [
        { latex: String.raw`\alpha=0.5`, param: 'alpha', options: slider(0, 1, 0.01) },
        { latex: 'c=2', param: 'c', options: slider(0.5, 3, 0.1) },
        { latex: 'y=c', options: { color: GRAY } },
        { latex: String.raw`y=D^{\alpha}c`, options: { color: RED } },
        { latex: String.raw`y={}^{C}D^{\alpha}c`, options: { color: BLUE } },
      ],
    },
  ],
}
