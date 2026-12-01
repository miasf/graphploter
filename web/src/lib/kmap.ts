// カルノー図の配置（計画 docs/plan-logic-circuits.md の BL4）。描くのは KarnaughMap.svelte、ここは数だけ（npm test で確かめる）。
//
// 変数 v0 … v(n−1)（v0 がいちばん上の桁）。前の変数を横（列）に置く: 2〜4 変数は 1 枚で、2 変数は列 v0・行 v1、3 変数は列 v0 v1・行 v2、4 変数は列 v0 v1・行 v2 v3。
// 5・6 変数は、先頭の 1・2 変数の値ごとに、残り 4 変数の図を並べる（2 枚・4 枚。D8）。行と列はグレイ符号の順（00・01・11・10）

export const GRAY2 = [0, 1, 3, 2]
export const GRAY1 = [0, 1]

export interface KmapLayout {
  n: number
  /** 図を分ける変数の数（0・1・2）と、図の数 */
  mapVars: number
  maps: number
  /** 行・列の変数の数 */
  rowVars: number
  colVars: number
  /** 表示の順の行・列の値（グレイ符号） */
  rowOrder: number[]
  colOrder: number[]
}

export function kmapLayout(n: number): KmapLayout | null {
  if (n < 2 || n > 6) return null
  const mapVars = Math.max(0, n - 4)
  const rest = n - mapVars
  const colVars = rest === 2 ? 1 : 2
  const rowVars = rest - colVars
  return {
    n,
    mapVars,
    maps: 1 << mapVars,
    rowVars,
    colVars,
    rowOrder: rowVars === 1 ? GRAY1 : GRAY2,
    colOrder: colVars === 1 ? GRAY1 : GRAY2,
  }
}

/** 図 map の、表示の行 r・列 c のマスの最小項の番号（列の変数が上の桁） */
export function cellMinterm(l: KmapLayout, map: number, r: number, c: number): number {
  return (((map << l.colVars) | l.colOrder[c]) << l.rowVars) | l.rowOrder[r]
}

/** 項（bits・mask。mask の立ったビットの変数は項に無い）がマス（最小項 m）を覆うか */
export function covers(bits: number, mask: number, m: number): boolean {
  return (m & ~mask) === bits
}

export interface Rect {
  map: number
  /** 表示の行・列の範囲（両端を含む） */
  r0: number
  r1: number
  c0: number
  c1: number
}

/** 表示の位置の集合を、続いた区間に分ける（端をまたぐ囲みは 2 つの区間になる） */
function runs(set: boolean[]): [number, number][] {
  const out: [number, number][] = []
  let start = -1
  set.forEach((on, k) => {
    if (on && start < 0) start = k
    if (!on && start >= 0) {
      out.push([start, k - 1])
      start = -1
    }
  })
  if (start >= 0) out.push([start, set.length - 1])
  return out
}

/** 項の囲みの四角（図ごとに、行の区間 × 列の区間。端・四隅をまたぐ囲みは 2・4 つの四角） */
export function groupRects(l: KmapLayout, bits: number, mask: number): Rect[] {
  const out: Rect[] = []
  for (let map = 0; map < l.maps; map++) {
    const rows = l.rowOrder.map((_, r) => l.colOrder.some((_, c) => covers(bits, mask, cellMinterm(l, map, r, c))))
    const cols = l.colOrder.map((_, c) => l.rowOrder.some((_, r) => covers(bits, mask, cellMinterm(l, map, r, c))))
    for (const [r0, r1] of runs(rows)) for (const [c0, c1] of runs(cols)) out.push({ map, r0, r1, c0, c1 })
  }
  return out
}

/** 図の見出しの値（行・列の値を 2 進で。'01' など） */
export function bitsLabel(value: number, width: number): string {
  return value.toString(2).padStart(width, '0')
}
