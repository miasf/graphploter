// 多変数の極限の「自分の経路」（issue 127）: ⚙ を出す行の見分けと、経路の並びの読み書き。画面を使わない計算だけ（テストする）。
// 計算・絵は core/src/views/approach.rs
import type { MultiLimitResult, PlotItem } from '../types'
import type { ViewSettings } from './settings'

/** 計算エンジンへ送る鍵（経路の文を `;;` で区切る）と、画面だけの鍵（書いた LaTeX を改行で区切る） */
export const PATHS = 'paths'
export const PATHS_LATEX = 'panel.paths'

/** 2 変数・3 変数の極限の行か（⚙ を入れる前と後で変わらないように、式の文だけで決める） */
export function isManyLimit(item: Pick<PlotItem, 'latex' | 'param'>): boolean {
  if (item.param) return false
  const text = item.latex.replace(/\\(?:left|right|displaystyle|limits)(?![a-zA-Z])|\\[,;:! ]|\s+/g, '')
  const under = /^\\lim_\{((?:[^{}]|\{[^{}]*\})*)\}/.exec(text)?.[1] ?? ''
  const [from, to] = under.split(/\\(?:to|rightarrow)(?![a-z])/)
  if (to === undefined) return false
  const name = '(?:[A-Za-z]|\\\\[a-z]+)(?:_(?:\\w|\\{\\w+\\}))?'
  return new RegExp(`^(?:\\(${name}(?:,${name}){1,2}\\)|${name}(?:,${name}){1,2}|\\\\(?:mathbf|vec|boldsymbol)\\{\\w\\})$`).test(from)
}

