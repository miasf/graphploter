// 最近読めるようになった書き方のサンプル: 変数の宣言・体の拡大・写像で生成した群・写像を全部動かした値・積分方程式・番号つきの作用素・関数の階段図。
// 答えは手で確かめられる形だけ。どの行も、教科書に書く形のまま（回り道の書き換えをしない）
import type { SampleGroup, SampleItem } from '../samples.ts'
import { BLUE, GRAY, GREEN, ORANGE, PURPLE, RED, hidden, knob } from './live.ts'

const R = String.raw
const row = (latex: string, options: SampleItem['options'] = {}): SampleItem => ({ latex, options })
const thin = { color: GRAY, lineWidth: 1.5 }
const dot = (color: string) => ({ color, lineWidth: 8 })

/** 見えていない座標 w を lo〜hi で動かした、通過範囲の面 */
const swept = (color: string, lo: string, hi: string): SampleItem['options'] => ({
  color, opacity: 1, hidden: { mode: 'stack', count: 5, colormap: 'viridis', opacity: 'flat', density: 0.5 }, ranges: { w: [lo, hi] },
})

export const DECLARED: SampleGroup = {
  field: '高次元',
  title: '変数の宣言と定義域',
  samples: [
    {
      label: '複素数平面 ℂ² の円 x² + y² = c（曲面としての表示）',
      openFolder: true,
      items: [
        row(R`\left(x,y\right)\in\mathbb C^2`),
        knob('c', 1, -2, 2, 0.05),
        row('x^2+y^2=c', swept(BLUE, '-2', '2')),
      ],
      view: { dims: 4, half: 2.4, perspective: 0 },
    },
    {
      label: '複素数の放物線 y = x² + c（実部のグラフ）',
      openFolder: true,
      items: [
        row(R`\left(x,y\right)\in\mathbb C^2`),
        knob('c', 0, -1.5, 1.5, 0.05),
        row('y=x^2+c', swept(ORANGE, '-3', '3')),
      ],
      view: { dims: 4, half: 2.4, perspective: 0 },
    },
    {
      label: 'ℂ × ℝ の回転放物面と平面の交線',
      openFolder: true,
      items: [
        row(R`\left(z,u\right)\in\mathbb C\times\mathbb R`),
        knob('a', 0.5, -1, 1, 0.05),
        row(R`u=\left|z\right|^2`, { color: BLUE, opacity: 0.55 }),
        row(R`u=2a\operatorname{Re}z+1`, { color: ORANGE, opacity: 0.45 }),
        row(R`u=\left|z\right|^2,\ \left|z-a\right|^2=1+a^2`, { color: RED, lineWidth: 5 }),
      ],
      view: { dims: 3, half: 3.2 },
    },
    {
      label: 'ℂ³ の二次曲面 Z₁² + Z₂² + Z₃² = c の断面',
      openFolder: true,
      items: [
        row(R`Z\in\mathbb C^3`),
        knob('c', 1, -1, 2, 0.05),
        row(R`\sum_{j=1}^{3}Z_j^2=c`, { color: PURPLE, lineWidth: 5 }),
      ],
      view: { dims: 6, half: 2.4, perspective: 0 },
    },
    {
      label: 'ℝ⁵ の連立方程式の解集合（3 本の等式と曲面）',
      openFolder: true,
      items: [
        row(R`\left(x,y,z,u,v\right)\in\mathbb R^5`),
        knob('k', 1, 0.2, 2, 0.05),
        row('x=u^2', { color: ORANGE, visible: false }),
        row('y=v^2', { color: GREEN, visible: false }),
        row('z=u+kv', { color: PURPLE, visible: false }),
        row(R`\begin{cases}x=u^2\\ y=v^2\\ z=u+kv\end{cases}`, { ...swept(BLUE, '-1.5', '1.5'), ranges: { w: ['-1.5', '1.5'], w2: ['-1.5', '1.5'] } }),
      ],
      view: { dims: 5, half: 2.6, perspective: 0 },
    },
    {
      label: '双曲放物面の媒介変数表示 (a, b, kab)',
      openFolder: true,
      items: [
        row(R`\left(a,b\right)\in\mathbb R^2`),
        knob('k', 0.6, -1, 1, 0.05),
        row(R`\left(a,b,kab\right)`, { color: GREEN }),
      ],
      view: { dims: 3, half: 2.4 },
    },
    {
      label: '成分 u₁, u₂ を媒介変数にした曲面',
      openFolder: true,
      items: [
        knob('k', 1, -2, 3, 0.05),
        row(R`\left(u_1,u_2,u_1^3-ku_1u_2^2\right)`, { color: PURPLE }),
        row(R`u\in\left[-1,1\right]^2`),
      ],
      view: { dims: 3, half: 1.5 },
    },
    {
      label: '4 つの球面の共通点（面・円・2 点・1 点）',
      openFolder: true,
      items: [
        knob('p', 0.5, -0.8, 0.8, 0.05),
        knob('d', 0, -0.4, 1, 0.05),
        row('x^2+y^2+z^2=p^2+1', { color: ORANGE, opacity: 0.25 }),
        row(R`x^2+y^2+z^2=p^2+1,\ \left(x-2\right)^2+y^2+z^2=\left(p-2\right)^2+1`, { color: BLUE, lineWidth: 2.5 }),
        row(R`x^2+y^2+z^2=p^2+1,\ x^2+\left(y-2\right)^2+z^2=p^2+5`, { color: GREEN, lineWidth: 2.5 }),
        row(R`x^2+y^2+z^2=p^2+1,\ x^2+y^2+\left(z-2\right)^2=p^2+1+d`, { color: PURPLE, lineWidth: 2.5 }),
        row(R`x^2+y^2+z^2=p^2+1,\ \left(x-2\right)^2+y^2+z^2=\left(p-2\right)^2+1,\ x^2+\left(y-2\right)^2+z^2=p^2+5,\ x^2+y^2+\left(z-2\right)^2=p^2+1+d`, { color: RED, lineWidth: 16 }),
      ],
      view: { dims: 3, half: 1.5 },
    },
    {
      label: '整数と実数の組 ℤ × ℝ の放物線',
      flat: true,
      openFolder: true,
      items: [
        row(R`\left(n,x\right)\in\mathbb Z\times\mathbb R`),
        knob('c', 0, -3, 3, 0.1),
        row('x^2=n+c', dot(RED)),
      ],
      view: { dims: 3, half: 6, xy: [-5.5, 5.5, -3.6, 9.4] },
    },
  ],
}

