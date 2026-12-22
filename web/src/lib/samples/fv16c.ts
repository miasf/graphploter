// 文書 25 の FV16c: 線形代数・代数と群・位相・論理のサンプル（動かす・比べると考え方が見えるもの）。
// 欄ごとの配列にして、samples.ts / samples/*.ts の各欄の終わりへ 1 行ずつ差し込む。
// どの例も ▶（再生するスライダー）を持ち、2 つ以上の図を重ねて比べる。題名は自分たちの言葉で（文書 23 の 2.5）
import type { Sample } from '../samples'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const rng = (t: [string, string], u: [string, string] = ['0', '1'], v: [string, string] = ['0', '1']) => ({ ranges: { t, u, v } })

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const PURPLE = '#6042a6'
const GRAY = '#9a9aa2'
const TWO_PI: [string, string] = ['0', String.raw`2\pi`]
const UNIT: [string, string] = ['0', '1']

// ---- ベクトル・行列 ----
export const FV16C_MATRIX: Sample[] = [
  {
    label: '行列式は符号のついた面積 — 矢印 v を 1 周させると、平行四辺形が潰れる所で行列式が 0 を横切り、青（正）と赤（負）が入れ替わる（s を ▶）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 4, xy: [-2.2, 9.8, -3.4, 3.8] },
    items: [
      { latex: 's=1.2', param: 's', options: slider(0, 6.28) },
      { latex: String.raw`D\left(x\right)=2\cdot1.4\sin x-0.6\cdot1.4\cos x`, options: { visible: false } },
      {
        latex: String.raw`\frac{1+\operatorname{sgn}\left(D\left(s\right)\right)}{2}\left(2u+1.4v\cos s,0.6u+1.4v\sin s\right)`,
        options: { color: BLUE, opacity: 0.5, ...rng(UNIT) },
      },
      {
        latex: String.raw`\frac{1-\operatorname{sgn}\left(D\left(s\right)\right)}{2}\left(2u+1.4v\cos s,0.6u+1.4v\sin s\right)`,
        options: { color: RED, opacity: 0.5, ...rng(UNIT) },
      },
      { latex: String.raw`\vec{u}=\left(2,0.6\right)`, options: { color: GRAY } },
      { latex: String.raw`\vec{v}=\left(1.4\cos s,1.4\sin s\right)`, options: { color: GREEN } },
      { latex: String.raw`\left(3+t,D\left(t\right)\right)`, options: { color: GRAY, ...rng(TWO_PI) } },
      { latex: String.raw`\left(3+s,D\left(s\right)\right)`, options: { color: GREEN } },
    ],
  },
  {
    label: '固有の向きが 2 本から 1 本へ — 行列 (−1 1; 0 −c) の c を 1 に近づけると、2 本の直線が重なり、流れがその 1 本に沿って曲がり込む（c を ▶）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 3, xy: [-3.4, 3.4, -2.4, 2.4] },
    items: [
      { latex: 'c=2.5', param: 'c', options: slider(1, 3) },
      { latex: "x'=-x+y,\\ y'=-cy", options: { color: BLUE, lineWidth: 1.5, ode: { init: ['[-3,-1.5,0,1.5,3]', '[-2.2,2.2]'] } } },
      { latex: 'y=0', options: { color: GREEN, lineWidth: 3 } },
      { latex: String.raw`y=\left(1-c\right)x`, options: { color: RED, lineWidth: 3 } },
    ],
  },
  {
    label: 'ほとんど潰れた方程式に「小さい解がよい」という罰を足す — 罰 s を上げると、遠くへ飛んだ解が原点へ戻る道は、誤差の楕円と円が接する点の跡（s を ▶）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 4, xy: [-3.2, 5.2, -3.2, 2.8] },
    items: [
      { latex: 's=0.3', param: 's', options: slider(0, 2) },
      { latex: String.raw`X\left(k\right)=\frac{1+3k}{k^2+5.25k+0.25}`, options: { visible: false } },
      { latex: String.raw`Y\left(k\right)=\frac{3.5k-0.5}{k^2+5.25k+0.25}`, options: { visible: false } },
      { latex: String.raw`E\left(x,y\right)=\left(x+y-2\right)^2+\left(x+1.5y-1\right)^2`, options: { visible: false } },
      { latex: String.raw`\left(X\left(t^2\right),Y\left(t^2\right)\right)`, options: { color: GRAY, lineWidth: 3, ...rng(['0', '8']) } },
      { latex: String.raw`E\left(X\left(s^2\right),Y\left(s^2\right)\right)=E\left(x,y\right)`, options: { color: BLUE } },
      { latex: String.raw`x^2+y^2=X\left(s^2\right)^2+Y\left(s^2\right)^2`, options: { color: GREEN } },
      { latex: String.raw`\left(X\left(s^2\right),Y\left(s^2\right)\right)`, options: { color: RED } },
    ],
  },
  {
    label: '横にずらすと法線は別の写り方をする — 円の法線をそのまま写した針（橙）は斜めに倒れ、逆行列の転置で写した針（緑）は縁に直角のまま（k を ▶）',
    flat: true,
    openFolder: true,
    play: 'k',
    view: { dims: 3, half: 2.5, xy: [-3.4, 3.4, -2.1, 2.1] },
    items: [
      { latex: 'k=0.8', param: 'k', options: slider(0, 1.5) },
      { latex: String.raw`\left(\cos t,\sin t\right)`, options: { color: GRAY, lineWidth: 1.5, ...rng(TWO_PI) } },
      { latex: String.raw`\left(\cos t+k\sin t,\sin t\right)`, options: { color: BLUE, lineWidth: 4, ...rng(TWO_PI) } },
      { latex: String.raw`a\left(t\right)=\frac{\pi}{8}\left\lfloor t\right\rfloor`, options: { visible: false } },
      { latex: String.raw`r\left(t\right)=1+0.6\left(t-\left\lfloor t\right\rfloor\right)`, options: { visible: false } },
      {
        latex: String.raw`\left(r\left(t\right)\left(\cos a\left(t\right)+k\sin a\left(t\right)\right),r\left(t\right)\sin a\left(t\right)\right)`,
        options: { color: ORANGE, lineWidth: 2, ...rng(['0', '16']) },
      },
      {
        latex: String.raw`\left(r\left(t\right)\cos a\left(t\right)+k\sin a\left(t\right),r\left(t\right)\sin a\left(t\right)-k\left(r\left(t\right)-1\right)\cos a\left(t\right)\right)`,
        options: { color: GREEN, lineWidth: 3, ...rng(['0', '16']) },
      },
    ],
  },
  {
    label: '行列の指数は「少しずつ掛ける」の行き先 — 時間 3 を n 回に分けて 1 + 3A/n を掛けた折れ線が、n を増やすとなめらかな渦に近づく（n を ▶）',
    flat: true,
    openFolder: true,
    play: 'n',
    view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.6, 2.6] },
    items: [
      { latex: 'n=12', param: 'n', options: slider(6, 60, 1) },
      { latex: String.raw`M=\begin{pmatrix}1-\frac{0.9}{n}&-\frac{6}{n}\\\frac{6}{n}&1-\frac{0.9}{n}\end{pmatrix}`, options: { visible: false } },
      { latex: String.raw`2e^{-0.3t}\left(\cos2t,\sin2t\right)`, options: { color: BLUE, ...rng(['0', '3']) } },
      { latex: String.raw`\operatorname{orbit}\left(M,\left(2,0\right),n\right)`, options: { color: RED } },
      { latex: String.raw`2e^{-0.9}\left(\cos6,\sin6\right)`, options: { color: GREEN } },
    ],
  },
]

