// ⚙「座標を複素数にする」（x → x + i w、y → y + i w₂、z → z + i w₃。6 次元で見る）の出し分けと、次元の出し入れ。
// 入れると次元が 6 未満なら 6 にする。外したら、入れる前の次元と表示する軸に戻す（文書 14 の区切りの直し 組 A。
// 前は外しても 6 次元のまま残り、行列の定義の列ベクトルが矢印から先の無い線に変わった）

import type { Space } from './types'
import { prettyName, resizeSpace } from './params.ts'
import { LINEAR_ROW } from './linearKeys.ts'

/** 座標を複素数にしたときの次元（x, y, z と虚部 w, w₂, w₃） */
export const COMPLEX_DIMS = 6

/** ⚙ の欄を出すかを決める、行の様子 */
export interface ComplexCoordsRow {
  /** 媒介変数（範囲の欄）の数 */
  params: number
  /** パラメータ（スライダー）の行 */
  param: boolean
  /** 媒介変数を使わない組 (p, q) の点の行（文書 18 の区切りの決めごと 10） */
  realPoint: boolean
  /** 計算エンジン用の式（latexToText の後） */
  text: string
  /** 計算の結果の行の種類（まだ無ければ undefined） */
  kind?: string
  /** 行列の定義の行 A = (…) */
  matrix: boolean
  /** 今、入れているか */
  on: boolean
}

/**
 * ⚙ に「座標を複素数にする」を出すか。入れたままの行には、外せるようにいつも出す。
 * 線形写像の行（`@linear(…)`。図は x, y, z を表示しているときにしか描けない）と、行列の定義の行（x, y, z を使わない）には出さない
 */
export function complexCoordsOffered(r: ComplexCoordsRow): boolean {
  if (r.on) return true
  if (r.params > 0 || r.param || r.realPoint || r.matrix) return false
  return !LINEAR_ROW.test(r.text) && !/^線形写像 x ↦/.test(r.kind ?? '')
}

/** 座標を複素数にした行での、虚部の座標の呼び名（w は x の虚部、w₂ は y の虚部、w₃ は z の虚部） */
export function partName(name: string): string {
  return { w: 'Im x', w1: 'Im x', w2: 'Im y', w3: 'Im z' }[name] ?? prettyName(name)
}

/**
 * 宣言 $(x,y,z)\in\mathbb C^3$ を使った行の、座標の呼び名（計算エンジンの説明「宣言 …: x = Re x, y = Im x, z = Re y, w = Im y, …。」から）。
 * 式の値のような長い名前と、名前の無い成分（「成分 1」）は使わない。宣言を使っていない行は null
 */
export function declaredNames(kind: string | undefined): Record<string, string> | null {
  const all = placedNames(kind)
  return all && Object.fromEntries(Object.entries(all).filter(([, name]) => fits(name)))
}

/** 軸・スライダーに出せる名前か（Re(cosh t)・Im(t²−1) は出す） */
const fits = (name: string) => name.length <= 12 && !name.startsWith('成分')

/** 同じ説明の、長い名前も含む全部の呼び名（ほかの行と食い違わないかを見るため） */
export function placedNames(kind: string | undefined): Record<string, string> | null {
  const list = /宣言 [^:。]*: (x = [^。）]*(?:）[^。）]*)*)/.exec(kind ?? '')?.[1]
  if (!list) return null
  const out: Record<string, string> = {}
  for (const one of list.split(/, (?=(?:[yzw]|w[₀-₉]+) = )/)) {
    const m = /^([xyzw])([₀-₉]*) = (.+)$/.exec(one)
    if (m) out[m[1] + [...m[2]].map((c) => '₀₁₂₃₄₅₆₇₈₉'.indexOf(c)).join('')] = m[3]
  }
  return out
}

/** 説明の「（w を動かした跡の面。色は w）」を、座標の呼び名で（宣言の行は Im y、座標を複素数にした行 on は Im x）。色は下の帯に名前がある */
export function sweptName(kind: string, on: boolean): string {
  const given = declaredNames(kind)
  if (!given && !on) return kind
  return kind.replace(/（(w[₀-₉]*) を動かした跡の面。色は \1）/, (_, n: string) => {
    const plain = n.replace(/[₀-₉]/g, (c) => String('₀₁₂₃₄₅₆₇₈₉'.indexOf(c)))
    return `（${given?.[plain] ?? (on ? partName(plain) : n)} を動かした跡の面）`
  })
}

/** 一覧の行（宣言を使った行の全部の呼び名か、使わずに座標で描いた行の null）の、軸に出す共通の呼び名。食い違えば null（座標の名前のまま） */
export function sharedNames(rows: readonly (Record<string, string> | null)[]): Record<string, string> | null {
  const out: Record<string, string> = {}
  for (const row of rows) {
    if (row === null) return null
    for (const [n, name] of Object.entries(row)) {
      if ((out[n] ?? name) !== name) return null
      out[n] = name
    }
  }
  return rows.length > 0 ? Object.fromEntries(Object.entries(out).filter(([, name]) => fits(name))) : null
}