export const BUILT: SampleGroup = {
  field: '式と計算',
  title: '体の拡大と群の構成',
  samples: [
    {
      label: '体の拡大 ℚ(√2, √3) と次数',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        row(R`L=\mathbb Q\left(\sqrt2,\sqrt3\right)`, { color: BLUE }),
        row(R`\left[L:\mathbb Q\right]=4`),
        row(R`\sqrt6\in L`, { color: GREEN }),
        row(R`\sqrt5\in L`, { color: RED }),
        row(R`\frac1{\sqrt2+\sqrt3}\in L`, { color: GREEN }),
      ],
    },
    {
      label: '単拡大と次数の連鎖律（ℚ(√2 + √3)）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        row(R`K=\mathbb Q\left(\sqrt2\right)`, { color: ORANGE }),
        row(R`L=\mathbb Q\left(\sqrt2,\sqrt3\right)`, { color: BLUE }),
        row(R`\mathbb Q\left(\sqrt2+\sqrt3\right)=L`, { color: GREEN }),
        row('K=L', { color: RED }),
        row(R`\left[L:K\right]\left[K:\mathbb Q\right]=\left[L:\mathbb Q\right]`, { color: GREEN }),
      ],
    },
    {
      label: '体の自己同型（ℚ(√2) の共役写像）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        knob('p', 2, -3, 3, 1),
        knob('q', 1, -3, 3, 1),
        row(R`\sigma\left(a+b\sqrt2\right)=a-b\sqrt2`, { color: BLUE }),
        row(R`\left(p+q\sqrt2,\sigma\left(p+q\sqrt2\right)\right)`, dot(RED)),
        row('xy=p^2-2q^2', { color: GRAY, lineWidth: 2 }),
        row(R`\forall u,v\in\mathbb Q\left(\sqrt2\right),\ \sigma\left(u+v\right)=\sigma\left(u\right)+\sigma\left(v\right)`, { color: GREEN }),
        row(R`\forall u,v\in\mathbb Q\left(\sqrt2\right),\ \sigma\left(uv\right)=\sigma\left(u\right)\sigma\left(v\right)`, { color: GREEN }),
      ],
    },
    {
      label: '加法を保ち乗法を保たない写像（√2 の係数の 2 倍）',
      flat: true,
      openFolder: true,
      items: [
        knob('p', 1, -1.5, 1.5, 0.5),
        knob('q', 0.5, -1, 1, 0.5),
        row(R`\tau\left(a+b\sqrt2\right)=a+2b\sqrt2`, hidden),
        row(R`\left(\left(p+q\sqrt2\right)^2,\tau\left(\left(p+q\sqrt2\right)^2\right)\right)`, dot(GREEN)),
        row(R`\left(\left(p+q\sqrt2\right)^2,\tau\left(p+q\sqrt2\right)^2\right)`, dot(RED)),
        row(R`\forall u,v\in\mathbb Q\left(\sqrt2\right),\ \tau\left(u+v\right)=\tau\left(u\right)+\tau\left(v\right)`, { color: GREEN }),
        row(R`\forall u,v\in\mathbb Q\left(\sqrt2\right),\ \tau\left(uv\right)=\tau\left(u\right)\tau\left(v\right)`, { color: RED }),
      ],
      view: { dims: 3, half: 6, xy: [-3, 9, -1.5, 9] },
    },
    {
      label: '二面体群の作用と軌道・固定群定理（位数 8）',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 2, -3, 3, 0.1),
        knob('b', 1, -3, 3, 0.1),
        row(R`r\left(x,y\right)=\left(-y,x\right)`, hidden),
        row(R`s\left(x,y\right)=\left(x,-y\right)`, hidden),
        row(R`G=\left\langle r,s\right\rangle`, { color: PURPLE }),
        row(R`\left|G\right|`),
        row(R`O\left(p\right)=\left\{g\left(p\right)\mid g\in G\right\}`, hidden),
        row(R`O\left(\left(a,b\right)\right)`, dot(BLUE)),
        row(R`\left(a,b\right)`, dot(RED)),
      ],
      view: { dims: 3, half: 3.6 },
    },
    {
      label: '立方体の対称群と軌道（位数 48）',
      openFolder: true,
      items: [
        knob('a', 2, 0, 3, 0.1),
        knob('b', 1.2, 0, 3, 0.1),
        knob('c', 0.5, 0, 3, 0.1),
        row(R`r\left(x,y,z\right)=\left(y,z,x\right)`, hidden),
        row(R`s\left(x,y,z\right)=\left(y,x,z\right)`, hidden),
        row(R`q\left(x,y,z\right)=\left(-x,y,z\right)`, hidden),
        row(R`G=\left\langle r,s,q\right\rangle`, { color: PURPLE }),
        row(R`\left|G\right|`),
        row(R`O\left(p\right)=\left\{g\left(p\right)\mid g\in G\right\}`, hidden),
        row(R`O\left(\left(a,b,c\right)\right)`, dot(BLUE)),
      ],
      view: { dims: 3, half: 3 },
    },
    {
      label: '有限集合の写像を表す点（f(1) と f(2) の組）',
      flat: true,
      openFolder: true,
      items: [
        knob('n', 4, 1, 6, 1),
        row(R`X=\left\{1,2\right\}`, hidden),
        row(R`Y=\left\{k\mid k\in\mathbb N,\ k\le n\right\}`, hidden),
        row(R`\left\{\left(f\left(1\right),f\left(2\right)\right)\mid f\colon X\to Y,\ f\left(1\right)\le f\left(2\right)\right\}`, { color: RED, lineWidth: 9 }),
        row(R`\left\{\left(f\left(1\right),f\left(2\right)\right)\mid f\colon X\to Y,\ f\left(1\right)>f\left(2\right)\right\}`, { color: GRAY, lineWidth: 5 }),
        row(R`\left|\left\{f\mid f\colon X\to Y\right\}\right|`),
      ],
      view: { dims: 3, half: 7, xy: [-0.8, 7.2, -0.5, 6.7] },
    },
    {
      label: '有限位相群の条件（ℤ/4ℤ の開集合）',
      flat: true,
      openFolder: true,
      items: [
        knob('k', 2, 1, 3, 1),
        row(R`G=\mathbb Z/4\mathbb Z`, hidden),
        row(R`T=\left\{\varnothing,\left\{0,k\right\},G\setminus\left\{0,k\right\},G\right\}`, hidden),
        row(R`\left(G,+,T\right)`, { color: BLUE }),
      ],
      view: { dims: 3, half: 4 },
    },
    {
      label: '行列式による同値関係（行列の類別）',
      openFolder: true,
      flat: true,
      items: [
        knob('k', 1, 0, 3, 0.5),
        row(R`X\sim Y\iff\det X=\det Y`, hidden),
        row(R`A=\begin{pmatrix}2&1\\1&2\end{pmatrix}`, { color: BLUE }),
        row(R`B=\begin{pmatrix}k&0\\0&2\end{pmatrix}`, { color: ORANGE }),
        row(R`A\sim B`, { color: RED }),
      ],
      view: { dims: 3, half: 3 },
    },
  ],
}