// ---- 対称性と群 ----
export const FV16C_SYMMETRY: Sample[] = [
  {
    label: '12 の目盛りを k ずつ進む — 0 時から出た赤い輪は、k = 5 なら全部を回り、k = 4 なら 3 つだけで戻る。残りも同じ形の輪に分かれる（k を ▶）',
    flat: true,
    openFolder: true,
    play: 'k',
    view: { dims: 3, half: 1.4, xy: [-1.7, 1.7, -1.3, 1.3] },
    items: [
      { latex: 'k=4', param: 'k', options: slider(1, 11, 1) },
      { latex: String.raw`P\left(n\right)=\left(\sin\frac{\pi n}{6},\cos\frac{\pi n}{6}\right)`, options: { visible: false } },
      {
        latex: String.raw`L\left(n,t\right)=\left(1-t\right)P\left(n\right)+tP\left(n+k\right)`,
        options: { visible: false },
      },
      {
        latex: String.raw`L\left(k\left\lfloor t\right\rfloor,t-\left\lfloor t\right\rfloor\right)`,
        options: { color: RED, lineWidth: 5, ...rng(['0', String.raw`\frac{12}{\gcd\left(k,12\right)}-0.001`]) },
      },
      {
        latex: String.raw`\frac{1}{\operatorname{sgn}\left(\operatorname{mod}\left(\left\lfloor t\right\rfloor,\gcd\left(k,12\right)\right)\right)}L\left(\left\lfloor t\right\rfloor,t-\left\lfloor t\right\rfloor\right)`,
        options: { color: BLUE, lineWidth: 2, ...rng(['0', '11.999']) },
      },
      { latex: String.raw`e^{\frac{\pi i}{6}\left[0,1,\ldots,11\right]}`, options: { color: GRAY, lineWidth: 6 } },
    ],
  },
  {
    label: '2 枚の鏡に続けて映すと回転になる — 灰色の形を横の鏡（青）、角 c の鏡（赤）の順に映すと、鏡の角の 2 倍だけ回した形になる（c を ▶）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 2, xy: [-2.6, 2.6, -1.95, 1.95] },
    items: [
      { latex: 'c=0.8', param: 'c', options: slider(0, 3.14) },
      { latex: 'y=0', options: { color: BLUE, lineWidth: 1.5 } },
      { latex: String.raw`y\cos c=x\sin c`, options: { color: RED, lineWidth: 1.5 } },
      { latex: String.raw`\left(1+0.7u,0.1+0.4uv\right)`, options: { color: GRAY, ...rng(UNIT) } },
      { latex: String.raw`\left(1+0.7v,-0.1-0.4uv\right)`, options: { color: BLUE, ...rng(UNIT) } },
      {
        latex: String.raw`\left(\left(1+0.7u\right)\cos2c-\left(0.1+0.4uv\right)\sin2c,\left(1+0.7u\right)\sin2c+\left(0.1+0.4uv\right)\cos2c\right)`,
        options: { color: RED, ...rng(UNIT) },
      },
      { latex: String.raw`0.8\left(\cos\left(2ct\right),\sin\left(2ct\right)\right)`, options: { color: GREEN, ...rng(UNIT) } },
    ],
  },
]

