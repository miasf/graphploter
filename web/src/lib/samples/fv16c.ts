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
    label: '行列式と符号付き面積（ベクトルの回転と符号の変化）',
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
    label: '線形系の退化結節点（2 つの固有方向の一致）',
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
    label: 'リッジ回帰と解の軌跡（ティホノフ正則化）',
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
    label: '法線ベクトルの変換（逆行列の転置とせん断）',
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
    label: '行列の指数関数とオイラー法（(I + 3A/n)ⁿ の極限）',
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
    label: '12 点の星形多角形と最大公約数',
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
    label: '2 回の鏡映の合成（鏡の角の 2 倍の回転）',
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
    label: '二次曲線束（2 つの楕円の 4 交点を通る曲線）',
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
    label: 'アメーバのトロピカル極限（直線 1 + x + y = 0）',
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
    label: '楕円曲線の点の和 P + Q の作図',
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
    label: '円周の 3 重被覆（道の持ち上げ）',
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
    label: 'メビウスの帯の向き付け不可能性（法ベクトル）',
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
    label: 'パーシステントホモロジー（円板の半径と穴）',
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
    label: '単連結性（球面とトーラスの閉曲線の比較）',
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
        latex: String.raw`\left(\left(1+0.52\cos\left(\pi s\right)\right)\cos t+1.55,\left(1+0.52\cos\left(\pi s\right)\right)\sin t,0.52\sin\left(\pi s\right)\right)`,
        options: { color: RED, lineWidth: 6, ...rng(TWO_PI) },
      },
    ],
  },
]

// ---- 関係と写像 ----
export const FV16C_RELATION: Sample[] = [
  {
    label: '6 を法とする掛け算と全単射（x ↦ kx）',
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
    label: '交わらない区間の像の重なり（x² による像）',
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
    label: '集合族の和集合と共通部分（5 枚の円板）',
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
    label: '含意と包含関係（P ⇒ Q と P ⊆ Q）',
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
    label: '信号の遅延と排中律（A ∨ ¬A の値）',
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
    label: 'しきい値関数（直線で表す論理和と論理積）',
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
