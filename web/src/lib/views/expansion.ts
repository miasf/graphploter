// テイラー展開の行の「見せるもの」の ⚙（core/src/expansion/view.rs と同じ鍵・既定）。画面を使わない計算だけ（テストする）
import type { PlotItem } from '../types'
import type { ViewValue } from './panels'

type Row = Pick<PlotItem, 'latex' | 'param'> & { view?: PlotItem['view'] }

/** 見せるもの（item.view.exshow。空は足した所まで） */
export const SHOWS: readonly (readonly [string, string])[] = [
  ['whole', '元の式'],
  ['term', '選んだ 1 項'],
  ['', '足した所まで'],
  ['gap', '元の式 − 足した所まで'],
]

const plain = (latex: string) => latex.replace(/\\(?:left|right|displaystyle|limits)(?![a-zA-Z])|\\[,;:! ]|\s+/g, '')

/** 括弧の外のカンマで分ける */
function parts(text: string): string[] {
  const out = ['']
  let depth = 0
  for (const c of text) {
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    if (c === ',' && depth === 0) out.push('')
    else out[out.length - 1] += c
  }
  return out
}

/** `Taylor(…)` の引数。行の全体（縦の座標 = の右）がその形のときだけ */
function taylorArgs(latex: string): string[] | null {
  const m = /^(?:[xyzw]=)?\\operatorname\{[Tt]aylor\}\((.*)\)$/.exec(plain(latex))
  return m ? parts(m[1]) : null
}

/** 定義の式のまま書いた展開: Σ (1/k!) D^k f(a)[h,…,h]・Σ_{|α|≤N}・Σ f^{(k)}(a)/k! (x−a)^k */
function spelled(latex: string): boolean {
  const t = plain(latex)
  if (!/^(?:[xyzw]=)?\\sum_/.test(t)) return false
  return /\\sum_\{(?:\||\\lvert|\\vert)\\(?:alpha|beta|gamma|kappa|mu|nu)/.test(t) || /D\^\{?[a-z]\}?[A-Za-z]\(.*\)\[/.test(t) || /[A-Za-z]\^\{\([a-z]\)\}\(/.test(t)
}

/** ⚙ を出す行か（誤りの行にも。混合項・1 つの次数だけを書いた行には出さない） */
export function isExpansionRow(item: Row): boolean {
  if (item.param) return false
  const args = taylorArgs(item.latex)
  if (!args) return spelled(item.latex)
  return args.length === 4 && !/^\(.*,.*\)$/.test(args[3])
}

/** 別の関数の冪での展開か（2 つ目が、文字 1 つでも文字の組でもない） */
export function isPowersRow(item: Row): boolean {
  const second = taylorArgs(item.latex)?.[1]
  return second !== undefined && !/^(?:[A-Za-z]|\([A-Za-z](?:,[A-Za-z])+\))$/.test(second)
}

/** 変数の数（混合項を選べるのは 2 つ以上） */
export function variableCount(item: Row): number {
  const second = taylorArgs(item.latex)?.[1]
  if (second !== undefined) return second.startsWith('(') ? parts(second.slice(1, -1)).length : 1
  const point = /[a-zA-Z](?:\^\{?\\?[a-z]+\}?)?\(([^()]*)\)/.exec(plain(item.latex).replace(/^.*?(?:D|\\partial)\^/, ''))
  return point ? point[1].split(',').length : 1
}

/** 行に書いた次数が数なら、その数（スライダー・式なら null） */
export function writtenOrder(item: Row): number | null {
  const args = taylorArgs(item.latex)
  const t = args ? args[3] : (/\^\{?(\d+)\}?/.exec(plain(item.latex))?.[1] ?? /\\le(?:q|qslant)?(\d+)/.exec(plain(item.latex))?.[1] ?? '')
  return /^\d+$/.test(t) ? Number(t) : null
}

/** k 次の混合項の、指数の組の全部（x の指数が大きい順） */
export function monomials(k: number, count: number): string[] {
  if (count === 1) return [`${k}`]
  const out: string[] = []
  for (let a = k; a >= 0; a--) for (const rest of monomials(k - a, count - 1)) out.push(`${a},${rest}`)
  return out
}

/** 混合項の名前 `x²y` */
export function monomialName(mono: string, letters: readonly string[] = ['x', 'y', 'z']): string {
  const sup = (n: string) => [...n].map((d) => '⁰¹²³⁴⁵⁶⁷⁸⁹'[Number(d)]).join('')
  const text = mono
    .split(',')
    .map((a, i) => (a === '0' ? '' : letters[i] + (a === '1' ? '' : sup(a))))
    .join('')
  return text || '1'
}

/** 選んだ項の次数を変えたときの書き換え（混合項は次数が変わると外れる） */
export function pickDegree(k: number): Record<string, ViewValue | undefined> {
  return { exk: k, exmono: undefined, exshow: 'term' }
}

/** 見せるものを替えたときの書き換え。1 項を初めて選んだら、欄に出ている次数も書く（次数がスライダーの行でも、欄と図が合うように） */
export function pickShow(show: string, degree: number, picked: unknown): Record<string, ViewValue | undefined> {
  return show === 'term' && picked === undefined ? { exshow: show, exk: degree } : { exshow: show || undefined }
}