// ---- 代数曲線と特異点 ----
export const FV16C_ALGEBRAIC: Sample[] = [
  {
    label: '2 つの楕円を混ぜる — 混ぜ方 s を変えると、楕円 → 円 → 平行な 2 直線 → 双曲線と形が変わっても、4 つの交点（赤）はいつも曲線の上（s を ▶）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.6, 2.6] },
    items: [
      { latex: 's=0.5', param: 's', options: slider(-1, 2) },
      { latex: String.raw`\frac{x^2}{4}+y^2=1`, options: { color: GRAY } },
      { latex: String.raw`x^2+\frac{y^2}{4}=1`, options: { color: GRAY } },
      {
        latex: String.raw`\left(1-s\right)\left(\frac{x^2}{4}+y^2-1\right)+s\left(x^2+\frac{y^2}{4}-1\right)=0`,
        options: { color: BLUE, lineWidth: 4 },
      },
      { latex: String.raw`\frac{2}{\sqrt5}\left(\left[-1,1\right],\left[-1,1\right]\right)`, options: { color: RED } },
    ],
  },
  {
    label: '直線を対数の目盛りで見る — 1 + x + y = 0 の複素数の点は 3 本足の太った形で、目盛りの倍率 h を上げると 3 本の半直線（赤）に細る（h を ▶）',
    flat: true,
    openFolder: true,
    play: 'h',
    view: { dims: 3, half: 4, xy: [-4.4, 4.4, -3.3, 3.3] },
    items: [
      { latex: 'h=1', param: 'h', options: slider(0.5, 5) },
      { latex: String.raw`\left\{\left(x,y\right)\mid e^{hx}+e^{hy}\ge1,e^{hx}\le1+e^{hy},e^{hy}\le1+e^{hx}\right\}`, options: { color: BLUE } },
      { latex: String.raw`\left(-t,0\right)`, options: { color: RED, lineWidth: 3, ...rng(['0', '6']) } },
      { latex: String.raw`\left(0,-t\right)`, options: { color: RED, lineWidth: 3, ...rng(['0', '6']) } },
      { latex: String.raw`\left(t,t\right)`, options: { color: RED, lineWidth: 3, ...rng(['0', '6']) } },
    ],
  },
  {
    label: '曲線の上で点を足す — P（青）と Q（緑）を通る直線がぶつかる 3 つ目の点を、上下に折り返すと P + Q（赤）。Q が P に重なると接線（c を ▶）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 4, xy: [-4, 5.6, -3.6, 3.6] },
    items: [
      { latex: 'c=-1.2', param: 'c', options: slider(-1.7, 2.5) },
      { latex: 'y^2=x^3-2x+2', options: { color: GRAY, lineWidth: 3 } },
      { latex: String.raw`f\left(x\right)=\sqrt{x^3-2x+2}`, options: { visible: false } },
      { latex: String.raw`g\left(x\right)=\frac{x^2+x-1}{f\left(x\right)+1}`, options: { visible: false } },
      { latex: String.raw`y=1+g\left(c\right)\left(x-1\right)`, options: { color: ORANGE } },
      {
        latex: String.raw`\left(g\left(c\right)^2-1-c,t\left(1+g\left(c\right)\left(g\left(c\right)^2-2-c\right)\right)\right)`,
        options: { color: GRAY, lineWidth: 1.5, ...rng(['-1', '1']) },
      },
      { latex: String.raw`\left(1,1\right)`, options: { color: BLUE } },
      { latex: String.raw`\left(c,f\left(c\right)\right)`, options: { color: GREEN } },
      { latex: String.raw`\left(g\left(c\right)^2-1-c,1+g\left(c\right)\left(g\left(c\right)^2-2-c\right)\right)`, options: { color: ORANGE } },
      { latex: String.raw`\left(g\left(c\right)^2-1-c,-1-g\left(c\right)\left(g\left(c\right)^2-2-c\right)\right)`, options: { color: RED } },
    ],
  },
]

