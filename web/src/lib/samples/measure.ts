// 欄「測度とルベーグ積分」（文書 23 の ST10。大分類「解析」）: 集合とその大きさ（長さ・面積・数え上げ）、指示関数と逆像、単関数の階段、
// 正の部分・負の部分と符号のある積分、関数の列の極限と積分の入れ替え。リーマン和・上の和と下の和・広義積分・線積分は、欄「リーマン和とリーマン積分」（riemannSum.ts）
// 文書 28 の RL8 で、∫ だけの例を、測度 λ(A)・μ・逆像・分割 Δ・代表点 ζ を使う形に書き直した。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV16A_MEASURE } from './fv16a.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const GROUP: SampleGroup = {
  field: '解析',
  title: '測度とルベーグ積分',
  samples: [
    // ---- 集合の大きさ ----
    {
      label: '数え上げ測度とルベーグ測度（区間内の整数）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 5.5, xy: [-5.5, 5.5, -1.5, 3] },
      items: [
        { latex: String.raw`c=2.5`, param: 'c', options: slider(0, 5) },
        { latex: String.raw`\mu=\#`, options: { color: '#9a9aa2' } },
        { latex: String.raw`\mu\left(\mathbb{Z}\cap\left[-c,c\right]\right)`, options: { color: '#c74440' } },
        { latex: String.raw`\lambda\left(\mathbb{Z}\cap\left[-c,c\right]\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`\lambda\left(\left[-c,c\right]\right)`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '測度 0 の集合（円周を覆う幅 2ε の帯）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-2, 2, -2, 2] },
      items: [
        { latex: String.raw`\varepsilon=0.3`, param: 'varepsilon', options: slider(0.02, 0.6) },
        { latex: String.raw`\lambda\left(\left\{\left(x,y\right)\mid\left(1-\varepsilon\right)^2<x^2+y^2<\left(1+\varepsilon\right)^2\right\}\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`\lambda\left(\left\{\left(x,y\right)\mid x^2+y^2=1\right\}\right)`, options: { color: '#c74440' } },
        { latex: String.raw`x^2+y^2=1`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '測度の加法性（円板の分割）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 1.5, xy: [-1.5, 1.5, -1.5, 1.5] },
      items: [
        { latex: String.raw`a=0.6`, param: 'a', options: slider(0.05, 1) },
        { latex: String.raw`\lambda\left(\left\{\left(x,y\right)\mid a^2<x^2+y^2\le1\right\}\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`\lambda\left(\left\{\left(x,y\right)\mid x^2+y^2\le a^2\right\}\right)`, options: { color: '#fa7e19' } },
      ],
    },
    {
      label: '劣位集合の面積（x² + y² ≤ c）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2, xy: [-2, 2, -2, 2] },
      items: [
        { latex: String.raw`c=1`, param: 'c', options: slider(-0.5, 2) },
        { latex: String.raw`\lambda\left(\left\{\left(x,y\right)\mid x^2+y^2\le c\right\}\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`x^2+y^2=c`, options: { color: '#c74440' } },
      ],
    },
    // ---- 指示関数と逆像 ----
    {
      label: '指示関数のルベーグ積分（区間の端点の有無）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-1, 3, -0.6, 1.8] },
      items: [
        { latex: String.raw`b=1.5`, param: 'b', options: slider(0.2, 2.5) },
        { latex: String.raw`y=\mathbf{1}_{[0,b)}\left(x\right)`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{\mathbb{R}}\mathbf{1}_{[0,b)}\left(x\right)\,d\lambda`, options: { color: '#388c46' } },
        { latex: String.raw`\int_{\mathbb{R}}\mathbf{1}_{\left[0,b\right]}\left(x\right)\,d\lambda`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '原像の測度（x² の値が 1 以上 c 未満）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 3, xy: [-3, 3, -1, 6] },
      items: [
        { latex: String.raw`c=4`, param: 'c', options: slider(1, 5.5) },
        { latex: String.raw`f\left(x\right)=x^2`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=1`, options: { color: '#9a9aa2' } },
        { latex: String.raw`y=c`, options: { color: '#9a9aa2' } },
        { latex: String.raw`\lambda\left(f^{-1}\left([1,c)\right)\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '指示関数の積分関数（区間 [1/3, 2/3]）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 1.25, xy: [-0.25, 1.25, -0.25, 0.6] },
      items: [
        { latex: String.raw`c=0.5`, param: 'c', options: slider(0, 1) },
        { latex: String.raw`y=\int_0^x\mathbf{1}_{\left[\frac13,\frac23\right]}\left(s\right)ds,0\le x\le1.2`, options: { color: '#6042a6' } },
        { latex: String.raw`\lambda\left(\left[\frac13,\frac23\right]\cap\left[0,c\right]\right)`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left(c,\lambda\left(\left[\frac13,\frac23\right]\cap\left[0,c\right]\right)\right)`, options: { color: '#c74440' } },
      ],
    },
    // ---- 単関数・ルベーグとリーマン ----
    {
      label: '単関数による近似（y = x の下からの近似）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
      items: [
        { latex: String.raw`n=3`, param: 'n', options: slider(0, 7, 1) },
        { latex: String.raw`f\left(x\right)=2^{-n}\left\lfloor2^nx\right\rfloor`, options: { color: '#c74440' } },
        { latex: String.raw`y=x,0\le x\le1`, options: { color: '#9a9aa2' } },
        { latex: String.raw`\int_{\left[0,1\right]}f\,d\lambda`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{\left[0,1\right]}\left(x-f\left(x\right)\right)\,d\lambda`, options: { color: '#388c46' } },
      ],
    },
    // ---- 正の部分・負の部分と符号 ----
    {
      label: '関数の正の部分と負の部分（ルベーグ積分の定義）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 1.6, xy: [-1.6, 1.6, -1.6, 1.6] },
      items: [
        { latex: String.raw`c=0.3`, param: 'c', options: slider(-0.6, 0.6) },
        { latex: String.raw`f\left(x\right)=x^3-x+c`, options: { color: '#2d70b3' } },
        { latex: String.raw`\int_{\left[-\frac{3}{2},\frac{3}{2}\right]}f\,d\lambda`, options: { color: '#388c46' } },
        { latex: String.raw`\int_{\left[-\frac{3}{2},\frac{3}{2}\right]}\left|f\left(x\right)\right|\,d\lambda`, options: { color: '#fa7e19', visible: false } },
      ],
    },
    {
      label: '重み付きの平均（密度 xᵃ の測度）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 1.25, xy: [-0.25, 1.25, -0.25, 1.4] },
      items: [
        { latex: String.raw`a=2`, param: 'a', options: slider(0, 8) },
        { latex: String.raw`d\nu=x^a\,dx,0\le x\le1`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=x,0\le x\le1`, options: { color: '#9a9aa2' } },
        { latex: String.raw`y=\int_{\left[0,1\right]}x\,d\lambda,0\le x\le1`, options: { color: '#c74440' } },
        { latex: String.raw`y=\frac{\int_{\left[0,1\right]}x\,d\nu}{\nu\left(\left[0,1\right]\right)},0\le x\le1`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '密度と累積分布関数（2x と x²）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 1.25, xy: [-0.25, 1.25, -0.25, 2.25] },
      items: [
        { latex: String.raw`c=0.6`, param: 'c', options: slider(0, 1) },
        { latex: String.raw`d\nu=2x\,dx,0\le x\le1`, options: { color: '#c74440' } },
        { latex: String.raw`\nu\left(\left[0,c\right]\right)`, options: { color: '#c74440' } },
        { latex: String.raw`y=x^2,0\le x\le1`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left(c,\nu\left(\left[0,c\right]\right)\right)`, options: { color: '#2d70b3' } },
      ],
    },
    // ---- 広義積分 ----
    // ---- 関数の列の極限と積分 ----
    {
      label: '優収束定理（xⁿ と不連続な極限）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
      items: [
        { latex: String.raw`n=5`, param: 'n', options: slider(1, 60, 1) },
        { latex: String.raw`\int_{\left[0,1\right]}x^n\,d\lambda`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=x^n,0\le x\le1`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=\lim_{k\to\infty}x^k\left\{0\le x\le1\right\}`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '優収束定理を使えない例（幅 1/n、高さ n の箱）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.5, xy: [-0.3, 1.5, -0.6, 10.5] },
      items: [
        { latex: String.raw`n=3`, param: 'n', options: slider(1, 10, 1) },
        { latex: String.raw`f\left(x\right)=n\mathbf{1}_{\left(0,\frac1n\right)}\left(x\right)`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{\left[0,1\right]}f\,d\lambda`, options: { color: '#c74440' } },
        { latex: String.raw`\lambda\left(\left\{x\in\left[0,1\right]\mid f\left(x\right)>0\right\}\right)`, options: { color: '#2d70b3', visible: false } },
      ],
    },
    {
      label: 'Lᵖ ノルムと箱の高さ・幅（nᵅ と 1/n）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.5, xy: [-0.3, 1.5, -0.5, 4.5] },
      items: [
        { latex: String.raw`n=4`, param: 'n', options: slider(1, 16, 1) },
        { latex: String.raw`\alpha=0.5`, param: 'alpha', options: slider(0, 1) },
        { latex: String.raw`p=2`, param: 'p', options: slider(1, 4) },
        { latex: String.raw`f\left(x\right)=n^{\alpha}\mathbf{1}_{\left(0,\frac1n\right)}\left(x\right)`, options: { color: '#c74440' } },
        { latex: String.raw`y=\left\Vert f\right\Vert_{L^{p}\left(\left[0,1\right]\right)},0\le x\le1`, options: { color: '#388c46' } },
        { latex: String.raw`\left\Vert f\right\Vert_{L^{p}\left(\left[0,1\right]\right)}`, options: { color: '#388c46' } },
      ],
    },
    {
      label: '優収束定理と左端で高くなる関数（ε → 0）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1.3, xy: [-0.2, 1.3, -0.5, 6] },
      items: [
        { latex: String.raw`\varepsilon=0.25`, param: 'varepsilon', options: slider(0.02, 1) },
        { latex: String.raw`f\left(x\right)=\frac{\varepsilon}{\varepsilon^2+x}`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{\left[0,1\right]}f\,d\lambda`, options: { color: '#388c46' } },
        { latex: String.raw`\lambda\left(\left\{x\in\left[0,1\right]\mid f\left(x\right)>\frac12\right\}\right)`, options: { color: '#2d70b3' } },
      ],
    },
    {
      // カントール関数は桁 1 が出た所で止めて平らにするが、この和は桁 1 も足すので平らな所が無く、周期 1 の細かな鋸になる
      label: '3進展開の桁と2進の重みの和（6 桁まで）',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.2, 1.2, -0.2, 2.2] },
      items: [{ latex: String.raw`y = \sum_{k=1}^{6} \frac{\operatorname{mod}\left(\lfloor 3^k x \rfloor, 3\right)}{2^k}`, options: { color: '#6042a6' } }],
    },

    // ---- 曲線の上の積分 ----
    ...FV16A_MEASURE,
  ],
}