/**
 * 式のすぐ下に ℂ を出すか: x, y, z の等式（虚部の w, w₂, w₃ をもう使っている式は除く）と、入れたままの行。
 * y = f(x) などの行は ⚙ から入れる（どの行にも出すと、一覧の行が 1 段ずつ伸びる）
 */
export function complexButtonOffered(offered: boolean, on: boolean, kind: string | undefined, hidden: readonly string[]): boolean {
  return on || (offered && hidden.length === 0 && /^陰関数(?!（不等式)/.test(kind ?? ''))
}

/** 入れる前の次元と表示する軸（外したら戻す。保存データにも入る） */
export interface ComplexFrom {
  dims: number
  axes: [number, number, number]
  /** 2D の表示だった（虚部は 3D でしか見えないので、入れると 3D にする） */
  flat?: true
}

/** x, y だけの式を複素数にしたとき表示する軸: x, y と x の虚部。残る y の虚部 w₂ を動かすと、解の面の全体になる */
const PLANE_AXES: [number, number, number] = [0, 1, 3]

/** 式が文字 z を使うか（\\frac などの命令・\\operatorname{…} の名前の中の z は数えない） */
export function mentionsZ(latex: string): boolean {
  return latex.replace(/\\(operatorname\*?|mathrm|text)\{[^{}]*\}|\\[A-Za-z]+/g, ' ').includes('z')
}

/** 座標の名前の一覧（行が使う名前）を描くのに要る次元（w なら 4、w₂ なら 5。x, y, z だけなら 3） */
export function dimsFor(names: Iterable<string>): number {
  let n = 3
  for (const name of names) {
    if (name === 'w') n = Math.max(n, 4)
    const m = /^w(\d+)$/.exec(name)
    if (m) n = Math.max(n, Number(m[1]) + 3)
  }
  return n
}

/**
 * 入れたときの空間の設定（変えないなら null）。次元が 6 未満なら 6 にし、入れる前の次元と軸を覚える
 * （ほかの行がもう入れていて覚えがあれば、その覚えを引き継ぐ）
 * @param plane z を使う行が 1 つも無い（x, y だけの式）。z の軸は要らないので、代わりに x の虚部を出す
 * @param flat 今は 2D の表示
 */
export function complexCoordsOn(space: Space, plane = false, flat = false): Space | null {
  if (space.dims >= COMPLEX_DIMS) return null
  const next = resizeSpace(space, COMPLEX_DIMS)
  const usual = space.axes.every((a, i) => a === i)
  return {
    ...next,
    axes: plane && usual ? [...PLANE_AXES] : next.axes,
    complexFrom: space.complexFrom ?? { dims: space.dims, axes: [...space.axes], ...(flat ? { flat: true as const } : {}) },
  }
}

/**
 * 外したときの空間の設定（変えないなら null）。
 * - ほかに入れたままの行があれば、そのまま（覚えも残す）
 * - 入れた後に次元を自分で変えていたら（6 でなくなった）、次元はそのままにして覚えだけ消す
 * - そうでなければ、入れる前の次元（ほかの行が w などを使っていれば、それを描ける次元）と表示する軸に戻す。
 *   断面の値・範囲・回転角は resizeSpace と同じく、残る座標（の組）のものを引き継ぐ
 * @param needed ほかの行が使う座標を描くのに要る次元（dimsFor）
 */
export function complexCoordsOff(space: Space, othersOn: boolean, needed: number): Space | null {
  const from = space.complexFrom
  if (!from || othersOn) return null
  const rest: Space = { ...space }
  delete rest.complexFrom
  const n = Math.max(3, from.dims, needed)
  if (space.dims !== COMPLEX_DIMS || n >= space.dims) return rest
  const next = resizeSpace(rest, n)
  return from.axes.every((a) => a < n) ? { ...next, axes: [...from.axes] } : next
}

/** 保存データの覚え（壊れていれば undefined）。今の次元より小さく、軸が 3 つの別々の座標のときだけ使う */
export function savedComplexFrom(v: unknown, dims: number): ComplexFrom | undefined {
  if (!v || typeof v !== 'object') return undefined
  const f = v as { dims?: unknown; axes?: unknown; flat?: unknown }
  const d = f.dims
  if (typeof d !== 'number' || !Number.isInteger(d) || d < 3 || d >= dims) return undefined
  const a = f.axes
  if (!Array.isArray(a) || a.length !== 3) return undefined
  if (!a.every((k) => typeof k === 'number' && Number.isInteger(k) && k >= 0 && k < d) || new Set(a).size !== 3) return undefined
  return { dims: d, axes: [a[0], a[1], a[2]], ...(f.flat === true ? { flat: true as const } : {}) }
}