/** 2 変数の極限の行か（ε と δ の ⚙ で、円板の半径 δ を選べる） */
export const isPairLimit = (item: Pick<PlotItem, 'latex' | 'param'>) => isManyLimit(item) && !/^\\lim_\{(?:\\left)?\(?[^{}()]*,[^{}()]*,[^{}()]*(?:\\right)?\)?\s*\\(?:to|rightarrow)/.test(item.latex.replace(/\s+/g, ''))

/** 欄に出す LaTeX の並び（空の欄も残す） */
export function pathsOf(view: ViewSettings | undefined): string[] {
  const text = view?.[PATHS_LATEX] ?? view?.[PATHS]
  if (typeof text !== 'string' || (text === '' && view?.[PATHS_LATEX] === undefined)) return []
  return view?.[PATHS_LATEX] !== undefined ? text.split('\n') : text.split(';;').map((t) => t.trim())
}

/** 欄の並びを ⚙ の値にする。読めない欄は空の文で送る（番号はそのまま）。`unread` は読めない欄の番号 */
export function putPaths(latex: readonly string[], toText: (latex: string) => string): { patch: Record<string, string | undefined>; unread: number[] } {
  const unread: number[] = []
  const texts = latex.map((l, k) => {
    if (l.trim() === '') return ''
    try {
      return toText(l).trim().replace(/;;/g, ' ')
    } catch {
      unread.push(k)
      return ''
    }
  })
  const none = latex.length === 0
  return { patch: { [PATHS]: none || texts.every((t) => t === '') ? undefined : texts.join(';;'), [PATHS_LATEX]: none ? undefined : latex.map((l) => l.replace(/\n/g, ' ')).join('\n') }, unread }
}

/** 自分で置いた経路で値が違うと分かったか（計算エンジンの注の頭） */
export const ownPathsDiffer = (item: Pick<PlotItem, 'scene'>): boolean => !!item.scene?.notes.some((n) => n.startsWith('極限なし'))

/** 自分で置いた経路を図に描いたか（描いた行では、決まった経路の線は描かない） */
export const ownPathsDrawn = (item: Pick<PlotItem, 'scene'>): boolean => !!item.scene?.lines.some((l) => l.name.startsWith('経路 '))

/** 式の下の表に出す、経路ごとの値（図に線を描いたか）と、全部の経路から言えること */
export interface PathNotes { values: ({ text: string; drawn: boolean } | null)[]; verdict: string }

const PATH_NOTE = /^経路 (\d+): (.*)$/s
const VERDICT = /^(?:極限なし|置いた経路 |どの経路でも値が決まらない)/

/** 計算エンジンの注（approach.rs の scene）を、表の行に分ける。線を描いたのは、値を調べられた経路（読めない・近づかない経路は、わけが書いてある） */
export function pathNotes(notes: readonly string[], count: number): PathNotes {
  const values: PathNotes['values'] = Array.from({ length: count }, () => null)
  for (const n of notes) {
    const m = PATH_NOTE.exec(n)
    const k = m ? Number(m[1]) - 1 : -1
    if (m && k in values) values[k] = { text: m[2], drawn: /^(?:\$|≈|[+−]∞ に発散|振動|定義されません$|決められません$|t → 0⁺ で )/.test(m[2]) }
  }
  return { values, verdict: notes.find((n) => VERDICT.test(n)) ?? '' }
}

/** 表に出した注か（注の行では繰り返さない） */
export const inPathTable = (note: string): boolean => PATH_NOTE.test(note) || VERDICT.test(note)

/** 計算エンジンの名前（x・x1・alpha）→ LaTeX */
const tex = (name: string) => {
  const m = /^([A-Za-z])_?(\d+)$/.exec(name)
  return m ? `${m[1]}_{${m[2]}}` : name.length === 1 ? name : `\\${name}`
}
/** 点のずれ: 0 なら「t」、1 なら「1+t」 */
const from = (a: number, move: string) => (a === 0 ? move : move === '0' ? String(a) : move.startsWith('-') ? `${a}${move}` : `${a}+${move}`)
const at = (point: readonly number[], moves: readonly string[]) => `\\left(${point.map((a, k) => from(a, moves[k])).join(',')}\\right)`

const POWERS: Record<string, string> = { '²': '^2', '³': '^3' }
const PARTS: Record<string, string> = { '½': '\\frac12', '¼': '\\frac14' }

/**
 * 決まった経路の文（計算エンジンの `PathKind::describe`。「y = ½x²（x > 0）」「y − 2 = −(x − 1)」）→ 欄に書ける式。2 変数の、左辺が変数 1 つの式だけ。
 * 読めなければ null
 */
export function pathLatex(text: string, vars: readonly string[]): string | null {
  const m = /^(\S+)(?: ([−+]) (\S+))? = (.+?)(?:（.*）)?$/.exec(text)
  if (!m || vars.length !== 2 || !vars.includes(m[1])) return null
  const plain = (s: string) => s.replace(/−/g, '-').replace(/[²³]/g, (c) => POWERS[c]).replace(/[½¼]/g, (c) => PARTS[c]).replace(/\s+/g, '')
  const other = vars[m[1] === vars[0] ? 1 : 0]
  const right = plain(m[4]).split(other).map((s) => (/^[\d\\a-z+\-^().{}]*$/.test(s) ? s : null))
  if (right.includes(null)) return null
  const shift = m[2] ? `${m[2] === '−' ? '' : '-'}${plain(m[3])}` : ''
  const body = right.join(tex(other))
  return `${tex(m[1])}=${shift}${shift && !body.startsWith('-') ? '+' : ''}${body}`
}

/**
 * ［経路ごとの値］を押したときの経路: 軸に沿う道・斜めの直線・放物線と、決まった経路の中で値の違った 2 本（曲がった道でだけ違う式でも、
 * 食い違いが表に出るように）
 */
export function usualPaths(result: Pick<MultiLimitResult, 'vars' | 'point' | 'verdict' | 'a' | 'b' | 'paths'>): string[] {
  const { vars, point } = result
  if (vars.length !== 2) return [['t', '0', '0'], ['0', 't', '0'], ['0', '0', 't'], ['t', 't', '0'], ['t', 't', 't']].map((m) => at(point, m))
  const out = [['t', '0'], ['0', 't'], ['t', 't'], ['t', 't^2']].map((m) => at(point, m))
  if (result.verdict !== 'differ' && result.verdict !== 'oscillates') return out
  // 上の 4 本と同じ道（直線 y = b・x = a・傾き 1 と、放物線 y − b = (x − a)²）は足さない
  const num = (v: number) => String(v).replace('-', '−')
  const [x, y] = vars.map((v, k) => (point[k] === 0 ? v : point[k] < 0 ? `${v} + ${num(-point[k])}` : `${v} − ${num(point[k])}`))
  const texts = [`${vars[1]} = ${num(point[1])}`, `${vars[0]} = ${num(point[0])}`, `${y} = ${x}`, `${y} = ${point[0] === 0 ? x : `(${x})`}²`]
  const usual = new Set(texts.map((t) => pathLatex(t, vars)))
  for (const k of [result.a, result.b]) {
    const p = result.paths[k]
    const latex = p && pathLatex(p.text, vars)
    if (latex && !usual.has(latex) && !out.includes(latex)) out.push(latex)
  }
  return out
}

/** 傾きの文字の候補 */
const SLOPES = ['m', 'k', 'a', 'c', 's', 'q', 'p']

/** 傾きが動く直線の経路と、足すスライダーの名前（使っていない文字。全部使われていれば m_1, m_2, …） */
export function slopePath(result: Pick<MultiLimitResult, 'vars' | 'point'>, taken: ReadonlySet<string>): { name: string; latex: string } {
  const used = new Set([...taken, ...result.vars, 't', 'e', 'i'])
  let name = SLOPES.find((n) => !used.has(n))
  for (let k = 1; name === undefined; k++) if (!used.has(`m${k}`)) name = `m${k}`
  const shown = name.length > 1 ? `m_{${name.slice(1)}}` : name
  return { name, latex: at(result.point, ['t', `${shown}t`]) }
}

/** もう、スライダーで動く経路があるか */
export const hasSlope = (paths: readonly string[], params: readonly string[]): boolean =>
  paths.some((p) => params.some((n) => p.replace(/\\[A-Za-z]+/g, ' ').replace(/_\{?(\d+)\}?/g, '$1').includes(n)))
