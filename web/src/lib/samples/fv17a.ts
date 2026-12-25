// 文書 25 の FV17a: 複素・関数空間・偏微分方程式・数値計算と信号のサンプル（動かす・比べると考え方が見えるもの）。
// 欄ごとの配列にして、samples.ts の「複素数・特殊関数」「フーリエ」「凸と不等式」、samples/special.ts・pde.ts・numerics.ts の
// 終わりへ 1 行ずつ差し込む。どの例も ▶（再生するスライダー）か、2 つの図の重ね合わせを持つ。題名は自分たちの言葉で（文書 23 の 2.5）
import type { Sample } from '../samples'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'
const BLACKISH = '#333333'

export const FV17A_COMPLEX: Sample[] = [
  {
    label: '円を回る点の角度 — 主値 arg は π で −π へ跳び、巻き戻さない角は上がり続ける（s を ▶ で 2 周まで回す）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 7, xy: [-2, 13, -4.5, 13] },
    items: [
      { latex: 's=1', param: 's', options: slider(0, 12.5) },
      { latex: String.raw`y=\arg\left(e^{ix}\right)\left\{0\le x\le s\right\}`, options: { color: RED } },
      { latex: String.raw`y=x\left\{0\le x\le s\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left(\cos t,8+\sin t\right)`, options: { color: GRAY } },
      { latex: String.raw`\left(\cos s,8+\sin s\right)`, options: { color: BLACKISH } },
      { latex: String.raw`\left(s,\arg\left(e^{is}\right)\right)`, options: { color: RED } },
      { latex: String.raw`\left(s,s\right)`, options: { color: BLUE } },
    ],
  },
  {
    label: '円を広げると像の巻く数が変わる — (z − 1)²/(z + 2) を半径 q の円に沿って写すと、零点 1（2 位）を囲むと 2、極 −2 も囲むと 1 回転（q を ▶）',
    flat: true,
    openFolder: true,
    play: 'q',
    view: { dims: 3, half: 5 },
    items: [
      { latex: 'q=1.5', param: 'q', options: slider(0.3, 3.5) },
      { latex: String.raw`\frac{\left(qe^{it}-1\right)^2}{qe^{it}+2}`, options: { color: RED, lineWidth: 3 } },
      { latex: String.raw`qe^{it}`, options: { color: BLUE } },
      { latex: '(0,0)', options: { color: BLACKISH } },
      { latex: String.raw`\left(1,0\right),\left(-2,0\right)`, options: { color: GREEN } },
    ],
  },
  {
    label: 'log(1 + z) の部分和の零点 — 項数 N を増やすと、色の集まる点（零点）が単位円のまわりに輪のように並ぶ（N を ▶）',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 1.8 },
    items: [
      { latex: 'N=3', param: 'N', options: slider(1, 40, 1) },
      { latex: String.raw`\sum_{n=1}^{N}\left(-1\right)^{n-1}\frac{z^n}{n}`, options: { complexZ: true, complexMode: 'arg' } },
      { latex: 'x^2+y^2=1', options: { color: BLACKISH, lineWidth: 3 } },
    ],
  },
  {
    label: '曲線 w² = z³ − z + c のリーマン面 — c = 0 では 2 枚が 4 点でつながるドーナツ。c を ±0.385 に近づけると枝の点が合わさり穴がつぶれる（c を ▶）',
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 2.5 },
    items: [
      { latex: 'c=0', param: 'c', options: slider(-1, 1) },
      { latex: String.raw`\left\{\left(z,w\right)\mid w^2=z^3-z+c\right\}`, options: { riemannSurface: true } },
    ],
  },
  {
    label: '円の像 — z + a/z は、半径 √a の円を線分につぶし、ほかの円を楕円に写す（下の札で半径を ▶、円の中心もつかめる）',
    flat: true,
    openFolder: true,
    view: { dims: 3, half: 3 },
    items: [
      { latex: 'a=1', param: 'a', options: slider(0, 2) },
      {
        latex: String.raw`z+\frac{a}{z}`,
        options: {
          complexZ: true,
          complexMode: 'arg',
          lift: 0,
          complexRow: { view: 'map', height: 'abs', map: { shape: 'circle', center: [0, 0], r: 1.5, p: [-1, 0], q: [1, 1], s: 1 }, section: { line: 'imag', p: [-2, -1], q: [2, 1] } },
        },
      },
    ],
  },
  {
    label: '零点は谷、極は山 — |f| を圧縮した高さで見る。a を 0 へ近づけると虚軸の山 2 つが原点で出会い、負にすると実軸へ分かれる',
    openFolder: true,
    view: { dims: 3, half: 3 },
    items: [
      { latex: 'a=1.5', param: 'a', options: slider(-0.8, 2) },
      {
        latex: String.raw`f\left(z\right)=\frac{z^2-1}{z^2+a}`,
        options: {
          complexZ: true,
          complexMode: 'abs',
          complexRow: {
            view: 'height', height: 'abs', compress: true, probe: [1, 1],
            map: { shape: 'grid', center: [0, 0], r: 1, p: [-1, 0], q: [1, 1], s: 1 }, section: { line: 'real', p: [-2, -1], q: [2, 1] },
          },
        },
      },
    ],
  },
]

