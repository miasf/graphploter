// 値の決まる行（b = 2a・c = b − a）を、元のスライダーと同じ瞬間の組にそろえる。
//
// 行ごとに計算エンジンへ頼むと、返事は 1 行ずつ届く。その間に作った依頼は、新しい a と古い c を 1 つの図に混ぜる
// （y = (c − a)x はいつも 0 なのに、a を速く動かすと傾いた）。a が動いたら、軽い行はその場で上流から順に計算し直し、
// 図・小窓・GPU の値・範囲の式に同じ組を渡す。重い行（長い Σ や積分）は画面を止めないよう計算エンジンの返事を待ち、
// それを使う図には、その値を出したときの元の値を渡す（1 歩遅れても、組はそろう）。

import type { ParamValue } from './types.ts'

export type Params = Record<string, ParamValue>

/** 値の決まる行 1 つ。uses は、直前の計算が使ったパラメータの名前 */
export interface DerivedRow {
  id: number
  name: string
  uses: string[]
}

/** この時間（ms）を超えた行は、画面の側では計算しない */
export const HEAVY_MS = 3

/**
 * 変わった名前 changed の下流にある行を、使う値が先に決まる順に並べる。
 * 自分に戻ってくる組（b = c, c = b）は、順が決まらないので入れない
 */
export function downstream<R extends DerivedRow>(rows: readonly R[], changed: readonly string[]): R[] {
  const moving = new Set(changed)
  const touched: R[] = []
  for (let more = true; more; ) {
    more = false
    for (const r of rows) {
      if (moving.has(r.name) || !r.uses.some((n) => moving.has(n))) continue
      moving.add(r.name)
      touched.push(r)
      more = true
    }
  }
  const out: R[] = []
  const left = new Set(touched)
  for (let more = true; more; ) {
    more = false
    for (const r of touched) {
      if (!left.has(r) || [...left].some((o) => r.uses.includes(o.name))) continue
      left.delete(r)
      out.push(r)
      more = true
    }
  }
  return out
}

/**
 * changed の下流を、上流から順に計算し直す。evaluate は 1 行の値（計算できない・重いなら null）。
 * 返すのは、値の変わった行（moved）と、計算エンジンの返事を待つ行（waiting。その下流も待つ）
 */
export function settle<R extends DerivedRow>(
  rows: readonly R[],
  changed: readonly string[],
  params: Params,
  evaluate: (row: R, params: Params) => number | null,
): { moved: { row: R; value: number }[]; waiting: R[] } {
  const now = { ...params }
  const moved: { row: R; value: number }[] = []
  const waiting: R[] = []
  const late = new Set<string>()
  for (const row of downstream(rows, changed)) {
    const value = row.uses.some((n) => late.has(n)) ? null : evaluate(row, now)
    if (value === null || !Number.isFinite(value)) {
      late.add(row.name)
      waiting.push(row)
      continue
    }
    if (now[row.name]?.re === value) continue
    now[row.name] = { re: value, im: 0, complex: false }
    moved.push({ row, value })
  }
  return { moved, waiting }
}

const same = (a: ParamValue | undefined, b: ParamValue | undefined) => a?.re === b?.re && a?.im === b?.im

/** 値 used の組が、今の値 now とずれているか（names だけを比べる） */
export const outdated = (used: Params, now: Params, names: readonly string[]) => names.some((n) => !same(used[n], now[n]))

/**
 * 図の依頼に渡す値の組。uses の中に返事待ちの行があれば、その値を出したときの元の値に合わせる。
 * basis は「返事待ちの行の名前 → その値を出したときの、使った値」。下流の行から決め、その行が使った値はもう決まったものとする
 * （c = b − a を出したときの b と a を、b の最新の返事で上書きしない）。並んだ 2 つの行の元の値が食い違うなら、そろう組が無いので null
 */
export function consistentParams(now: Params, uses: readonly string[], basis: ReadonlyMap<string, Params>): Params | null {
  const parts = (n: string) => Object.keys(basis.get(n) ?? {})
  /** n の値をたどると出てくる、返事待ちの行 */
  const above = (n: string, seen = new Set<string>()): Set<string> => {
    for (const m of parts(n)) if (!seen.has(m)) { seen.add(m); above(m, seen) }
    return seen
  }
  const fixed = new Map<string, ParamValue>()
  let open = [...new Set(uses)].filter((n) => basis.has(n))
  while (open.length > 0) {
    const name = open.find((n) => !open.some((o) => o !== n && above(o).has(n))) ?? open[0]
    open = open.filter((n) => n !== name)
    for (const [n, v] of Object.entries(basis.get(name)!)) {
      const had = fixed.get(n)
      if (had && !same(had, v)) return null
      fixed.set(n, v)
      open = open.filter((o) => o !== n)
    }
  }
  if (fixed.size === 0) return now
  const out = { ...now }
  for (const [n, v] of fixed) if (n in out) out[n] = v
  return out
}