// ---- 位相幾何 ----
export const FV16C_TOPOLOGY: Sample[] = [
  {
    label: '3 枚重ねの輪を上っていく — 下の円を 1 周しても上の輪では違う場所に着き、3 周（s = 6π）で元に戻る。出発点は 3 か所（s を ▶）',
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 1.7 },
    items: [
      { latex: 's=5', param: 's', options: slider(0.01, 18.84) },
      { latex: String.raw`\left(\cos t,\sin t,-1.4\right)`, options: { color: GRAY, ...rng(TWO_PI) } },
      { latex: String.raw`\left(\cos t,\sin t,0.8\sin\frac t3\right)`, options: { color: BLUE, lineWidth: 6, ...rng(['0', 's']) } },
      { latex: String.raw`\left(\cos t,\sin t,0.8\sin\frac t3\right)`, options: { color: GRAY, ...rng(['0', String.raw`6\pi`]) } },
      { latex: String.raw`\left(\cos s,\sin s,0.8\sin\frac{s+2\pi\left[0,1,2\right]}{3}\right)`, options: { color: ORANGE } },
      { latex: String.raw`\left(\cos s,\sin s,0.8\sin\frac s3\right)`, options: { color: RED } },
      { latex: String.raw`\left(\cos s,\sin s,-1.4\right)`, options: { color: RED } },
      { latex: String.raw`\left(\cos s,\sin s,-1.4+t\left(1.4+0.8\sin\frac{s+4\pi}{3}\right)\right)`, options: { color: GRAY, lineWidth: 1.5, ...rng(UNIT) } },
    ],
  },
  {
    label: '帯の上で矢印を 1 周運ぶ — 筒（右）では同じ向きで戻るが、半回転ねじった帯（左）では裏返しになって戻る（s を ▶）',
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 3.1 },
    items: [
      { latex: 's=6.28', param: 's', options: slider(0.01, 6.28) },
      {
        latex: String.raw`\left(\left(1+v\cos\frac u2\right)\cos u-1.55,\left(1+v\cos\frac u2\right)\sin u,v\sin\frac u2\right)`,
        options: { color: BLUE, opacity: 0.4, ...rng(UNIT, TWO_PI, ['-0.4', '0.4']) },
      },
      { latex: String.raw`\left(\cos u+1.55,\sin u,v\right)`, options: { color: GREEN, opacity: 0.4, ...rng(UNIT, TWO_PI, ['-0.4', '0.4']) } },
      {
        latex: String.raw`W\left(a,t\right)=\left(\cos a+0.5t\sin\frac a2\cos a-1.55,\sin a+0.5t\sin\frac a2\sin a,-0.5t\cos\frac a2\right)`,
        options: { visible: false },
      },
      { latex: String.raw`C\left(a,t\right)=\left(\left(1+0.5t\right)\cos a+1.55,\left(1+0.5t\right)\sin a,0\right)`, options: { visible: false } },
      { latex: String.raw`W\left(\frac{s}{12}\left\lfloor t\right\rfloor,t-\left\lfloor t\right\rfloor\right)`, options: { color: GRAY, lineWidth: 2, ...rng(['0', '12']) } },
      { latex: String.raw`C\left(\frac{s}{12}\left\lfloor t\right\rfloor,t-\left\lfloor t\right\rfloor\right)`, options: { color: GRAY, lineWidth: 2, ...rng(['0', '12']) } },
      { latex: String.raw`W\left(s,t\right)`, options: { color: RED, lineWidth: 6, ...rng(UNIT) } },
      { latex: String.raw`C\left(s,t\right)`, options: { color: RED, lineWidth: 6, ...rng(UNIT) } },
      { latex: String.raw`\left[W\left(s,1\right),C\left(s,1\right)\right]`, options: { color: RED, lineWidth: 8 } },
    ],
  },
  {
    label: '点を太らせて穴を見つける — 半径 q を上げると、円板が触れて辺ができ（0.59）、輪の穴が生まれ、q = 1 で真ん中がふさがって穴が消える（q を ▶）',
    flat: true,
    openFolder: true,
    play: 'q',
    view: { dims: 3, half: 2.4, xy: [-2.9, 2.9, -2.2, 2.2] },
    items: [
      { latex: 'q=0.7', param: 'q', options: slider(0.1, 1.15) },
      { latex: String.raw`c\left(k\right)=\cos\frac{\left(4k+5\right)\pi}{10}`, options: { visible: false } },
      { latex: String.raw`d\left(k\right)=\sin\frac{\left(4k+5\right)\pi}{10}`, options: { visible: false } },
      {
        latex: String.raw`\min\left(${[0, 1, 2, 3, 4].map((k) => String.raw`\left(x-c\left(${k}\right)\right)^2+\left(y-d\left(${k}\right)\right)^2`).join(',')}\right)\le q^2`,
        options: { color: BLUE, opacity: 0.3 },
      },
      {
        latex: String.raw`H\left(k,m,r,t\right)=\left(c\left(k\right),d\left(k\right)\right)+t\mathbf{1}_{\left[r,9\right]}\left(q\right)\left(c\left(k+m\right)-c\left(k\right),d\left(k+m\right)-d\left(k\right)\right)`,
        options: { visible: false },
      },
      { latex: String.raw`H\left(\left\lfloor t\right\rfloor,1,0.588,t-\left\lfloor t\right\rfloor\right)`, options: { color: RED, lineWidth: 4, ...rng(['0', '5']) } },
      { latex: String.raw`H\left(\left\lfloor t\right\rfloor,2,0.951,t-\left\lfloor t\right\rfloor\right)`, options: { color: ORANGE, lineWidth: 3, ...rng(['0', '5']) } },
      { latex: String.raw`ie^{\frac{2\pi i}{5}\left[0,1,2,3,4\right]}`, options: { color: RED } },
    ],
  },
  {
    label: '縮む輪と縮まない輪 — 球の上の輪はずらしていくと 1 点に縮むが、ドーナツの穴を回る輪はどこへずらしても穴より小さくならない（s を ▶）',
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 2.8 },
    items: [
      { latex: 's=0.4', param: 's', options: slider(0, 1) },
      {
        latex: String.raw`\left(1.2\cos u\cos v-1.7,1.2\sin u\cos v,1.2\sin v\right)`,
        options: { color: BLUE, opacity: 0.35, ...rng(UNIT, TWO_PI, [String.raw`-\pi/2`, String.raw`\pi/2`]) },
      },
      {
        latex: String.raw`\left(\left(1+0.5\cos v\right)\cos u+1.55,\left(1+0.5\cos v\right)\sin u,0.5\sin v\right)`,
        options: { color: GREEN, opacity: 0.35, ...rng(UNIT, TWO_PI, TWO_PI) },
      },
      {
        latex: String.raw`\left(1.22\cos\frac{\pi s}{2}\cos t-1.7,1.22\cos\frac{\pi s}{2}\sin t,1.22\sin\frac{\pi s}{2}\right)`,
        options: { color: RED, lineWidth: 6, ...rng(TWO_PI) },
      },
      {
        latex: String.raw`\left(\left(1+0.52\cos\left(\pi s\right)\right)\cos t+1.6,\left(1+0.52\cos\left(\pi s\right)\right)\sin t,0.52\sin\left(\pi s\right)\right)`,
        options: { color: RED, lineWidth: 6, ...rng(TWO_PI) },
      },
    ],
  },
]