export const FV17A_FOURIER: Sample[] = [
  {
    label: '角の行き過ぎと平均の足し方 — 矩形波の部分和（青）は N を増やしても (2/π)Si(π) ≈ 1.18 まで跳ねるが、フェイェールの平均（赤）は 1 を超えない（N を ▶）',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 2, xy: [-0.5, 3.6, -0.3, 1.4] },
    items: [
      { latex: 'N=3', param: 'N', options: slider(1, 60, 1) },
      { latex: String.raw`y=\sum_{k=1}^{N}\frac{2\left(1-\left(-1\right)^k\right)}{\pi k}\sin\left(kx\right)`, options: { color: BLUE } },
      { latex: String.raw`y=\sum_{k=1}^{N}\left(1-\frac{k}{N+1}\right)\frac{2\left(1-\left(-1\right)^k\right)}{\pi k}\sin\left(kx\right)`, options: { color: RED } },
      { latex: String.raw`y=\frac{2}{\pi}\operatorname{Si}\left(\pi\right)`, options: { color: GRAY } },
      { latex: 'y=1', options: { color: GRAY } },
    ],
  },
  {
    label: 'ガウスの釣鐘は自分自身のフーリエ変換 — 波 cos 2πax を掛けて足した値（点）を a ごとに横へ並べると、同じ釣鐘 e^{−πa²} になる（a を ▶）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 2.5, xy: [-0.5, 3, -1.2, 1.4] },
    items: [
      { latex: 'a=0.4', param: 'a', options: slider(0, 2) },
      { latex: String.raw`y=e^{-\pi x^2}\cos\left(2\pi ax\right)`, options: { color: BLUE } },
      { latex: String.raw`y=\int_{-4}^{4}e^{-\pi s^2}\cos\left(2\pi xs\right)ds`, options: { color: GRAY } },
      { latex: String.raw`\left(a,e^{-\pi a^2}\right)`, options: { color: RED } },
    ],
  },
  {
    label: '速く振れる波は積分を 0 に押し込む — ゆるやかな g と sin nx の積の面積は n を増やすと 0 へ行くが、波そのものの大きさ √π は変わらない（n を ▶）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 3, xy: [-0.5, 6.8, -1.3, 1.5] },
    items: [
      { latex: 'n=1', param: 'n', options: slider(1, 16, 1) },
      { latex: String.raw`g\left(x\right)=x\left(2\pi-x\right)e^{-x}`, options: { visible: false } },
      { latex: String.raw`y=\sin\left(nx\right)\left\{0\le x\le2\pi\right\}`, options: { color: GRAY } },
      { latex: String.raw`y=g\left(x\right)\left\{0\le x\le2\pi\right\}`, options: { color: RED } },
      { latex: String.raw`y=\sin\left(nx\right)g\left(x\right)\left\{0\le x\le2\pi\right\}`, options: { color: BLUE } },
      { latex: String.raw`\int_0^{2\pi}\sin\left(nx\right)g\left(x\right)dx`, options: { color: BLUE } },
    ],
  },
  {
    label: 'sin mx と sin nx は直交する — 0 から π で積分すると m ≠ n では正負が消え、m = n のときだけ π/2 が残る（m = 2 のまま n を ▶）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 3, xy: [-0.3, 3.5, -1.3, 1.3] },
    items: [
      { latex: 'm=2', param: 'm', options: slider(1, 6, 1) },
      { latex: 'n=3', param: 'n', options: slider(1, 6, 1) },
      { latex: String.raw`y=\sin\left(mx\right)\sin\left(nx\right)\left\{0\le x\le\pi\right\}`, options: { color: BLUE } },
      { latex: String.raw`\int_0^\pi\sin\left(mx\right)\sin\left(nx\right)dx`, options: { color: RED } },
    ],
  },
]

