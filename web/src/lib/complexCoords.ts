// ⚙「座標を複素数にする」（x → x + i w、y → y + i w₂、z → z + i w₃。6 次元で見る）の出し分けと、次元の出し入れ。
// 入れると次元が 6 未満なら 6 にする。外したら、入れる前の次元と表示する軸に戻す（文書 14 の区切りの直し 組 A。
// 前は外しても 6 次元のまま残り、行列の定義の列ベクトルが矢印から先の無い線に変わった）

import type { Space } from './types'
import { resizeSpace } from './params.ts'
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

/** 入れる前の次元と表示する軸（外したら戻す。保存データにも入る） */
export interface ComplexFrom {
  dims: number
  axes: [number, number, number]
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
 */
export function complexCoordsOn(space: Space): Space | null {
  if (space.dims >= COMPLEX_DIMS) return null
  return { ...resizeSpace(space, COMPLEX_DIMS), complexFrom: space.complexFrom ?? { dims: space.dims, axes: [...space.axes] } }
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
  const f = v as { dims?: unknown; axes?: unknown }
  const d = f.dims
  if (typeof d !== 'number' || !Number.isInteger(d) || d < 3 || d >= dims) return undefined
  const a = f.axes
  if (!Array.isArray(a) || a.length !== 3) return undefined
  if (!a.every((k) => typeof k === 'number' && Number.isInteger(k) && k >= 0 && k < d) || new Set(a).size !== 3) return undefined
  return { dims: d, axes: [a[0], a[1], a[2]] }
}