// ---- 関係と写像 ----
export const FV16C_RELATION: Sample[] = [
  {
    label: '6 で割った余りを k 倍する — 左の x と右の kx を結ぶと、k = 1, 5 なら 1 対 1 で全部に届き、ほかの k では重なって届かない数が残る（k を ▶）',
    flat: true,
    openFolder: true,
    play: 'k',
    view: { dims: 3, half: 4, xy: [-1.5, 7.5, -0.8, 5.8] },
    items: [
      { latex: 'k=2', param: 'k', options: slider(0, 5, 1) },
      {
        latex: String.raw`G\left(n,t\right)=\left(6t,\left(1-t\right)n+t\operatorname{mod}\left(kn,6\right)\right)`,
        options: { visible: false },
      },
      { latex: String.raw`G\left(\left\lfloor t\right\rfloor,t-\left\lfloor t\right\rfloor\right)`, options: { color: BLUE, ...rng(['0', '5.999']) } },
      { latex: String.raw`\left(\left[0,6\right],\left[0,1,2,3,4,5\right]\right)`, options: { color: GRAY } },
      { latex: String.raw`\left(6,\operatorname{mod}\left(k\left[0,1,2,3,4,5\right],6\right)\right)`, options: { color: RED, lineWidth: 8 } },
    ],
  },
  {
    label: '交わらない区間の像が重なる — y = x² で写すと、A（青）と B（緑）が離れていても像は重なり、f[A ∩ B]（赤）とは違う（b を ▶）',
    flat: true,
    openFolder: true,
    play: 'b',
    view: { dims: 3, half: 2.5, xy: [-2.8, 2.8, -0.6, 3.6] },
    items: [
      { latex: 'b=0.6', param: 'b', options: slider(-1.6, 0.8) },
      { latex: 'y=x^2', options: { color: GRAY, lineWidth: 1.5 } },
      { latex: String.raw`\left(t,0\right)`, options: { color: BLUE, lineWidth: 8, ...rng(['-1.5', '-0.5']) } },
      { latex: String.raw`\left(t,-0.15\right)`, options: { color: GREEN, lineWidth: 8, ...rng(['b', 'b+1']) } },
      { latex: String.raw`\left(-0.15,t^2\right)`, options: { color: BLUE, lineWidth: 8, ...rng(['-1.5', '-0.5']) } },
      { latex: String.raw`\left(0.15,t^2\right)`, options: { color: GREEN, lineWidth: 8, ...rng(['b', 'b+1']) } },
      {
        latex: String.raw`W\left(x\right)=\max\left(-1.5,b\right)+x\left(\sqrt{\min\left(-0.5,b+1\right)-\max\left(-1.5,b\right)}\right)^2`,
        options: { visible: false },
      },
      { latex: String.raw`\left(0,W\left(t\right)^2\right)`, options: { color: RED, lineWidth: 8, ...rng(UNIT) } },
    ],
  },
]