export const FV17A_CONVEX: Sample[] = [
  {
    label: '1 次式 x + yt の大きさの測り方 — 平均 ∫₀¹|x + yt|dt（青。積分を符号で場合分けして閉じた式にした）・2 乗平均（赤）・最大（緑）が 1 になる点 (x, y) は、測り方ごとに違う輪になる（点 (a, b) を動かす）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 4, xy: [-4, 4, -4, 4] },
    items: [
      { latex: 'a=1', param: 'a', options: slider(-3, 3) },
      { latex: 'b=-1', param: 'b', options: slider(-3, 3) },
      { latex: String.raw`\left|x+\frac y2\right|=1\left\{x\left(x+y\right)\ge0\right\}`, options: { color: BLUE } },
      { latex: String.raw`x^2+\left(x+y\right)^2=2\left|y\right|\left\{x\left(x+y\right)<0\right\}`, options: { color: BLUE } },
      { latex: String.raw`x^2+xy+\frac{y^2}{3}=1`, options: { color: RED } },
      { latex: String.raw`\max\left(\left|x\right|,\left|x+y\right|\right)=1`, options: { color: GREEN } },
      { latex: '(a,b)', options: { color: BLACKISH } },
    ],
  },
]

export const FV17A_SPECIAL: Sample[] = [
  {
    label: '射影を引くと直交多項式が残る — x² − a が 1 と直交するのは a = 1/3 のときだけ、x³ − bx が x と直交するのは b = 3/5 のとき（a・b を動かして内積の値を見る）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 1.3, xy: [-1.3, 1.3, -1.1, 1.3] },
    items: [
      { latex: 'a=0.1', param: 'a', options: slider(-0.2, 0.7) },
      { latex: 'b=0.2', param: 'b', options: slider(0, 1) },
      { latex: String.raw`y=x^2-a\left\{-1\le x\le1\right\}`, options: { color: BLUE } },
      { latex: String.raw`y=x^3-bx\left\{-1\le x\le1\right\}`, options: { color: RED } },
      { latex: String.raw`\int_{-1}^{1}\left(t^2-a\right)dt`, options: { color: BLUE } },
      { latex: String.raw`\int_{-1}^{1}\left(t^3-bt\right)t\,dt`, options: { color: RED } },
    ],
  },
]

