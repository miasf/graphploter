// 教材の図のボタン: 上端を動かす積分（core/src/views/upper_end.rs）・両辺を並べる積分定理（both_sides.rs）・級数の収束する範囲（disc.rs）。
// どの行に出すかは、式の形だけで決める（計算の結果で出入りすると、下の欄が動く。docs/ui-layout.md）。画面を使わない計算だけ（テストする）
import type { PlotItem } from '../types'
import { isPowerSeries } from './disc.ts'
import type { ViewValue } from './panels'

type Row = Pick<PlotItem, 'latex' | 'param' | 'kind'> & { view?: PlotItem['view']; scene?: PlotItem['scene']; integralOf?: number; regionName?: string }

export type Lesson = 'upper_end' | 'both_sides' | 'disc'

const tidy = (latex: string) => latex.replace(/\\(?:left|right|displaystyle|limits|,|;|!|:)(?![a-zA-Z])|\\ |\s+/g, '')

/** 端に書いた文字（1 文字の変数。π・e・i・∞ と、d の後ろの文字は数えない） */
const letters = (end: string) => (end.replace(/\\[a-zA-Z]+/g, ' ').match(/[a-zA-Z]/g) ?? []).filter((c) => c !== 'e' && c !== 'i')

/** 波括弧の組 1 つか、1 文字・1 命令 */
const GROUP = String.raw`(\{(?:[^{}]|\{(?:[^{}]|\{[^{}]*\})*\})*\}|\\[a-zA-Z]+|[a-zA-Z0-9])`
const ENDS = new RegExp(String.raw`\\int(?:_${GROUP}\^${GROUP}|\^${GROUP}_${GROUP})`, 'g')

/** 端に文字のある積分の値を決める行か: F(x) = ∫₀ˣ …・y = ∫₀ˣ …・∫₀ᵇ … */
export function hasMovingEnd(latex: string): boolean {
  const text = tidy(latex)
  if (/\\(?:lim|sum|prod|partial|nabla|infty|in|forall|exists|int_\{?\[)(?![a-zA-Z])|\\frac\{d[}^]|\\(?:le|ge|leq|geq|lt|gt|ne|approx|equiv)(?![a-zA-Z])|[<>']/.test(text)) return false
  const sides = text.split('=')
  if (sides.length > 2) return false
  const left = sides.length === 2 ? sides[0] : ''
  if (left && !/^(?:y|[a-zA-Z]|\\[a-zA-Z]+)(?:_(?:\w|\{\w+\}))?(?:\([a-zA-Z]\))?$/.test(left)) return false
  const right = sides[sides.length - 1]
  const all = [...right.matchAll(ENDS)]
  const found = all.filter((m) => letters(m.slice(1).join(' ')).length > 0)
  if (found.length !== 1) return false
  // 2 重の積分の内側の端 ∫₀¹∫₀ˣ … dy dx の x は、外の積分の文字
  return all.length === 1 || !letters(found[0].slice(1).join(' ')).some((c) => right.includes(`d${c}`))
}

/** 縁と中の積分の行か: ∮_{∂D} F · dr・∯_{∂V} F · dS・∬_D ∇×F dA と、その等式。微分形式だけの行 ∮_{∂D} ω は、形式の図がある */
export function hasBothSides(latex: string): boolean {
  const text = tidy(latex)
  const element = String.raw`d(?:\\(?:mathbf|vec|boldsymbol|bm)\{?)?[rS](?![a-z])`
  const rim = /\\(?:oint|oiint|int|iint)_\{?-?\\partial/.test(text)
  if (rim) return new RegExp(element).test(text) || /d[xy](?![a-z])/.test(text)
  return /\\i{2,3}nt_/.test(text) && /\\nabla(?:\\times|\\cdot)/.test(text) && !/=/.test(text)
}

/** その行に出すボタン。もう入れた行は、誤りでも戻せるように */
export function lessonOf(item: Row): Lesson | null {
  if (item.param !== undefined || item.integralOf !== undefined || item.regionName !== undefined) return null
  if (item.view?.upto === true) return 'upper_end'
  if (item.view?.sides === true) return 'both_sides'
  if (isPowerSeries(item as PlotItem)) return 'disc'
  if (hasMovingEnd(item.latex)) return 'upper_end'
  return hasBothSides(item.latex) ? 'both_sides' : null
}

const KEYS = { upper_end: 'upto', both_sides: 'sides', disc: 'pscircle' } as const

export const LESSON_NAMES: Record<Lesson, { on: string; title: string }> = {
  upper_end: { on: '上端を動かす', title: '中身の下の符号つきの面積と、値の点・接線を一緒に動かします（軸の上の点をつかむか、スライダー）' },
  both_sides: { on: '両辺を図で見る', title: '縁の積分（向きの矢印）と中の積分（塗り）を、同じ図に並べます' },
  disc: { on: '収束する範囲', title: '収束する範囲を帯（複素数なら円）で示し、端の点で収束するかを書きます' },
}

export const lessonOn = (item: Row, lesson: Lesson): boolean => item.view?.[KEYS[lesson]] === true

/** 「収束する範囲」の横のボタン: 部分和を重ねているか（⚙ の「描く曲線」と同じ psdraw）。押すと入れ替わる */
export const sumsOverlaid = (item: Row): boolean => item.view?.psdraw !== undefined && item.view.psdraw !== 'sum'
export const sumsToggled = (item: Row): Record<string, ViewValue | undefined> => ({ psdraw: sumsOverlaid(item) ? 'sum' : 'both' })

/** ボタンを押したときの書き換え。上端の位置（upx）は、閉じても残す */
export function lessonToggled(item: Row, lesson: Lesson): Record<string, ViewValue | undefined> {
  const on = lessonOn(item, lesson)
  if (lesson === 'upper_end') return { upto: on ? undefined : true }
  if (lesson === 'both_sides') return on ? { sides: undefined, sideflip: undefined } : { sides: true }
  return on ? { pscircle: undefined, psband: undefined, psdraw: undefined } : { pscircle: true, psband: true, psdraw: 'sum' }
}
