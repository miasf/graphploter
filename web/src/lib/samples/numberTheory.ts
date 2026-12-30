// 欄「数論と保型形式」（文書 23 の ST15。大分類「複素解析とフラクタル」）: ゼータ関数とその零点・イータ関数、素数の個数の近似
// （対数積分・リーマンの R）、約数の和、フォードの円、ディオファントス方程式（ペル方程式・フェルマー曲線・楕円曲線）、
// テータ関数・デデキントのイータ・ガウス和。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17B_NUMBER } from './fv17b.ts'
import { RG3_NUMBER } from './rg3.ts'
import { knob, hidden, RED, BLUE, GREEN, ORANGE, BLACK } from './live.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const GRAY = '#888888'

export const GROUP: SampleGroup = {
  field: '複素解析とフラクタル',
  title: '数論と保型形式',
  samples: [
    // ---- ゼータ関数 ----
    {
      label: 'ゼータ関数と 10 項の部分和',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-3, 6, -2, 6] },
      items: [
        { latex: String.raw`y=\sum_{n=1}^{10}n^{-x}`, options: { color: '#c74440', lineWidth: 3 } },
        { latex: String.raw`y=\zeta(x)`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '臨界線上のゼータ関数の値と零点',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 3, xy: [-2, 4.5, -4, 2] },
      items: [
        knob('b', 14.13, 0, 30, 0.05),
        { latex: String.raw`\zeta\left(\frac{1}{2}+i t\right)`, options: { color: '#a9c4de', lineWidth: 1.5, ranges: { t: ['0', '30'] } } },
        { latex: String.raw`\zeta\left(\frac{1}{2}+i b t\right)`, options: { color: BLUE, lineWidth: 3, ranges: { t: ['0', '1'] } } },
        { latex: String.raw`\zeta\left(\frac{1}{2}+i b\right)`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`\left(0,0\right)`, options: { color: BLACK } },
        { latex: String.raw`y = \left|\zeta\left(\frac{1}{2} + i x\right)\right|`, options: { color: BLUE, place: 'pane', pane: { range: ['0', '30', '-1', '5'], size: 'm' } } },
        { latex: String.raw`\left(b,\left|\zeta\left(\frac{1}{2}+i b\right)\right|\right)`, options: { color: RED, lineWidth: 5, place: 'pane' } },
      ],
    },
    {
      // 2 行目は足した行（臨界線 x = ½）
      label: 'ゼータ関数の自明な零点と非自明な零点',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 14, xy: [-8, 4, -1, 26] },
      items: [
        { latex: String.raw`s\in\mathbb C` },
        { latex: String.raw`\zeta\left(s\right)=0`, options: { color: '#c74440', lineWidth: 4 } },
        { latex: String.raw`x=\frac{1}{2}`, options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },
    {
      label: 'ディリクレのイータ関数の絶対値',
      view: { dims: 3, half: 3 },
      items: [{ latex: String.raw`z = |\eta(x + iy)|`, options: { color: '#6042a6' } }],
    },

    // ---- 素数の個数 ----
    {
      label: '対数積分 li(x) と x/ln x の差',
      flat: true,
      view: { dims: 3, half: 10, xy: [0, 100, -2, 12] },
      aspect: 5,
      items: [{ latex: String.raw`y = \operatorname{li}(x) - \frac{x}{\ln x}`, options: { color: '#c74440' } }],
    },
    {
      // 3 行目以降は足した行（スライダー X までの素数の個数の点と、近似 X/ln X）
      label: '素数の個数 π(x) とリーマンの近似式',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 10, xy: [0, 60, -2, 20] },
      items: [
        { latex: 'X=30', param: 'X', options: slider(2, 60, 1) },
        {
          latex: String.raw`y = \operatorname{li}(x) - \frac{1}{2}\operatorname{li}(\sqrt{x}) - \frac{1}{3}\operatorname{li}(x^{1/3})`,
          options: { color: '#2d70b3' },
        },
        { latex: String.raw`\left(X,\sum_{p\le X}1\right)`, options: { color: '#c74440', lineWidth: 4 } },
        { latex: String.raw`\sum_{p\le X}1`, options: { color: '#c74440' } },
        { latex: String.raw`\frac{X}{\ln X}`, options: { color: GRAY } },
        { latex: String.raw`y=\frac{x}{\ln x}`, options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },

    // ---- 約数の和 ----
    {
      // 4・5 行目は足した行（点 (n, 和) が直線 y = x に乗る）
      label: 'オイラー関数の約数にわたる和（Σ φ(d) = n）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 20, xy: [-2, 42, -2, 42] },
      items: [
        { latex: String.raw`\sum_{d\mid 12}\operatorname{totient}(d)=12`, options: { color: '#c74440' } },
        { latex: 'n=30', param: 'n', options: slider(1, 40, 1) },
        { latex: String.raw`\sum_{d\mid n}\operatorname{totient}(d)`, options: { color: '#2d70b3' } },
        { latex: String.raw`\left(n,\sum_{d\mid n}\operatorname{totient}(d)\right)`, options: { color: '#2d70b3', lineWidth: 4 } },
        { latex: 'y=x', options: { color: GRAY, lineWidth: 1.5 } },
      ],
    },

    // ---- 分数と円 ----
    {
      label: 'フォードの円（既約分数と円の接触）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 0.6, xy: [-0.05, 1.05, -0.2, 0.75] },
      items: [
        knob('n', 8, 1, 14, 1),
        {
          latex: String.raw`\left\{\left(\frac{k}{q}+\frac{\gcd\left(k,q\right)^2\cos t}{2q^2},\frac{\gcd\left(k,q\right)^2\left(1+\sin t\right)}{2q^2}\right)\mid0\le t\le2\pi,q\in\left\{1,\dots,n\right\},k\in\left\{0,\dots,n\right\}\right\}`,
          options: { color: BLUE },
        },
        { latex: String.raw`\left(\frac12+\frac{\cos t}{8},\frac{1+\sin t}{8}\right)`, options: { color: RED, lineWidth: 7, ranges: { t: ['0', String.raw`2\pi`] } } },
        { latex: String.raw`\left(\frac13+\frac{\cos t}{18},\frac{1+\sin t}{18}\right)`, options: { color: RED, lineWidth: 7, ranges: { t: ['0', String.raw`2\pi`] } } },
      ],
    },

    // ---- ディオファントス方程式と曲線 ----
    {
      label: 'ペル方程式 x² − 2y² = N の整数解',
      flat: true,
      openFolder: true,
      play: 'N',
      view: { dims: 3, half: 18, xy: [-20, 20, -17, 17] },
      items: [
        knob('N', 1, -9, 9, 1),
        { latex: String.raw`x^2 - 2y^2 = N`, options: { color: BLUE } },
        { latex: String.raw`y=\pm\frac{x}{\sqrt2}`, options: { color: '#bbbbbb', lineWidth: 1.5 } },
        { latex: String.raw`\left\{\left(x,y\right)\in\mathbb{Z}^2\mid x^2-2y^2=N\right\}`, options: { color: RED, lineWidth: 4 } },
      ],
    },
    {
      label: 'フェルマー曲線 |x|ⁿ + |y|ⁿ = 1 の有理点',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.5 },
      items: [
        knob('n', 4, 2, 12, 1),
        { latex: 'x^2+y^2=1', options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`\left[\left(\frac35,\frac45\right),\left(\frac45,\frac35\right),\left(\frac{5}{13},\frac{12}{13}\right),\left(\frac{12}{13},\frac{5}{13}\right),\left(\frac{8}{17},\frac{15}{17}\right),\left(\frac{15}{17},\frac{8}{17}\right)\right]`, options: { color: GRAY } },
        { latex: String.raw`|x|^n + |y|^n = 1`, options: { color: GREEN, lineWidth: 3 } },
        { latex: String.raw`\left[\left(1,0\right),\left(0,1\right),\left(-1,0\right),\left(0,-1\right)\right]`, options: { color: RED } },
      ],
    },
    {
      label: '楕円曲線の連結成分と 3 次式の根（実数の範囲）',
      flat: true,
      openFolder: true,
      play: 'b',
      view: { dims: 3, half: 2 },
      items: [
        knob('b', 0.1, -0.7, 0.7, 0.01),
        { latex: String.raw`y=x^3-x+b`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`y^2 = x^3 - x + b`, options: { color: RED, lineWidth: 3 } },
      ],
    },
    {
      label: '楕円曲線 y² = x³ + 7 の点の加法',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 5 },
      items: [
        knob('a', -1, -1.9, 1.5, 0.01),
        { latex: String.raw`f(x)=\sqrt{x^3+7}`, options: hidden },
        { latex: String.raw`g(x)=\frac{f(2)-f(x)}{2-x}`, options: hidden },
        { latex: String.raw`h(x)=g(x)^2-x-2`, options: hidden },
        { latex: String.raw`y^2 = x^3 + 7`, options: { color: '#6a9bc9' } },
        { latex: String.raw`y=f(a)+g(a)\left(x-a\right)`, options: { color: GRAY, lineWidth: 1.5 } },
        { latex: String.raw`\left(a,f(a)\right),\left(2,f(2)\right)`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`\left(h(a),t\left(f(a)+g(a)\left(h(a)-a\right)\right)\right)`, options: { color: ORANGE, lineWidth: 1.5, ranges: { t: ['-1', '1'] } } },
        { latex: String.raw`\left(h(a),-f(a)-g(a)\left(h(a)-a\right)\right)`, options: { color: BLUE, lineWidth: 6 } },
      ],
    },

    // ---- 保型形式に近いもの・指数和 ----
    {
      label: 'ヤコビのテータ関数 θ₃ の絶対値（部分和）',
      view: { dims: 3, half: 3, xy: [-2, 2, 0.2, 2] },
      items: [
        {
          latex: String.raw`z = \left| \sum_{n=-10}^{10} e^{i\pi n^2 (x + iy)} \right|`,
          options: { color: '#1a9ea0' },
        },
      ],
    },
    {
      label: 'デデキントのイータ関数の絶対値（積の近似）',
      view: { dims: 3, half: 1, xy: [-1, 1, 0.05, 2] },
      items: [
        {
          latex: String.raw`z = \left| e^{i\pi (x+iy)/12} \prod_{n=1}^{15} \left(1 - e^{2\pi i n (x+iy)}\right) \right|`,
          options: { color: '#fa7e19' },
        },
      ],
    },
    {
      label: '有理関数 1728z/(z³ − 1) の絶対値と回転対称性',
      flat: true,
      view: { dims: 3, half: 3000, xy: [-2, 2, -2, 2] },
      items: [{ latex: String.raw`z = \left| 1728 \frac{x+iy}{(x+iy)^3 - 1} \right|`, options: { color: '#6042a6', heightColor: 'viridis', bands: 10 } }],
    },
    {
      label: '2 次のガウス和（単位ベクトルの合成）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 6, xy: [-4, 10, -7, 5.5] },
      items: [
        knob('a', 0.32, 0, 0.5, 0.001),
        {
          latex: String.raw`\left\{\sum_{n=0}^{k-1}e^{2\pi in^2a}+te^{2\pi ik^2a}\mid0\le t\le1,k\in\left\{0,\dots,10\right\}\right\}`,
          options: { color: BLUE },
        },
        { latex: String.raw`t\sum_{n=0}^{10}e^{2\pi in^2a}`, options: { color: RED, lineWidth: 1.5, ranges: { t: ['0', '1'] } } },
        { latex: String.raw`\sum_{n=0}^{10}e^{2\pi in^2a}`, options: { color: RED, lineWidth: 5 } },
        { latex: String.raw`y = \frac{1}{11}\left| \sum_{n=0}^{10} e^{2\pi i n^2 x} \right|`, options: { color: BLUE, place: 'pane', pane: { range: ['-0.1', '1.1', '-0.1', '1.1'], size: 'm' } } },
        { latex: String.raw`\left(a,\frac{1}{11}\left|\sum_{n=0}^{10}e^{2\pi in^2a}\right|\right)`, options: { color: RED, lineWidth: 5, place: 'pane' } },
      ],
    },
    // ---- 母関数の係数 [q^n]（文書 44）----
    {
      label: '分割数の母関数と漸近公式',
      flat: true,
      view: { dims: 3, half: 10, xy: [-1, 16, -20, 250] },
      aspect: 0.05,
      items: [
        { latex: String.raw`\left\{\left(n,\left[q^n\right]\prod_{k=1}^{\infty}\frac{1}{1-q^k}\right)\mid n\in\left\{0,\dots,15\right\}\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: String.raw`y=\frac{e^{\pi\sqrt{2x/3}}}{4x\sqrt{3}}\left\{x>0.5\right\}`, options: { color: GRAY } },
        { latex: String.raw`\left[q^{10}\right]\prod_{k=1}^{\infty}\frac{1}{1-q^k}=42`, options: { color: BLACK } },
      ],
    },
    {
      label: '2 つの平方数の和の個数と母関数',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 7, xy: [-7, 7, -7, 7] },
      items: [
        knob('n', 25, 0, 40, 1),
        { latex: String.raw`x^2+y^2=n`, options: { color: GRAY } },
        { latex: String.raw`\left\{z\in\mathbb{Z}\left[i\right]\mid\left|z\right|^2=n\right\}`, options: { color: RED, lineWidth: 6 } },
        { latex: String.raw`\left[q^n\right]\left(\sum_{k=-\infty}^{\infty}q^{k^2}\right)^2`, options: { color: BLUE } },
      ],
    },
    {
      label: 'ガウスの円問題（格子点の個数 N(R) と面積）',
      flat: true,
      openFolder: true,
      play: 'R',
      view: { dims: 3, half: 7, xy: [-7, 7, -7, 7] },
      items: [
        knob('R', 3, 0, 6, 0.05),
        { latex: String.raw`x^2+y^2=R^2`, options: { color: GRAY } },
        { latex: String.raw`\left\{z\in\mathbb{Z}\left[i\right]\mid\left|z\right|\le R\right\}`, options: { color: RED, lineWidth: 6 } },
        { latex: String.raw`N\left(r\right)=\sum_{a^2+b^2\le r^2}1`, options: { visible: false } },
        { latex: String.raw`N\left(R\right)`, options: { color: BLUE } },
        { latex: String.raw`y=N\left(x\right)`, options: { color: BLUE, place: 'pane', pane: { range: ['0', '6', '0', '120'], size: 'm' } } },
        { latex: String.raw`y=\pi x^2`, options: { color: GRAY, place: 'pane' } },
        { latex: String.raw`\left(R,N\left(R\right)\right)`, options: { color: RED, lineWidth: 6, place: 'pane' } },
      ],
    },
    ...FV17B_NUMBER,
    ...RG3_NUMBER,
  ],
}