export const FV17A_PDE: Sample[] = [
  {
    label: '端の扱いで熱の行き先が変わる — 初めの形 y = x を、端を 0 に保つ（青）と断熱（赤）で比べる。青は逃げて 0 へ、赤は平均 ½ の平らへ（t を ▶）',
    flat: true,
    openFolder: true,
    play: 't',
    view: { dims: 3, half: 1.2, xy: [-0.1, 1.1, -0.2, 1.3] },
    items: [
      { latex: 't=0.01', param: 't', options: slider(0, 0.4) },
      {
        latex: String.raw`y=\sum_{k=1}^{40}\frac{2\left(-1\right)^{k+1}}{k\pi}e^{-\left(k\pi\right)^2t}\sin\left(k\pi x\right)\left\{0\le x\le1\right\}`,
        options: { color: BLUE },
      },
      {
        latex: String.raw`y=\frac12-\sum_{k=0}^{20}\frac{4}{\left(\left(2k+1\right)\pi\right)^2}e^{-\left(\left(2k+1\right)\pi\right)^2t}\cos\left(\left(2k+1\right)\pi x\right)\left\{0\le x\le1\right\}`,
        options: { color: RED },
      },
      { latex: String.raw`y=x\left\{0\le x\le1\right\}`, options: { color: GRAY } },
      { latex: String.raw`y=\frac12\left\{0\le x\le1\right\}`, options: { color: GRAY } },
    ],
  },
  {
    label: '前進差分の熱の計算は刻みで暴れる — いちばん細かい揺れは 1 段ごとに (1 − 4s) 倍。s が ½ を超えると絶対値が 1 を超え、揺れが段ごとに育つ（s を ▶）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 6, xy: [-0.5, 12, -6, 6] },
    items: [
      { latex: 's=0.6', param: 's', options: slider(0.1, 0.9) },
      { latex: 'a_0=0.2', options: {} },
      { latex: String.raw`a_{n+1}=\left(1-4s\right)a_n`, options: { color: RED } },
      { latex: String.raw`y=\pm0.2\left|1-4s\right|^x\left\{x\ge0\right\}`, options: { color: GRAY } },
    ],
  },
  {
    label: '膨らんだ波の扇 — 左が 0・右が 1 の境から特性線が扇のように広がり、間は u = x/t で埋まる（色が u。水平線の時刻 t を ▶ で上げる）',
    flat: true,
    openFolder: true,
    play: 't',
    view: { dims: 3, half: 3, xy: [-2.5, 4.2, 0, 4.2] },
    items: [
      { latex: 't=0.5', param: 't', options: slider(0.05, 3.9) },
      { latex: String.raw`z=\min\left(1,\max\left(0,\frac{x}{y}\right)\right)\left\{y>0\right\}`, options: { heightColor: 'viridis' } },
      { latex: String.raw`x=\left[0.1,0.2,\ldots,0.9\right]y\left\{y\ge0\right\}`, options: { color: '#ffffff', lineWidth: 1.5 } },
      { latex: String.raw`x=\left[0,0.5,\ldots,4\right]+y\left\{y\ge0\right\}`, options: { color: BLACKISH, lineWidth: 1.5 } },
      { latex: 'y=t', options: { color: RED, lineWidth: 3 } },
    ],
  },
  {
    label: '粗い升で解いたポアソン方程式 — 5 点の差分の解（赤い点）は、升を細かくすると本当の山 sin πx sin πy（青）に近づく。頂上の誤差の割合 π²/(4N² sin²(π/2N)) − 1 は N を倍にすると約 1/4（N を ▶）',
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 1.2 },
    items: [
      { latex: 'N=3', param: 'N', options: slider(2, 16, 1) },
      {
        latex: String.raw`g\left(m,n\right)=\frac{\pi^2}{4N^2\sin^2\left(\frac{\pi}{2N}\right)}\sin\frac{\pi m}{N}\sin\frac{\pi n}{N}`,
        options: { visible: false },
      },
      { latex: String.raw`z=\sin\left(\pi x\right)\sin\left(\pi y\right)\left\{0\le x\le1,0\le y\le1\right\}`, options: { color: BLUE, opacity: 0.45 } },
      {
        latex: String.raw`\left\{\left(\frac mN,\frac nN,g\left(m,n\right)\right)\mid m\in\mathbb{N},n\in\mathbb{N},m\le N,n\le N\right\}`,
        options: { color: RED },
      },
    ],
  },
]

