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
      label: '広がった重さと、1 点の重さを合わせて量る — 区間 [0, c] の重さは少しずつ増え、c が 1 を越えた所で、点に置いた 1/2 だけ跳び上がる（c を ▶）',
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
      label: '2 乗で写すと、重さはどこへ集まるか — [0, 1] にむらなく置いた重さを x² で運ぶと 0 の近くが濃くなる。[0, c] の重さは、戻した区間の長さ √c と同じ（c を ▶）',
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
      label: '有理数の集まりの大きさは 1 か 0 か — 同じ幅の有限個で覆うと（上）、どんなに細かくしても合計は 1。無限個使ってよければ（下）、合計はいくらでも小さくなる（▶ で段を進める）',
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
      label: '波が線より上にある所の長さ — 高さ c を上げると、sin x > c となる x の集まりが縮む。c = 1/2 でちょうど 2π/3（c を ▶）',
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
      label: '【ルベーグ積分】短冊では決まらないのに、量れば 0（リーマン積分できないが、ルベーグ積分は 0） — 有理数の所だけ x、ほかは 0 の関数。上の和は三角形の面積から下がらないが、有理数は全部集めても長さが 0 なので、積分は 0（右の端 c を ▶）',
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
      label: '【ルベーグ積分・いろいろな測度】同じ山を、長さ・濃さ・点で量りくらべる — 右ほど重さの薄い測度では左の側が効き、点 c に置いた重さは、そこの高さの 2 倍を足す。c が範囲を出ると、その分が消える（c を ▶）',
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
      label: '【広義積分とルベーグ積分】打ち消し合いに頼る積分（広義積分では収束・ルベーグ積分では不可） — 波を右へ足していくと差は落ち着くが、上の側と下の側の合計は、1/x の波なら（青い線）どこまでも増え、1/x² の波なら（緑の線）止まる。両方が ∞ になる関数は、ルベーグ積分できない（b を ▶）',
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
      label: 'ならした高さは、いちばん高い所へ近づく — p を大きくすると、低い所の分が薄れて、赤い線（p 乗の平均の p 乗根）が山の頂上へ上がる。x = 1/2 に 1 点だけある高い点は、幅が無いので数えない（p を ▶）',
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
      label: '【リーマン積分とルベーグ積分】縦に切るか、横に切るか — 同じ丘の広さを、左は x を刻んだ短冊で、右は高さを刻んで「同じ高さの所の長さ」で足す。同じ色の x の集まりが、離れた 2 か所でも 1 つの項になる（n を増やすと、どちらも同じ値へ）',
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
      label: '【ルベーグ積分】高さごとの長さを積み上げる — 右の丘で「高さ c より上にある所」の長さを測り、左にその長さのグラフを描く。左の曲線の下の広さは、丘の広さと同じ（c を ▶）',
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
      label: '【ルベーグ積分・列の収束】近づき方が食い違う 3 つの列 — 細く高くなる柱・右端だけ残る x のべき・何度でも戻ってくるこぶ。どれも 0 に近づくように見えるが、点ごと・一様・測度・面積のどれで見るかで答えが変わる（▶ で n を進める）',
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
      label: '【ルベーグ積分・いろいろな測度】重い点も、同じ高さの仲間に — 長さのほかに、x = 1 に 1、x = 2 に 1/2 の重さを置いた量り方で足す。値の刻み（左の色の目盛りの ●）を上下に引くと、色の組み分けと和が変わる',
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
      label: '【いろいろな測度・増分で積む】段を持ち上げると、積分が増える — 坂道の途中に高さ h の段。坂の所は傾き 1/2 で、段の所は「段の高さ × そこでの値」で足す（h と、段の場所 a を動かす）',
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
      label: '【いろいろな測度・増分で積む】段をつかんで引き上げると、柱が伸びる — オレンジの坂 F の段の上の点をつかんで動かす。段の高さ × そこでの f が柱の高さで、面積と柱を足したものが積分の値（h と段の場所 c を動かす）',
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
      label: '【ルベーグ積分・収束定理】低く広がって、地面に溶ける山 — どこの高さもそろって 0 に沈むのに、面積は 12 のまま右へ逃げていく。先に積分すれば 12、先に行き先を取れば 0（▶ で n を進める）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 6, xy: [-1, 14, -1.6, 5.4] },
      items: [
        { latex: String.raw`\lim_{n\to\infty}\int_0^{\infty}\frac{12x}{n^2}e^{-\frac{x}{n}}\,dx`, options: { color: RED, limitValueHidden: true, limitSourceHidden: true } },
      ],
    },
    {
      label: '【いろいろな測度・増分で積む】端の 1 点を入れるだけで、答えが変わる — 1 ずつ上がる階段で積むと、足すのは段のある点だけ。b が整数なら、0 と b を範囲に入れるかどうかで、同じ区間の積分が 4 通りになる（b を動かす）',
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
      label: '【いろいろな測度・カントール関数】平らな所ばかりなのに、0 から 1 へ上がる — 増えるのは長さ 0 の点の集まりの上だけ。密度も点の重みも無い測り方で、x(1−x) を積む（残す割合 s を 1/2 にすると、ただの坂になる）',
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
      label: '【いろいろな測度・平面】四角を広げると、角の 1 点で重さが跳ねる — 右上ほど濃い板の (1, 1) に、おもり m を 1 つ。1 辺 a の四角がおもりに届いたとたん、a³ だった重さに m が加わる（a を ▶）',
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
      label: '【いろいろな測度・足し算でない積分】幅の数え方を曲げると、同じ山の量が変わる — 山を横に切り、層の幅 λ を λᵖ に替えて帯に並べ直す。p = 1 なら普通の面積、p を下げると細いてっぺんの層まで長くなる（p を動かす。▶ で上から切る）',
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
      label: '【いろいろな測度・足し算でない積分】2 人そろうと、1 人ずつの和より大きい — 1 番の仕事量 2 と 2 番の仕事量 5 を、組の力の表で足す。そろったときの力 c が 0.7 なら、ただの重みつきの和。そこから上げるほど、2 人で働く下の層だけが太る（c を動かす）',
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
      label: '【いろいろな測度・足し算でない積分】帯に入る、いちばん大きい正方形 — 高さ a/x の棒 8 本を横に切って、高さごとの本数を帯にする。その中の正方形の 1 辺が「h 回以上のものが h 本ある」の h（a を動かす）',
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
