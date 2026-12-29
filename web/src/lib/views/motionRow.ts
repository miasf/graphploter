// 複素の時間と経路を動かして見る図のボタン（core/src/views/motion.rs）。
// どの行に出すかは、式の形だけで決める（計算の結果で出入りすると、下の欄が動く。docs/ui-layout.md）。画面を使わない計算だけ（テストする）
import type { PlotItem } from '../types'
import type { ViewValue } from './panels'

type Row = Pick<PlotItem, 'latex' | 'param'> & { view?: PlotItem['view']; integralOf?: number; regionName?: string }

export type Motion = 'time' | 'path' | 'family' | 'turn'

/** 飾りと空白を除く（\theta t のように、命令の後ろに文字が続く所の空白は残す） */
const tidy = (latex: string) =>
  latex
    .replace(/\\(?:left|right|displaystyle|limits|,|;|!|:|quad|qquad)(?![a-zA-Z])|\\[,;:! ]/g, ' ')
    .replace(/(\\[a-zA-Z]+)\s+(?=[a-zA-Z])/g, '$1\u0001')
    .replace(/\s+/g, '')
    .replaceAll('\u0001', ' ')

const PLANE = /\\in\\mathbb\{?C\}?/

/** 時間を複素数にする微分方程式の行か: 未知関数が w の初期値の問題（w' = …, w(0) = …）か、t ∈ ℂ と断った行 */
export function isComplexTime(latex: string): boolean {
  const text = tidy(latex)
  if (!text.includes('=') || /\\(?:partial|nabla|int|sum|lim|forall|exists)(?![a-zA-Z])/.test(text)) return false
  if (!/[a-zA-Z}]'|\\frac\{d(?:\^\{?\d\}?)?[a-zA-Z]\}\{d[a-zA-Z]/.test(text)) return false
  return PLANE.test(text) || /[wW]'|\\frac\{d(?:\^\{?\d\}?)?[wW]\}\{d[a-zA-Z]/.test(text)
}

/** 名前の経路（γ_s・C・(1-s)γ_0+sγ_1）の上の、複素積分 1 つの行か。等式・閉じた円 |z| = 1 の行には出さない */
export function isPathIntegral(latex: string): boolean {
  const text = tidy(latex)
  if (/[=<>]|\\(?:le|ge|leq|geq|ne|sum|lim|forall|exists|partial|lvert)(?![a-zA-Z])/.test(text)) return false
  const all = text.match(/\\o?int(?![a-zA-Z])/g) ?? []
  if (all.length !== 1) return false
  const over = String.raw`(?:\\(?:gamma|Gamma|sigma|eta)|[CL])(?:_(?:\w|\{[^{}]*\}))?`
  return new RegExp(String.raw`\\o?int_(?:${over}|\{${over}\}|\{[^{}]*(?:\{[^{}]*\}[^{}]*)*\\gamma[^{}]*(?:\{[^{}]*\}[^{}]*)*\})`).test(text) && /d\{?z\}?(?![a-zA-Z])/.test(text)
}

/** 実部の中の、文字の入った e^{…i…} の掛け算 */
const ROTOR = String.raw`e\^\{?-?[^{}]*i[^{}]*\}?`

/** e^{iθ} を掛けた実部の行か（Re(e^{iθ} v)・S(u,v) = Re(e^{-iθ} Φ(u+iv))）。右辺が Re( … ) 1 つのもの */
export function isTurnedReal(latex: string): boolean {
  const text = tidy(latex)
  if (/\\(?:int|sum|lim|forall|exists|lVert|Vert|partial|cdot(?=\\operatorname))(?![a-zA-Z])/.test(text)) return false
  const right = text.replace(/^[^=]*=/, '').replace(/,[^,()]*(?:\\le|\\leq|<)[^,()]*(?:\\le|\\leq|<)[^,()]*$/, '')
  if (/=/.test(right)) return false
  return new RegExp(String.raw`^\(?(?:\\operatorname\{Re\}|\\Re)\(?.*${ROTOR}`).test(right)
}

/** 回す中身に、動く複素数（u+iv か、宣言した ζ・σ・τ）があるか */
const SHEET = /u\+iv|u\+vi|\\(?:zeta|sigma|tau|xi)(?![a-zA-Z])/

/** その行に出すボタン。もう入れた行は、誤りでも戻せるように */
export function motionOf(item: Row): Motion | null {
  if (item.param !== undefined || item.integralOf !== undefined || item.regionName !== undefined) return null
  if (isComplexTime(item.latex)) return 'time'
  if (isPathIntegral(item.latex)) return 'path'
  if (isTurnedReal(item.latex)) return SHEET.test(tidy(item.latex)) ? 'family' : 'turn'
  return null
}

export const MOTION_NAMES: Record<Motion, { on: string; title: string }> = {
  time: { on: '複素の時間でたどる', title: '時間を複素数の道に沿って動かし、解の値の動きと、途中の特異点を見ます（行き先の点をつかめます。道の行 C: t = … があれば、その道）' },
  path: { on: '経路を動かして見る', title: 'スライダーで動く経路と、s = 0・1 の経路、越える極を並べ、s ごとの積分・長さ・極までの距離をグラフにします' },
  family: { on: '長さを並べる', title: '回す前の面を横に並べ、同じ 2 本の線の長さを比べます（線の交わる点をつかめます）' },
  turn: { on: '元のベクトルを残す', title: '元の実部と虚部の矢印を止めて残し、回した実部の通り道の楕円を描きます' },
}

/** 入っているか。t ∈ ℂ と断った微分方程式の行は、初めから入っている（core の views/motion/time.rs の declared と同じ） */
export const motionOn = (item: Row): boolean => {
  if (typeof item.view?.motion === 'boolean') return item.view.motion
  return isComplexTime(item.latex) && PLANE.test(tidy(item.latex))
}

/** ボタンを押したときの書き換え。つまんで動かした点は、閉じても残す */
export function motionToggled(item: Row): Record<string, ViewValue | undefined> {
  const on = motionOn(item)
  const plain = motionOn({ ...item, view: undefined })
  return { motion: !on === plain ? undefined : !on }
}