export const FV17A_NUMERICS: Sample[] = [
  {
    label: '刻みを小さくしても誤差は減り続けない — 対称差分の誤差の対数は、刻み h = 10⁻ˣ を縮めると直線 −2x − log₁₀6（青）に沿って下がり、h が約 10⁻⁵ を過ぎると丸めの雲になって上がる（灰色の線 x − 16 が雲の上端）',
    flat: true,
    openFolder: true,
    view: { dims: 3, half: 8, xy: [0, 16, -13, 1] },
    items: [
      { latex: String.raw`y=\log_{10}\left|\frac{e^{10^{-x}}-e^{-10^{-x}}}{2\cdot10^{-x}}-1\right|`, options: { color: RED } },
      { latex: String.raw`y=-2x-\log_{10}6`, options: { color: BLUE } },
      { latex: 'y=x-16', options: { color: GRAY } },
    ],
  },
  {
    label: '展開した式で (x − 1)⁷ を計算すると雑音の雲になる — 1 の近くを幅 d の窓で拡大すると、d が小さいほど丸めの雑音が x⁷ の形を隠す（d を ▶ で 0.008 → 0.2）',
    flat: true,
    openFolder: true,
    play: 'd',
    view: { dims: 3, half: 3, xy: [-1.5, 1.5, -3, 3] },
    items: [
      { latex: 'd=0.008', param: 'd', options: slider(0.008, 0.2) },
      { latex: String.raw`p\left(x\right)=x^7-7x^6+21x^5-35x^4+35x^3-21x^2+7x-1`, options: { visible: false } },
      { latex: String.raw`y=\frac{p\left(1+dx\right)}{d^7}`, options: { color: RED } },
      { latex: String.raw`y=x^7`, options: { color: BLUE } },
    ],
  },
  {
    label: 'ニュートン法が根に着かない — f = x³ − 2x + 2 で a₀ = 0 から始めると 0 → 1 → 0 と往復する。a₀ をずらすと根 −1.77 へ着く（a₀ を ▶）',
    flat: true,
    openFolder: true,
    play: 'a0',
    view: { dims: 3, half: 2.5 },
    items: [
      { latex: 'a_0=0', param: 'a0', options: slider(-2.5, 2.5) },
      { latex: String.raw`f\left(x\right)=x^3-2x+2`, options: { visible: false } },
      { latex: String.raw`g\left(x\right)=x-\frac{f\left(x\right)}{f'\left(x\right)}`, options: { visible: false } },
      { latex: String.raw`a_{n+1}=g\left(a_n\right)`, options: { visible: false } },
      { latex: String.raw`\operatorname{cobweb}\left(a_0,10\right)`, options: { color: RED } },
      { latex: String.raw`y=g\left(x\right)`, options: { color: BLUE } },
      { latex: 'y=x', options: { color: GRAY } },
    ],
  },
  {
    label: '細長い谷の勾配法 — f = (x² + 10y²)/2 を刻み s で下る点列。s を 0.2 に近づけるとジグザグが大きくなり、0.2 を超えると外へ飛ぶ（s を ▶）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 3 },
    items: [
      { latex: 's=0.1', param: 's', options: slider(0.02, 0.22) },
      { latex: String.raw`f\left(x,y\right)=\frac{x^2+10y^2}2`, options: { visible: false } },
      { latex: String.raw`P\left(x,y\right)=\frac{\partial}{\partial x}f\left(x,y\right)`, options: { visible: false } },
      { latex: String.raw`Q\left(x,y\right)=\frac{\partial}{\partial y}f\left(x,y\right)`, options: { visible: false } },
      { latex: 'a_0=-2.5', options: {} },
      { latex: 'b_0=1', options: {} },
      { latex: String.raw`a_{n+1}=a_n-sP\left(a_n,b_n\right)`, options: { visible: false } },
      { latex: String.raw`b_{n+1}=b_n-sQ\left(a_n,b_n\right)`, options: { visible: false } },
      { latex: 'N=30', param: 'N', options: slider(1, 60, 1) },
      { latex: String.raw`\operatorname{orbit}\left(a_0,b_0,N\right)`, options: { color: RED } },
      { latex: String.raw`\frac{x^2+10y^2}2=\left[1,2,4,8\right]`, options: { color: GRAY } },
    ],
  },
  {
    label: '違う周波数の波が標本では同じ値になる — 1 秒に 4 回測ると、周波数 f の波と 4 − f の波は点（丸）で完全に重なる（f を ▶ で 0 → 4）',
    flat: true,
    openFolder: true,
    play: 'f',
    view: { dims: 3, half: 1.6, xy: [-0.6, 2.6, -1.6, 1.6] },
    items: [
      { latex: 'f=1', param: 'f', options: slider(0, 4) },
      { latex: 's=4', param: 's', options: slider(2, 8, 1) },
      { latex: String.raw`y=\cos\left(2\pi fx\right)`, options: { color: BLUE } },
      { latex: String.raw`y=\cos\left(2\pi\left(s-f\right)x\right)`, options: { color: RED } },
      { latex: String.raw`\left\{\left(\frac ns,\cos\frac{2\pi fn}s\right)\mid n\in\mathbb{N},n\le16\right\}`, options: { color: BLACKISH } },
    ],
  },
  {
    label: '逆行列は誤差を引き伸ばす — 行列 diag(1, ε) の逆で、半径 0.5 の誤差の円（青）が縦に 1/ε 倍の細長い楕円（赤）になる（ε を ▶ で小さく）',
    flat: true,
    openFolder: true,
    play: 'varepsilon',
    view: { dims: 3, half: 4, xy: [-1.5, 3.5, -0.5, 6.5] },
    items: [
      { latex: String.raw`\varepsilon=0.9`, param: 'varepsilon', options: slider(0.25, 1) },
      { latex: String.raw`\left(1+0.5\cos t,1+0.5\sin t\right)`, options: { color: BLUE } },
      { latex: String.raw`\left(1+0.5\cos t,\frac{1+0.5\sin t}{\varepsilon}\right)`, options: { color: RED } },
      { latex: String.raw`\left(1,1\right)`, options: { color: BLUE } },
      { latex: String.raw`\left(1,\frac{1}{\varepsilon}\right)`, options: { color: RED } },
    ],
  },
]
