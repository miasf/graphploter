// 欄「複素数の解の影」: 実数の図には出ない解を、［影］で見る例。解 Z = p + iq の実部 p の全体を薄く重ね、選んだ p の上の虚部 q を全部出す。
// 答えは手で確かめられる形だけ（core/tests/view_complex_shadow.rs と同じ形）。点は、解の値が読みやすい所から始める
import type { Sample, SampleGroup } from '../samples.ts'
import { BLUE, GREEN, ORANGE, PURPLE, RED } from './live.ts'

const F = String.raw

const shade = (label: string, latex: string, color: string, at: number[], half = 4, side: 're' | 'im' = 're'): Sample => ({
  label,
  flat: at.length < 3,
  items: [{ latex, options: { color, complexShadow: { side, at } } }],
  view: { dims: 3, half },
})

export const COMPLEX_SHADOWS: SampleGroup = {
  field: '複素解析とフラクタル',
  title: '複素数の解の影',
  samples: [
    shade('円の外にも解がある — x² + y² = 4。薄い所は、解の実部 p が動ける範囲（円の外側）。p = (3, 0) の上の虚部は (0, ±√5) の 2 つ。p を動かすと、いつも p と直角の向きに出る',
      'x^2+y^2=4', BLUE, [3, 0]),
    shade('虚部を先に決める — 同じ円で、虚部 q のほうを選ぶ。q = (0, 0) なら実数の円そのもの。札の q を (0, 1) にすると、残る実部は (±√5, 0) の 2 点だけになる',
      'x^2+y^2=4', ORANGE, [0, 0], 4, 'im'),
    shade('実数の図は空、解は全体に — x² + y² = −1。実数の点は 1 つも無いのに、実部はどこにでも置ける。原点の上には、虚部の円（半径 1）がまるごとある',
      'x^2+y^2=-1', RED, [0, 0], 3),
    shade('1 点に見える 2 本の直線 — (x − 1)² + y² = 0 は y = ±i(x − 1)。実数では点 (1, 0) だけ。ほかの p の上の虚部は、(1, 0) から p への矢印を 90° 回した 2 つ',
      '(x-1)^2+y^2=0', GREEN, [3, 0]),
    shade('細い帯と 1 点 — xy = 1。実部の影は 0 < xy ≤ 1 の細い所と、離れた原点だけ。原点の上には、虚部の双曲線 (Im x)(Im y) = −1 が 1 本まるごと載っている',
      'xy=1', PURPLE, [1, 0.5], 3),
    shade('双曲線のすき間 — x² − y² = 1。実部は 0 < x² − y² ≤ 1 と原点。p を原点に置くと虚部は双曲線、ほかの点では 2 点（双曲線の上では 0 だけ）',
      'x^2-y^2=1', BLUE, [0, 0], 3),
    shade('放物線の下側だけ — y = x²。複素数の x まで動かすと、点は放物線の下へ広がるが、上へは出ない（実部は y = (Re x)² − (Im x)²）。p = (1, 0) の上は (±1, ±2)',
      'y=x^2', ORANGE, [1, 0], 3),
    shade('長さで書いた式は、内側へ広がる — |x|² + |y|² = 4。x² ではなく |x|² なので、影は円の内側。中心の上には半径 2 の円、縁に近づくほど小さい円になる',
      F`\lvert x\rvert^2+\lvert y\rvert^2=4`, GREEN, [1, 0], 3),
    shade('球の外の点には円が載る — x² + y² + z² = 4。p = (3, 0, 0) の上の虚部は、p に垂直な半径 √5 の円。球に近づけると縮み、球の上で 1 点になる',
      'x^2+y^2+z^2=4', RED, [3, 0, 0]),
    shade('円錐の外は双曲線 — x² + y² = z²。影は円錐の外側 x² + y² ≥ z²。p = (2, 0, 0) の上の虚部は、x = 0 の面の双曲線 y² − z² = 4 になる',
      'x^2+y^2=z^2', PURPLE, [2, 0, 0]),
  ],
}
