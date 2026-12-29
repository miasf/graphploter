// 測度と、測度の積分のサンプル（文書 28 の RL2・RL5・RL7。まとめて足すのは RL8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const SAMPLES: ViewSamples = {
  '測度とルベーグ積分': [
    {
      label: '密度と点の質量をもつ測度（ディラック測度）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2, xy: [-0.4, 4.4, -0.25, 1.35] },
      items: [
        { latex: 'c=1.5', param: 'c', options: slider(0, 4) },
        { latex: String.raw`d\mu=e^{-x}\,dx+\frac12\delta_1,x\ge0`, options: { color: BLUE } },
        { latex: String.raw`\mu\left(\left[0,c\right]\right)`, options: { color: RED } },
        { latex: String.raw`\mu\left(\left[0,c\right)\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '像測度（x² による押し出し）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 1.5, xy: [-0.12, 1.25, -0.25, 3.1] },
      items: [
        { latex: 'c=0.25', param: 'c', options: slider(0, 1) },
        { latex: String.raw`f\left(x\right)=x^2`, options: { color: GREEN } },
        { latex: String.raw`\nu=f_*\left(\lambda|_{\left[0,1\right]}\right)`, options: { color: BLUE } },
        { latex: String.raw`\nu\left(\left[0,c\right]\right)`, options: { color: RED } },
        { latex: String.raw`\lambda\left(f^{-1}\left(\left[0,c\right]\right)\cap\left[0,1\right]\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '有理数の測度（ジョルダン外測度とルベーグ外測度）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 0.7, xy: [-0.2, 1.2, -0.4, 0.4] },
      items: [
        { latex: String.raw`\overline{J}\left(\mathbb{Q}\cap\left[0,1\right]\right)`, options: { color: BLUE } },
        { latex: String.raw`\lambda^*\left(\mathbb{Q}\cap\left[0,1\right]\right)`, options: { color: RED } },
        { latex: String.raw`\underline{J}\left(\mathbb{Q}\cap\left[0,1\right]\right)`, options: { color: GREEN, visible: false } },
      ],
    },
    {
      label: '優位集合の長さ（sin x > c となる x）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 3.4, xy: [-0.4, 6.7, -1.6, 1.9] },
      items: [
        { latex: 'c=0.5', param: 'c', options: slider(-1, 1) },
        { latex: String.raw`y=\sin x,0\le x\le2\pi`, options: { color: BLUE } },
        { latex: String.raw`y=c,0\le x\le2\pi`, options: { color: ORANGE } },
        { latex: String.raw`\lambda\left(\left\{x\in\left[0,2\pi\right]\mid\sin x>c\right\}\right)`, options: { color: RED } },
      ],
    },
    // ルベーグ積分（RL5）
    {
      label: 'リーマン積分できないがルベーグ積分できる関数',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 1.6, xy: [-0.35, 2.35, -0.45, 2.3] },
      items: [
        { latex: 'c=1.5', param: 'c', options: slider(0.1, 2) },
        { latex: String.raw`f\left(x\right)=x\mathbf{1}_{\mathbb{Q}}\left(x\right)`, options: { color: ORANGE } },
        { latex: String.raw`\overline{\int_0^{c}}f\left(x\right)\,dx`, options: { color: BLUE } },
        { latex: String.raw`\int_{\left[0,c\right]}f\,d\lambda`, options: { color: RED } },
        { latex: String.raw`f=0\ \text{a.e.}`, options: { color: GREEN } },
      ],
    },
    {
      label: '測度による積分の違い（長さ・密度・点の質量）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2.4, xy: [-0.5, 4.5, -0.5, 2.9] },
      items: [
        { latex: 'c=2', param: 'c', options: slider(0, 4) },
        { latex: String.raw`f\left(x\right)=\frac{x\left(4-x\right)}{2}`, options: { color: GREEN } },
        { latex: String.raw`d\nu=e^{-x}\,dx`, options: { color: BLUE, visible: false } },
        { latex: String.raw`\int_{\left[0,3\right]}f\,d\lambda`, options: { color: BLUE, visible: false } },
        { latex: String.raw`\int_{\left[0,3\right]}f\,d\nu`, options: { color: BLUE } },
        { latex: String.raw`\int_{\left[0,3\right]}f\,d\left(2\delta_{c}\right)`, options: { color: RED } },
      ],
    },
    {
      label: '条件収束する広義積分とルベーグ積分（sin x / x）',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 6, xy: [-1.2, 13.2, -1.6, 7.8] },
      items: [
        { latex: 'b=9', param: 'b', options: slider(2, 12) },
        { latex: String.raw`\int_{\left[1,b\right]}\frac{4\sin x}{x}\,d\lambda`, options: { color: ORANGE } },
        { latex: String.raw`y=\int_1^x\frac{\left|4\sin t\right|}{t}\,dt,1\le x\le12`, options: { color: BLUE } },
        { latex: String.raw`y=\int_1^x\frac{\left|4\sin t\right|}{t^2}\,dt,1\le x\le12`, options: { color: GREEN } },
        { latex: String.raw`\int_{\left(1,\infty\right)}\frac{4\sin x}{x^2}\,d\lambda`, options: { color: GREEN, visible: false } },
      ],
    },
    {
      label: 'Lᵖ ノルムと本質的上限（p → ∞ の極限）',
      flat: true,
      openFolder: true,
      play: 'p',
      view: { dims: 3, half: 0.9, xy: [-0.2, 1.25, -0.25, 1.75] },
      items: [
        { latex: 'p=2', param: 'p', options: slider(1, 60) },
        { latex: String.raw`f\left(x\right)=\begin{cases}\frac{3}{2}&x=\frac12\\4x\left(1-x\right)&x\ne\frac12\end{cases}`, options: { color: BLUE } },
        { latex: String.raw`y=\left\Vert f\right\Vert_{L^{p}\left(\left[0,1\right]\right)},0\le x\le1`, options: { color: RED } },
        { latex: String.raw`y=\operatorname{ess\,sup}_{\left[0,1\right]}f,0\le x\le1`, options: { color: GREEN } },
        { latex: String.raw`\operatorname{ess\,sup}_{\left[0,1\right]}f`, options: { color: GREEN } },
      ],
    },
    // ---- 値域を刻む和・層の積み重ね・収束の種類（RL7） ----
    {
      label: 'リーマン積分とルベーグ積分（定義域と値域の分割）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.7, 7.5, -0.6, 2.6] },
      items: [
        { latex: 'n=5', param: 'n', options: slider(1, 30, 1) },
        { latex: String.raw`f\left(x\right)=1+\sin\left(2x-1\right)`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,3\right],n\right)`, options: { color: BLUE } },
        { latex: String.raw`R\left(f,\Delta\right)`, options: { color: BLUE, view: { graph: false } } },
        { latex: String.raw`\int_{\left[4,7\right]}f\left(x-4\right)\,d\lambda`, options: { color: RED, view: { slice: true, slicen: 5 }, fieldExprs: { 'view.slicen': 'n' } } },
      ],
    },
    {
      label: '関数の分布関数と積分（f > c となる長さ）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 3, xy: [-0.5, 5.6, -0.5, 2.7] },
      items: [
        { latex: 'c=0.8', param: 'c', options: slider(0, 2.2) },
        { latex: String.raw`y=1-\cos\left(\pi\left(x-3\right)\right),3\le x\le5`, options: { color: BLUE } },
        { latex: String.raw`y=c,3\le x\le5`, options: { color: ORANGE } },
        { latex: String.raw`\lambda\left(\left\{u\in\left[3,5\right]\mid1-\cos\left(\pi\left(u-3\right)\right)>c\right\}\right)`, options: { color: ORANGE } },
        { latex: String.raw`y=\lambda\left(\left\{u\in\left[3,5\right]\mid1-\cos\left(\pi\left(u-3\right)\right)>x\right\}\right),0\le x\le2.4`, options: { color: RED } },
        { latex: String.raw`\left(c,\lambda\left(\left\{u\in\left[3,5\right]\mid1-\cos\left(\pi\left(u-3\right)\right)>c\right\}\right)\right)`, options: { color: ORANGE } },
        { latex: String.raw`\int_0^{2}\lambda\left(\left\{u\in\left[3,5\right]\mid1-\cos\left(\pi\left(u-3\right)\right)>t\right\}\right)\,dt`, options: { color: RED } },
        { latex: String.raw`\int_3^5\left(1-\cos\left(\pi\left(x-3\right)\right)\right)\,dx`, options: { color: BLUE } },
      ],
    },
    {
      label: '関数列の収束の比較（概収束・測度収束・L¹ 収束）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-0.3, 3.8, -0.4, 2.4] },
      items: [
        { latex: String.raw`f_n\left(x\right)=n\mathbf{1}_{\left(0,\frac{1}{n}\right)}\left(x\right)`, options: { color: RED, visible: false } },
        { latex: String.raw`g_n\left(x\right)=\left(x-1.3\right)^n`, options: { color: BLUE, visible: false } },
        { latex: String.raw`h_n\left(x\right)=\mathbf{1}_{\left[\frac{n}{2^{\left\lfloor\log_2n\right\rfloor}}-1,\frac{n+1}{2^{\left\lfloor\log_2n\right\rfloor}}-1\right]}\left(x-2.6\right)`, options: { color: GREEN, visible: false } },
        { latex: String.raw`f_n\to0\text{ a.e.},0\le x\le1`, options: { color: RED, view: { modes: true } } },
        { latex: String.raw`g_n\to0\text{ a.e.},1.3\le x\le2.3`, options: { color: BLUE, view: { modes: true } } },
        { latex: String.raw`h_n\to0\text{ a.e.},2.6\le x\le3.6`, options: { color: GREEN, view: { modes: true } } },
      ],
    },
    {
      label: '点の質量を含む測度でのルベーグ積分',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2.4, xy: [-0.6, 3.6, -0.5, 2.3] },
      items: [
        { latex: String.raw`\mu=\lambda+\delta_1+\frac12\delta_2`, options: { color: BLUE, visible: false } },
        { latex: String.raw`f\left(x\right)=\frac{x\left(4-x\right)}{2}`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\int_{\left[0,3\right]}f\,d\mu`, options: { color: RED, view: { slice: true, slicen: 4 } } },
      ],
    },
    // ---- 増分で積む（文書 41 の CG1） ----
    {
      label: 'ルベーグ–スティルチェス測度（傾き 1/2 と段）',
      flat: true,
      openFolder: true,
      play: 'h',
      view: { dims: 3, half: 2.4, xy: [-0.6, 4.4, -0.6, 3.6] },
      items: [
        { latex: 'h=1', param: 'h', options: slider(0, 1.5, 0.1) },
        { latex: 'a=2', param: 'a', options: slider(0.5, 2.5, 0.1) },
        { latex: String.raw`F\left(x\right)=\frac{x}{2}+h\operatorname{H}\left(x-a\right)`, options: { color: BLUE } },
        { latex: String.raw`\mu_F`, options: { color: ORANGE, view: { paint: false } } },
        { latex: String.raw`\int_{\left[0,3\right]}x\,dF`, options: { color: RED, view: { graph: false } } },
        { latex: String.raw`\frac{9}{4}+ha`, options: { color: RED, view: { graph: false } } },
      ],
    },
    // ---- 図（文書 41 の CG7） ----
    {
      label: 'ルベーグ–スティルチェス積分（傾きと跳び）',
      flat: true,
      openFolder: true,
      play: 'c',
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.6, 5, -0.7, 5.2] },
      items: [
        { latex: 'h=0.6', param: 'h', options: slider(0.1, 1.2, 0.05) },
        { latex: 'c=2', param: 'c', options: slider(0.5, 3.5, 0.05) },
        { latex: String.raw`F\left(x\right)=\frac{x}{4}+h\operatorname{H}\left(x-c\right)`, options: { color: ORANGE } },
        { latex: String.raw`f\left(x\right)=2+\frac{x\left(4-x\right)}{2}`, options: { color: GREEN } },
        { latex: String.raw`\int_{\left[0,4\right]}f\,dF`, options: { color: RED, view: { bars: 'column' } } },
      ],
    },
    {
      label: '一様収束と無限区間の積分（面積が保たれる例）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 6, xy: [-1, 14, -1.6, 5.4] },
      items: [
        { latex: String.raw`\lim_{n\to\infty}\int_0^{\infty}\frac{12x}{n^2}e^{-\frac{x}{n}}\,dx`, options: { color: RED, limitValueHidden: true, limitSourceHidden: true } },
      ],
    },
    {
      label: 'ルベーグ–スティルチェス積分と端点（床関数）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.8, 5.4, -0.8, 5.6] },
      items: [
        { latex: 'b=4', param: 'b', options: slider(1, 5, 0.5) },
        { latex: String.raw`F\left(x\right)=\left\lfloor x\right\rfloor`, options: { color: BLUE } },
        { latex: String.raw`\int_{\left(0,b\right]}\left(x+1\right)\,dF`, options: { color: RED } },
        { latex: String.raw`\int_{\left[0,b\right]}\left(x+1\right)\,dF`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\int_{\left(0,b\right)}\left(x+1\right)\,dF`, options: { color: ORANGE, visible: false } },
        { latex: String.raw`\int_{\left[0,b\right)}\left(x+1\right)\,dF`, options: { color: BLUE, visible: false } },
      ],
    },
    {
      label: 'カントール関数によるスティルチェス積分',
      flat: true,
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 0.8, xy: [-0.15, 1.2, -0.15, 1.2] },
      items: [
        { latex: 's=0.3', param: 's', options: slider(0.1, 0.5, 0.02) },
        { latex: String.raw`C\left(x\right)=\operatorname{cantor}\left(x,s\right)`, options: { color: BLUE } },
        { latex: String.raw`g\left(x\right)=x\left(1-x\right)`, options: { color: GREEN } },
        { latex: String.raw`\int_0^1g\left(x\right)\,dC`, options: { color: RED, view: { graph: false } } },
        { latex: String.raw`\int_0^1g\left(x\right)\,dx`, options: { color: GREEN, view: { graph: false } } },
      ],
    },
    // ---- 平面の密度と点の重み（文書 41 の CG9） ----
    {
      label: '平面の測度（密度 x + y と点 (1, 1) の質量）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 1.4, xy: [-0.5, 2.5, -0.35, 2.3] },
      items: [
        { latex: 'a=0.6', param: 'a', options: slider(0.2, 2, 0.1) },
        { latex: 'm=2', param: 'm', options: slider(0, 5, 0.5) },
        { latex: String.raw`\mu\left(A\right)=\int_A\left(x+y\right)\,dA+m\delta_{\left(1,1\right)}\left(A\right)`, options: { visible: false } },
        { latex: String.raw`\left\{\left(x,y\right)\mid0\le x\le a,\ 0\le y\le a\right\}`, options: { color: BLUE } },
        { latex: String.raw`\mu\left(\left[0,a\right]\times\left[0,a\right]\right)`, options: { color: RED, view: { graph: false } } },
        { latex: String.raw`a^3`, options: { color: BLUE, view: { graph: false } } },
        { latex: String.raw`\left(1,1\right)`, options: { color: RED } },
      ],
    },
    // ---- 足し算でない積分（文書 41 の CG8） ----
    {
      label: 'ショケ積分（長さの p 乗で測る面積）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1.6, xy: [-0.3, 3.6, -0.3, 1.4] },
      items: [
        { latex: 'p=0.5', param: 'p', options: slider(0.2, 3, 0.1) },
        { latex: String.raw`\nu\left(A\right)=\lambda\left(A\right)^p`, options: { color: BLUE } },
        { latex: String.raw`f\left(x\right)=4x\left(1-x\right)`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\left(C\right)\int_{\left[0,1\right]}f\,d\nu`, options: { color: RED } },
        { latex: String.raw`\int_{\left[0,1\right]}f\,d\lambda`, options: { color: GREEN, view: { graph: false } } },
      ],
    },
    {
      label: '非加法的な測度とショケ積分（2 人の協力）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.4, 6.8, -1.1, 5.7] },
      items: [
        { latex: 'c=1.4', param: 'c', options: slider(0.4, 2, 0.1) },
        { latex: String.raw`\nu\left(\varnothing\right)=0,\ \nu\left(\left\{1\right\}\right)=0.3,\ \nu\left(\left\{2\right\}\right)=0.4,\ \nu\left(\left\{1,2\right\}\right)=c`, options: { color: BLUE } },
        { latex: String.raw`f\left(x\right)=3x-1`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\left(C\right)\int_{\left\{1,2\right\}}f\,d\nu`, options: { color: RED } },
        { latex: String.raw`0.3f\left(1\right)+0.4f\left(2\right)`, options: { color: GREEN, view: { graph: false } } },
      ],
    },
    {
      label: '菅野積分と h 指数（棒 a/x の高さと本数）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 8, xy: [-1.4, 20, -1.2, 13.8] },
      items: [
        { latex: 'a=12', param: 'a', options: slider(1, 13, 0.5) },
        { latex: String.raw`\nu\left(A\right)=\left|A\right|`, options: { color: BLUE } },
        { latex: String.raw`f\left(x\right)=\frac{a}{x}`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\left(S\right)\int_{\left\{1,2,3,4,5,6,7,8\right\}}f\,d\nu`, options: { color: RED } },
      ],
    },
  ],
}
