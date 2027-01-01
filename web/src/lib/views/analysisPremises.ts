// 測度・ノルム・フーリエ変換の公式の行に、その前提の行を渡す（premiseRows.ts から呼ぶ。読む側は core の textbook/any_sets.rs・inner_products.rs・
// function_norms.rs・split_integrals.rs、derivatives/transforms.rs）。どれも名前を決める行ではないので、定義としては渡らない
//
// | 行 | 渡す行 |
// |---|---|
// | \mu(A\cup B)=\mu(A)+\mu(B)・\mu(\bigcup_nA_n)=\lim_n\mu(A_n) | A\cap B=\emptyset・A\subset B・A_n\subset A_{n+1}・A_i\cap A_j=\emptyset |
// | \mu(A\cup B)=8 | \mu(A)=3・\mu(B)=5 |
// | \lVert x+y\rVert^2=\lVert x\rVert^2+\lVert y\rVert^2 | \langle x,y\rangle=0・\lVert x\rVert=3・x=(1,2) |
// | \lVert fg\rVert_1\le1 | \lVert f\rVert_2=1 |
// | \int_0^1(f(x)+g(x))\,dx=5 | \int_0^1f(x)\,dx=2 |
// | \lVert fg\rVert_1\le\lVert f\rVert_p\lVert g\rVert_q・L^q([0,1])\subset L^p([0,1]) | \frac1p+\frac1q=1・1\le p<q |
// | \lVert f\rVert_2=\frac1{\sqrt3} | \lVert f\rVert_p=\left(\int_0^1|f(x)|^pdx\right)^{1/p} |
// | \int_{-\pi}^\pi\cos mx\cos nx\,dx=0 | m\ne n |
// | x=2\sum_{n=1}^\infty\frac{(-1)^{n+1}}n\sin nx | -\pi<x<\pi |
// | \widehat{f'}(\xi)=2\pi i\xi\hat f(\xi) | \hat f(\xi)=\int_{-\infty}^\infty f(x)e^{-2\pi ix\xi}dx |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))

/** 大文字の集合だけの関係（列の番号つきも） */
const sets = (s: string) => /^(?:[A-Z](?:_\d|\d|_\(\w(?:\+1)?\))?|[∩∪∅=⊆⊂⊇⊃()…,]|i≠j)+$/.test(s) && (/[⊆⊂⊇⊃]/.test(s) || /=∅(?:,?\(i≠j\))?$/.test(s)) && !/^[A-Z](?:_\d|\d)?=/.test(s)
/** 数だけの右辺 3・sqrt(5)・((1)/(2)) */
const NUMBER = String.raw`(?:[\d.()/+*^-]|sqrt|pi)+$`
const inner = (s: string) => new RegExp(String.raw`^(?:(?:@(?:dot|norm)\([^=<>]*|\{vec_\w\}\*\{vec_\w\})=)+(?:@norm\([^=<>]*\)$|` + NUMBER + ')').test(s) || /^(?:\{vec_\w\}|[a-z])⟂(?:\{vec_\w\}|[a-z])$/.test(s)
/** 測度の値 \mu(A)=3 */
const measured = (s: string) => new RegExp(String.raw`^(?:mu|nu|m|lambda|\{(?:mu|lambda)\})\([A-Z∩∪∖^()c]+\)(?:=|<=?|>=?)` + NUMBER).test(s)
/** 成分で決めたベクトル x=(1,2) */
const components = (s: string) => /^[a-z]=\([-\d./()]+(?:,[-\d./()]+)+\)$/.test(s)
const bounded = (s: string) => new RegExp(String.raw`^@lpnorm\([a-z],[^=<>]*(?:=|<=)` + NUMBER).test(s)
/** 積分の値 \int f=2 */
const integral = (s: string) => /^@int.*[fgh]/.test(s) && new RegExp('=' + NUMBER).test(s)
const exponents = (s: string) => /^[\d()/+<>=≤≥,pqrs-]+$/.test(s) && /[pqrs]/.test(s) && /[=<>≤≥]/.test(s) && !/^[pqrs]=/.test(s)
const indices = (s: string) => /^[mnkl]≠[mnkl]$/.test(s)
/** $x$ の範囲 -pi<x<pi */
const ranged = (s: string) => /^[-\d./()pi]+(?:<=?|≤)(?:x|t|theta)(?:<=?|≤)[-\d./()pi]+$/.test(s)
const norm = (s: string) => /^@lpnorm\([a-z],[a-z]\)=.*@int\(/.test(s)
const transform = (s: string) => /^(?:\{hat_\w+\}|\{cal_F\}\[\w\]|[A-Z]|@laplace\(\w\)\(\w\))\(\{?\w+\}?\)=.*@int\(.*e\^/.test(s)

const KINDS: readonly (readonly [(own: string) => boolean, (row: string) => boolean])[] = [
  [(s) => /(?:^|[^A-Za-z{@_])(?:mu|nu|m|lambda)\(|\{(?:mu|lambda)\}\(/.test(s), sets],
  [(s) => /(?:^|[^A-Za-z{@_])(?:mu|nu|m|lambda)\(|\{(?:mu|lambda)\}\(/.test(s), measured],
  [(s) => /@norm\(|@dot\(|@lpnorm\(|\{vec_\w\}\*\{vec_/.test(s), inner],
  [(s) => /@norm\(|@dot\(|@lpnorm\(/.test(s), components],
  [(s) => /@lpnorm/.test(s), bounded],
  [(s) => /@int.*[fgh]/.test(s), integral],
  [(s) => /@lpnorm|L\^\(/.test(s), exponents],
  [(s) => /@lpnorm/.test(s), norm],
  [(s) => /@int\(|@sum\(/.test(s), indices],
  [(s) => /@int\(|@sum\(/.test(s) && /(?<![a-z])(?:x|t|theta)(?![a-z])/.test(s) && !/[<>≤≥]/.test(s), ranged],
  [(s) => /\{hat_|\{cal_F\}|@laplace|@lpnorm/.test(s), transform],
]

export const isAnalysisPremise = (source: string) => {
  const s = tight(source)
  return KINDS.some(([, row]) => row(s))
}

/** 行 `at` に渡す前提の行の番号（上にある行だけ） */
export function analysisPremisesFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null) return []
  const kinds = KINDS.filter(([claim]) => claim(tight(own)))
  return rows.slice(0, at).flatMap((r, k) => (r !== null && !r.includes('\n') && kinds.some(([, row]) => row(tight(r))) ? [k] : []))
}
