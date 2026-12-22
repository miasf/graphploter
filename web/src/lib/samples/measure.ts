// 欄「測度とルベーグ積分」（文書 23 の ST10。大分類「解析」）: 集合とその大きさ（長さ・面積・数え上げ）、指示関数と逆像、単関数の階段、
// 正の部分・負の部分と符号のある積分、広義積分、関数の列の極限と積分の入れ替え、曲線の上の積分。
// 文書 28 の RL8 で、∫ だけの例を、測度 λ(A)・μ・逆像・分割 Δ・代表点 ζ を使う形に書き直した。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV16A_MEASURE } from './fv16a.ts'
import { FV17A_MEASURE } from './fv17a.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const GROUP: SampleGroup = {
  field: '解析',
  title: '測度とルベーグ積分',
  samples: [
    // ---- 集合の大きさ ----
    {
      label: '個数で量るか、長さで量るか — −c から c までの整数は、個数なら c が整数を越えるたびに 2 つ増えるが、長さは全部合わせても 0（c を ▶）',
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
      label: '円の線に広さはあるか — 線を幅 2ε の帯で包むと、帯の広さは 4πε。ε を縮めるといくらでも小さくなるので、線そのものの広さは 0',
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
      label: '円板を 2 つに分けても、広さの合計は変わらない — 半径 a の円で内と外に分ける。境目の円はどちらに入れても、広さは 0 なので同じ（a を ▶）',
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
      label: '高さで切った口の広さ — 椀 x² + y² を高さ c で切ると、口は円板で広さは πc。c = 0 では 1 点、c より下では何も無く、どちらも広さは 0（c を ▶）',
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
      label: '端の 1 点を入れても外しても、量は同じ — 右の端を含まない区間の上だけ 1 の関数。グラフの端の丸は変わるのに、積分はどちらも区間の長さ b',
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
      label: '値の側から集合を引き戻す — 高さが 1 から c の間になる x を集めると、離れた 2 本の区間になる。その長さの合計が、下の式の値（c を ▶）',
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
      label: '区間を通り過ぎた長さ — 0 から x までの間に、真ん中の区間とどれだけ重なったか。区間の外では平ら、中では傾き 1 で上がる（点 c を ▶）',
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
      label: '階段で下から持ち上げる — 値を 1/2ⁿ の刻みに切り下げた階段は、元の線を越えない。n を 1 つ増やすたびに、足りない分がちょうど半分になる（n を ▶）',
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
    {
      label: '略した書き方と、開いた書き方 — R(f, Δ) と、それを Σ で書き下した行は、同じ短冊で同じ値になる。Δ の点を動かしても、いつも一緒に変わる。下の行は、幅を 0 に近づけた行き先',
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
    // ---- 正の部分・負の部分と符号 ----
    {
      label: '上の分と下の分を、別々に量ってから引く — 線より上の広さと下の広さは、どちらも 0 以上。c を動かすと配分が変わり、c = 0 では打ち消し合って 0（c を ▶）',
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
      label: '真ん中を選べば、最初からぴったり — まっすぐな線では、どんなに粗い分割でも、真ん中の高さの短冊の和が本当の値 3/2 と同じになる。Δ の点を動かしても値は変わらない（代表点を左端に替えるとずれる）',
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
      label: '−1 からの積み上げは、線が 0 を横切る所で折り返す — 下にある間は減り続け、上に出ると増えに変わる。端 b を 1 まで進めると、ちょうど 0 に戻る（b を ▶）',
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
      label: '重みを変えると平均が動く — ふつうの平均（赤）は 1/2。右ほど重い測度で平均すると、釣り合う高さ（緑）は上へ寄る。a を増やすほど 1 に近づく（a を ▶）',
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
      label: '濃さと、そこまでの合計 — 右ほど濃く塗った棒の、0 から c までの重さ。濃さは 2x、合計は x² になり、c = 1 で全部の 1 になる（c を ▶）',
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
    {
      label: 'どこまでも足して、止まるものと止まらないもの — 右の端を伸ばすと、速く減る青い山の合計は 1 で止まり、ゆっくり減る赤い山の合計は限りなく増える（c を ▶）',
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
    // ---- 関数の列の極限と積分 ----
    {
      label: '行き先は途切れるのに、積分は続く — xⁿ は n を増やすと、右の端の 1 点だけ 1 で残りが 0 の関数へ近づく。1 点の分は量に入らないので、積分も 0 へ近づく（n を ▶）',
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
      label: '消えていく箱なのに、量は減らない — どの点でも、いつかは箱が通り過ぎて高さ 0 になる。それでも箱の面積はずっと 1（n を ▶）',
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
      label: '高さと細さの綱引き — 幅 1/n の箱の高さを nᵅ にして、p 乗で大きさを量る。α = 1/p でちょうど釣り合い、それより高ければ増え、低ければ減る（n を ▶。α・p を動かす）',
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
      label: '壁ぎわだけ高い層 — 左の壁の高さは 1/ε で伸びていくのに、層が薄くなるほうが速く、広さは 0 へ向かう。高さ 1/2 を越える所の長さも縮む（ε を小さくする）',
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
      // 3 行目は足した値の行（1 周の面積は N によらず 2π）
      label: 'フェイェール核 (1/N)(sin(Nx/2)/sin(x/2))² — 0 より下に行かず、N を増やすと x = 0 に集まる（1 周の面積は 2π のまま）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -1, 6] },
      items: [
        { latex: 'N=5', param: 'N', options: slider(1, 10, 1) },
        { latex: String.raw`y = \frac{1}{N} \left(\frac{\sin(N x / 2)}{\sin(x / 2)}\right)^2`, options: { color: '#c74440' } },
        { latex: String.raw`\int_{-\pi}^{\pi}\frac{1}{N}\left(\frac{\sin(Nx/2)}{\sin(x/2)}\right)^2dx`, options: { color: '#388c46' } },
      ],
    },
    {
      // カントール関数は桁 1 が出た所で止めて平らにするが、この和は桁 1 も足すので平らな所が無く、周期 1 の細かな鋸になる
      label: '3 進の桁を 2 進の重みで足す Σ mod(⌊3ᵏx⌋, 3)/2ᵏ（6 桁）— 0 から 2 近くまで、細かく落ちながら上る周期 1 の鋸',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-0.2, 1.2, -0.2, 2.2] },
      items: [{ latex: String.raw`y = \sum_{k=1}^{6} \frac{\operatorname{mod}\left(\lfloor 3^k x \rfloor, 3\right)}{2^k}`, options: { color: '#6042a6' } }],
    },

    // ---- 曲線の上の積分 ----
    {
      label: '向きと速さを変えた円 — ∮(−y, x)·dr は逆回りで −2π、速さの違う (cos t², sin t²) で測っても長さは 2π',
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
      label: '半径 r の円の周の長さ — 平面で 2πr、単位球面の上で 2π sin r、双曲平面で 2π sinh r（r が小さいうちは 3 つとも同じ）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-0.5, 3.5, -0.5, 8] },
      items: [
        { latex: String.raw`y=2\pi x\left\{0\le x\le3\right\}`, options: { color: '#2d70b3' } },
        { latex: String.raw`y=2\pi\sin x\left\{0\le x\le3\right\}`, options: { color: '#c74440' } },
        { latex: String.raw`y=2\pi\sinh x\left\{0\le x\le3\right\}`, options: { color: '#388c46' } },
      ],
    },
    ...FV16A_MEASURE,
    ...FV17A_MEASURE,
  ],
}