export const PASSED: SampleGroup = {
  field: '解析',
  title: '積分方程式・作用素・不動点反復',
  samples: [
    {
      label: '第2種ボルテラ積分方程式（指数関数の解）',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 1, -2, 2, 0.05),
        row(R`u\left(t\right)=1+a\int_0^tu\left(s\right)\,ds`, { color: RED, lineWidth: 5, ranges: { t: ['0', '2.5'] } }),
        row(R`y=e^{ax}`, thin),
      ],
      view: { dims: 3, half: 3, xy: [-2.5, 2.5, -0.6, 4.4] },
    },
    {
      label: 'ボルテラ積分方程式（核 t − s と正弦関数の解）',
      flat: true,
      openFolder: true,
      items: [
        knob('k', 1, 0.2, 6, 0.1),
        row(R`u\left(t\right)=t-k\int_0^t\left(t-s\right)u\left(s\right)\,ds`, hidden),
        row(R`y=u\left(x\right)`, { color: BLUE, lineWidth: 4 }),
        row(R`y=\frac1{\sqrt k}`, thin),
        row(R`y=-\frac1{\sqrt k}`, thin),
      ],
      view: { dims: 3, half: 7, xy: [-1, 15, -2.6, 2.6] },
    },
    {
      label: '平行移動作用素とその合成',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 1.5, -3, 3, 0.1),
        row(R`f\left(x\right)=\frac{2}{1+x^2}+\frac{x}{4}`, { color: GRAY, lineWidth: 2 }),
        row(R`\left(T_af\right)\left(x\right)=f\left(x-a\right)`, hidden),
        row(R`y=\left(T_af\right)\left(x\right)`, { color: RED, lineWidth: 4 }),
        row(R`\left(T_1\left(T_2f\right)\right)\left(x\right)=\left(T_3f\right)\left(x\right)`),
      ],
      view: { dims: 3, half: 5, xy: [-5, 5, -2.2, 3.8] },
    },
    {
      label: '作用素の非可換性（平行移動と横方向の縮小）',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 1.6, -3, 3, 0.1),
        row(R`f\left(x\right)=3e^{-x^2}`, { color: GRAY, lineWidth: 2 }),
        row(R`\left(T_af\right)\left(x\right)=f\left(x-a\right)`, hidden),
        row(R`\left(D_cf\right)\left(x\right)=f\left(cx\right)`, hidden),
        row(R`y=\left(D_2\left(T_af\right)\right)\left(x\right)`, { color: RED, lineWidth: 4 }),
        row(R`y=\left(T_a\left(D_2f\right)\right)\left(x\right)`, { color: BLUE, lineWidth: 4 }),
      ],
      view: { dims: 3, half: 4, xy: [-4, 4, -0.8, 3.8] },
    },
    {
      label: 'ロジスティック写像の階段図（不動点と周期 2 の軌道）',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 2.8, 0.5, 4, 0.02),
        knob('s', 0.15, 0, 1, 0.01),
        row(R`f\left(x\right)=ax\left(1-x\right)`, { color: BLUE, lineWidth: 3 }),
        row('y=x', thin),
        row(R`\operatorname{cobweb}\left(f,s,40\right)`, { color: RED, lineWidth: 2.5 }),
      ],
      view: { dims: 3, half: 1, xy: [-0.2, 1.3, -0.08, 1.06] },
    },
    {
      label: '余弦関数の反復と不動点（階段図）',
      flat: true,
      openFolder: true,
      items: [
        knob('s', -0.4, -1.5, 1.5, 0.05),
        row(R`g\left(x\right)=\cos x`, { color: GREEN, lineWidth: 3 }),
        row('y=x', thin),
        row(R`\operatorname{cobweb}\left(g,s,30\right)`, { color: RED, lineWidth: 2.5 }),
      ],
      view: { dims: 3, half: 2, xy: [-1.7, 1.7, -1.2, 1.4] },
    },
    {
      label: '解の有限時間爆発（2 乗を含む積分方程式）',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 1, 0.5, 3, 0.05),
        row(R`u\left(t\right)=1+a\int_0^tu\left(s\right)^2\,ds`, { color: RED, lineWidth: 5 }),
        row(R`x=\frac1a`, thin),
        row(R`u\left(\frac1{2a}\right)=2`),
      ],
      view: { dims: 3, half: 5, xy: [-3, 2.6, -0.8, 8] },
    },
    {
      label: 'ニュートン法による平方根の近似（階段図）',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 5, 0.5, 9, 0.1),
        knob('s', 0.7, 0.3, 6, 0.1),
        row(R`h\left(x\right)=\frac12\left(x+\frac ax\right)`, { color: PURPLE, lineWidth: 3 }),
        row('y=x', thin),
        row(R`\operatorname{cobweb}\left(h,s,8\right)`, { color: RED, lineWidth: 2.5 }),
        row(R`\left(\sqrt a,\sqrt a\right)`, dot(GREEN)),
      ],
      view: { dims: 3, half: 4, xy: [-0.6, 7, -0.4, 6] },
    },
  ],
}
