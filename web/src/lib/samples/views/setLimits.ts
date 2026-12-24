// 集合の漸化式と、終わりの無い合併・共通部分（文書 26 の SN17）のサンプル。欄の題名ごとに書くと、その欄の終わりに足される。
// 題と式は自分たちのもの。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  集合の書き方: [
    {
      label: '真ん中を抜き続けると、長さはどれだけ残るか — 両端に a 倍の写しを残すことをくり返す（青。いちばん上が C_0、下へ 1 段ずつ）。5 段目の長さの合計（赤）は 8(2a)⁵。a = 1/2 なら何も減らず、少しでも小さいと 0 へ近づく（a を ▶）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 5, xy: [-1, 9, -7, 1] },
      items: [
        { latex: 'a=0.42', param: 'a', options: slider(0.2, 0.5, 0.01) },
        { latex: R`C_0=\left\{x\mid0\le x\le8\right\}`, options: { visible: false } },
        { latex: R`C_{n+1}=aC_n\cup\left(8\left(1-a\right)+aC_n\right)`, options: { color: GRAY } },
        { latex: R`\operatorname{table}\left(C,6\right)`, options: { color: BLUE } },
        { latex: R`\left\{\left(x,-6\right)\mid0\le x\le\lambda\left(C_5\right)\right\}`, options: { color: RED, lineWidth: 8 } },
        { latex: R`\left(8\left(2a\right)^5,-6\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: 'いくら足しても、縁には届かない — 原点で触れ合う円板を大きくしながら、k 枚目まで集める（青）。終わりなく集めたもの（赤）は、破線の縁まで広がるのに縁は入らない。入るのは、どの円板にもある原点だけ（k を ▶）',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 1.6, xy: [-0.7, 2.7, -1.3, 1.3] },
      items: [
        { latex: 'k=2', param: 'k', options: slider(2, 12, 1) },
        { latex: R`D_n=\left\{\left(x,y\right)\mid x^2+y^2\le2\left(1-\frac1n\right)x\right\}`, options: { color: GRAY } },
        { latex: R`\bigcup_{n=1}^{\infty}D_n`, options: { color: RED, opacity: 0.2 } },
        { latex: 'D_k', options: { color: BLUE, opacity: 0.45 } },
        { latex: R`\left(2,0\right)\in\bigcup_{n=1}^{\infty}D_n`, options: { color: ORANGE } },
        { latex: R`\left(0,0\right)\in\bigcup_{n=1}^{\infty}D_n`, options: { color: GREEN } },
      ],
    },
    {
      label: '縮めた写し 5 枚を、何段も重ねる — 四隅と真ん中に s 倍の写しを置くことを k 回。s = 1/3 で角どうしが触れ、小さくすると砂粒のように離れる（s を ▶。段の数は k）',
      flat: true,
      play: 's',
      view: { dims: 3, half: 0.7, xy: [-0.25, 1.25, -0.08, 1.08] },
      items: [
        { latex: 's=0.3', param: 's', options: slider(0.15, 0.33, 0.01) },
        { latex: 'k=3', param: 'k', options: slider(0, 4, 1) },
        { latex: R`T_0=\left\{\left(x,y\right)\mid0\le x\le1,0\le y\le1\right\}`, options: { color: GRAY, opacity: 0.12 } },
        {
          latex: R`T_{n+1}=sT_n\cup\left(sT_n+\left(1-s,0\right)\right)\cup\left(sT_n+\left(0,1-s\right)\right)\cup\left(sT_n+\left(1-s,1-s\right)\right)\cup\left(sT_n+\left(\frac{1-s}2,\frac{1-s}2\right)\right)`,
          options: { visible: false },
        },
        { latex: 'T_k', options: { color: BLUE } },
      ],
    },
    {
      label: '何度でも来る所と、ずっといる所 — 円板が左右に飛び移りながら、少しずつ縮む（青が k 番目）。番号をいくら進めても、オレンジのどこかにはまた来るが、来続けるのは緑の重なりだけ。オレンジが上極限、緑が下極限で、2 つが違うので極限は無い（k を ▶）',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 3, xy: [-3.4, 3.4, -2.6, 2.6] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(1, 24, 1) },
        { latex: R`D_n=\left\{\left(x,y\right)\mid\left(x-\left(-1\right)^n\right)^2+y^2\le\left(\frac32+\frac1n\right)^2\right\}`, options: { visible: false } },
        { latex: R`\limsup_{n\to\infty}D_n`, options: { color: ORANGE, opacity: 0.25 } },
        { latex: R`\liminf_{n\to\infty}D_n`, options: { color: GREEN, opacity: 0.6 } },
        { latex: 'D_k', options: { color: BLUE, opacity: 0.25 } },
        { latex: R`\limsup_{n\to\infty}D_n=\bigcap_{n=1}^{\infty}\bigcup_{k=n}^{\infty}D_k`, options: { color: GRAY } },
      ],
    },
    {
      label: '縁が残るのは、どちらから近づいたときか — 左の円板は大きいほうから、右の円板は小さいほうから、同じ大きさへ（s を 0 に近づける）。左の極限（赤）は縁まで入り、右の極限（緑）は縁が抜けて破線になる（s を ▶）',
      flat: true,
      play: 's',
      view: { dims: 3, half: 4, xy: [-4.4, 4.4, -3, 3] },
      items: [
        { latex: 's=0.5', param: 's', options: slider(0.02, 0.6, 0.01) },
        { latex: R`A_h=\left\{\left(x,y\right)\mid\left(x+2.2\right)^2+y^2<\left(1.5+h\right)^2\right\}`, options: { visible: false } },
        { latex: R`B_h=\left\{\left(x,y\right)\mid\left(x-2.2\right)^2+y^2<\left(1.5+h\right)^2\right\}`, options: { visible: false } },
        { latex: R`\lim_{h\to0+}A_h`, options: { color: RED, opacity: 0.35 } },
        { latex: R`\lim_{h\to0-}B_h`, options: { color: GREEN, opacity: 0.35 } },
        { latex: 'A_s', options: { color: BLUE, opacity: 0.2 } },
        { latex: R`\left\{\left(x,y\right)\mid\left(x-2.2\right)^2+y^2<\left(1.5-s\right)^2\right\}`, options: { color: BLUE, opacity: 0.2 } },
        { latex: R`\left(-0.7,0\right)\in\lim_{h\to0+}A_h`, options: { color: RED } },
        { latex: R`\left(3.7,0\right)\in\lim_{h\to0-}B_h`, options: { color: GREEN } },
      ],
    },
  ],
}
