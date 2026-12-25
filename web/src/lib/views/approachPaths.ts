// 多変数の極限の「自分の経路」（issue 127）: ⚙ を出す行の見分けと、経路の並びの読み書き。画面を使わない計算だけ（テストする）。
// 計算・絵は core/src/views/approach.rs
import type { PlotItem } from '../types'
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