// ---- 論理 ----
export const FV16C_LOGIC: Sample[] = [
  {
    label: '「すべての」は共通部分、「ある」は和 — 少しずつずらした 5 枚の円板の、どれかに入る所（青）は広がり、全部に入る所（赤）は s > 2 で消える（s を ▶）',
    flat: true,
    openFolder: true,
    play: 's',
    view: { dims: 3, half: 2.5, xy: [-1.6, 4.2, -2.1, 2.1] },
    items: [
      { latex: 's=1.2', param: 's', options: slider(0, 2.4) },
      {
        latex: String.raw`\bigcup_{k=0}^{4}\left\{\left(x,y\right)\mid\left(x-\frac{ks}{4}\right)^2+y^2\le1\right\}`,
        options: { color: BLUE, opacity: 0.25 },
      },
      {
        latex: String.raw`\bigcap_{k=0}^{4}\left\{\left(x,y\right)\mid\left(x-\frac{ks}{4}\right)^2+y^2\le1\right\}`,
        options: { color: RED },
      },
      { latex: String.raw`\left(\frac s4\left[0,1,2,3,4\right]+\cos t,\sin t\right)`, options: { color: GRAY, lineWidth: 1.5, ...rng(TWO_PI) } },
    ],
  },
  {
    label: '「P ならば Q」は包含のこと — 円板 P（橙の縁）が円板 Q（灰色の縁）からはみ出した所だけが偽。P が Q に入りきると、平面の全部で成り立つ（c を ▶）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 3, xy: [-3.6, 4.4, -3, 3] },
    items: [
      { latex: 'c=2', param: 'c', options: slider(0, 3) },
      {
        latex: String.raw`\left(\left(x-c\right)^2+y^2\le1\right)\Rightarrow\left(x^2+y^2\le4\right)`,
        options: { color: BLUE, opacity: 0.3 },
      },
      { latex: String.raw`\left(c+\cos t,\sin t\right)`, options: { color: ORANGE, lineWidth: 3, ...rng(TWO_PI) } },
      { latex: String.raw`\left(2\cos t,2\sin t\right)`, options: { color: GRAY, lineWidth: 3, ...rng(TWO_PI) } },
    ],
  },
  {
    label: 'いつも 1 の「A または A でない」が一瞬 0 に落ちる — 否定が d だけ遅れて届くから（上から A・遅れた否定・その「または」。d を ▶）',
    flat: true,
    openFolder: true,
    play: 'd',
    view: { dims: 3, half: 5, xy: [-0.6, 10.4, -0.6, 7.2] },
    items: [
      { latex: 'd=0.8', param: 'd', options: slider(0, 1.8) },
      { latex: String.raw`A\left(x\right)=\mathbf{1}_{\left[1,4\right]}\left(x\right)+\mathbf{1}_{\left[6,8.2\right]}\left(x\right)`, options: { visible: false } },
      { latex: String.raw`y=5.2+A\left(x\right)`, options: { color: BLUE, lineWidth: 4 } },
      { latex: String.raw`y=2.8+1-A\left(x-d\right)`, options: { color: GREEN, lineWidth: 4 } },
      { latex: String.raw`y=0.4+\max\left(A\left(x\right),1-A\left(x-d\right)\right)`, options: { color: RED, lineWidth: 4 } },
    ],
  },
  {
    label: '1 本の直線が「または」にも「かつ」にもなる — x + y ≥ c が真になる角（赤）は、c ≤ 1 なら 3 つ、1 を超えると (1, 1) だけ（c を ▶）',
    flat: true,
    openFolder: true,
    play: 'c',
    view: { dims: 3, half: 1.5, xy: [-0.9, 1.9, -0.6, 1.6] },
    items: [
      { latex: 'c=0.6', param: 'c', options: slider(0.1, 1.9) },
      { latex: String.raw`x+y\ge c`, options: { color: BLUE, opacity: 0.25 } },
      { latex: String.raw`\frac{e^{\frac{\pi i}{2}\left[0,1\right]}}{\mathbf{1}_{\left[0,1\right]}\left(c\right)}`, options: { color: RED, lineWidth: 8 } },
      { latex: String.raw`\left(1,1\right)`, options: { color: RED, lineWidth: 8 } },
      { latex: String.raw`\left[0,1,i\right]`, options: { color: GRAY, lineWidth: 8 } },
    ],
  },
]
