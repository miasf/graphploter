// 数の集合だけの行（文書 26 の SN5a）の、新しく打った行の印 `item.view.line`。
// ℝ・ℤ・(0, ∞) のような 1 つの集合の行は、前から別の絵で描けた。前に保存した行の絵を変えないように、
// 印がある行だけを数直線の上の集合として描く（core/src/views/numbers.rs）。積 ℝ²・ℤ×ℝ などは前は描けなかったので、印は要らない
import { latexToText } from '../latex.ts'
import { patchView, type ViewSettings } from './settings.ts'

/** 片方の端が ∞ の区間 */
const HALF = String.raw`(?:\(-∞,[^=∩×∣]+[)\]]|[(\[][^=∩×∣]+,∞\))`
/** 1 つの数の集合・その略記（ℝ_{>0}・ℤ_{≥0}）と、それを右辺にした定義（計算エンジンの文） */
const SINGLE = new RegExp(String.raw`^(?:[^=∈∣]+=)?(?:[ℝℂℤℕℚ]|${HALF}|\([ℤℕℚ]∩${HALF}\))$`)
/** 数の集合だけでできた行かもしれない文（名前だけの行も） */
const NUMBERS = /^(?:[^=∈∣⦃]+=)?[^=∈∣⦃]*[ℝℂℤℕℚ∞][^=∈∣⦃]*$|^[\p{L}\d_{}]+$/u

const textOf = (latex: string) => {
  try {
    return latexToText(latex).replace(/\s+/g, '')
  } catch {
    return null
  }
}

/** 印を付ける行か */
export function isSingleSet(latex: string): boolean {
  const text = textOf(latex)
  return text !== null && SINGLE.test(text)
}

/** 画面の 1 画素の幅を知らせる行か（計算エンジンの文。点が詰まりすぎるかを決めるのに使う） */
export const wantsPixel = (source: string) => NUMBERS.test(source.replace(/\s+/g, ''))

/**
 * 行の式が before から after に書き換わったときの ⚙ の値。数の集合 1 つの行になれば印を付け、ならなくなれば外す。
 * 書き方だけが変わったとき（保存した行を開いて、入力欄が書き直した）は、そのまま
 */
export function withLineMark(view: ViewSettings | undefined, before: string, after: string): ViewSettings | undefined {
  if (before === after || (textOf(before) ?? before) === (textOf(after) ?? after)) return view
  const mark = isSingleSet(after)
  return mark === (view?.line === true) ? view : patchView(view, { line: mark || undefined })
}
