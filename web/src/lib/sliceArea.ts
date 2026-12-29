// 断面の積分のグラフ A(c)（文書 10 の SL6・D6）の、three.js・Svelte に依存しない部分（テストのため）。
// 計算エンジン（core/src/slice_area.rs）は、縦の座標 c のチェビシェフ・ロバットの点ごとの A(c) を返す。点は 9 → 17 → 33 → 65 と増やして頼み、
// 前の点は全部次の点に含まれる（計算エンジンが覚えた値を使う）。グラフは点の補間多項式（重心形）を描き、範囲の外は 0

/** 頼む点の数の段（粗い順。D6・SL6 の 2） */
export const SLICE_STAGES = [9, 17, 33, 65] as const

/** グラフの高さ（px） */
export const SLICE_GRAPH_HEIGHT = 72

export interface SliceAreaData {
  /** 点を置いた範囲（領域が縦の座標で広がる範囲と、断面を動かす範囲の重なり）。空なら null（A ≡ 0） */
  support: [number, number] | null
  /** ∫ A dc（計算できない点があれば NaN） */
  total: number
  /** 誤差が目標に届かなかった点がある */
  approximate: boolean
  /** 点の位置（小さい順）と値（計算できない点は NaN） */
  c: number[]
  a: number[]
  /**
   * 座標面の上の積分（文書 10 の SL13・D24）の合計の種類: 'area' は ∫A dc（c が面からの距離）、'volume' は ∭ f dV（c が長さでない。
   * A を積分しても体積にならない）。平面の断面では無い
   */
  totalKind?: 'area' | 'volume'
}

/**
 * 計算エンジンの返した列（[範囲の下, 上, 合計, 近似か, 点の数, c…, A…]。座標面の上の積分は最後に合計の種類（0: ∫A dc、1: ∭ f dV）。SL13）を読む。
 * 形が合わなければ null
 */
export function readSliceArea(v: ArrayLike<number>): SliceAreaData | null {
  if (v.length < 5) return null
  const n = v[4]
  if (!Number.isInteger(n) || n < 0 || (v.length !== 5 + 2 * n && v.length !== 6 + 2 * n)) return null
  const c = Array.from({ length: n }, (_, k) => v[5 + k])
  const a = Array.from({ length: n }, (_, k) => v[5 + n + k])
  const support: [number, number] | null = Number.isFinite(v[0]) && Number.isFinite(v[1]) && n > 0 ? [v[0], v[1]] : null
  const out: SliceAreaData = { support, total: v[2], approximate: v[3] !== 0, c, a }
  if (v.length === 6 + 2 * n) out.totalKind = v[5 + 2 * n] === 1 ? 'volume' : 'area'
  return out
}

/** 次に頼む点の数（もう最後の段なら undefined） */
export function nextStage(n: number): number | undefined {
  return SLICE_STAGES.find((s) => s > n)
}

/**
 * c での A の値: 範囲の外は 0。範囲の中は点の補間多項式（チェビシェフ・ロバットの点の重心形。点の上ではその値）。
 * 計算できない点があれば、その両隣の点の間は NaN、ほかは隣の点の間の直線
 */
export function sliceAreaAt(d: SliceAreaData, c: number): number {
  if (!d.support || d.c.length === 0) return 0
  const [lo, hi] = d.support
  if (c < lo || c > hi) return 0
  const n = d.c.length
  if (n === 1) return d.a[0]
  if (d.a.every(Number.isFinite)) {
    // 重心形: 重み (−1)^k、両端は半分
    let num = 0
    let den = 0
    for (let k = 0; k < n; k++) {
      const dx = c - d.c[k]
      if (dx === 0) return d.a[k]
      const w = (k % 2 === 0 ? 1 : -1) * (k === 0 || k === n - 1 ? 0.5 : 1)
      num += (w / dx) * d.a[k]
      den += w / dx
    }
    return num / den
  }
  // 計算できない点がある: 直線でつなぐ
  let k = 0
  while (k < n - 2 && d.c[k + 1] < c) k++
  const t = (c - d.c[k]) / (d.c[k + 1] - d.c[k] || 1)
  return d.a[k] + (d.a[k + 1] - d.a[k]) * t
}

/** グラフの縦の範囲（0 を含む。すべて 0 なら [0, 1]）と、横の範囲 range の上に描く点の列（範囲の外は 0。端で縦に落ちる） */
export function sliceCurve(d: SliceAreaData, range: [number, number], samples = 160): { points: [number, number][]; yRange: [number, number] } {
  const [lo, hi] = range
  const points: [number, number][] = []
  const push = (c: number) => points.push([c, sliceAreaAt(d, c)])
  if (d.support) {
    const [a, b] = d.support
    // 範囲の外の 0 の所と、範囲の端（0 から値へ縦に上がる）
    if (a > lo) points.push([lo, 0], [a, 0])
    for (let j = 0; j <= samples; j++) push(a + ((b - a) * j) / samples)
    // 点そのものも入れる（補間が点を必ず通るように。細い山を取りこぼさない）
    for (const c of d.c) push(c)
    if (b < hi) points.push([b, 0], [hi, 0])
    points.sort((p, q) => p[0] - q[0] || 0)
  } else {
    points.push([lo, 0], [hi, 0])
  }
  let min = 0
  let max = 0
  for (const [, v] of points) {
    if (!Number.isFinite(v)) continue
    min = Math.min(min, v)
    max = Math.max(max, v)
  }
  if (!(max > min)) max = min + 1
  return { points, yRange: [min, max] }
}

/** 点の列 → SVG の path（幅 w・高さ h、上下に pad の余白。計算できない点で線を切る） */
export function slicePath(points: [number, number][], range: [number, number], yRange: [number, number], w: number, h: number, pad = 6): string {
  const x = (c: number) => ((c - range[0]) / (range[1] - range[0])) * w
  const y = (v: number) => pad + (1 - (v - yRange[0]) / (yRange[1] - yRange[0])) * (h - 2 * pad)
  let out = ''
  let pen = false
  for (const [c, v] of points) {
    if (!Number.isFinite(v)) {
      pen = false
      continue
    }
    out += `${pen ? 'L' : 'M'}${x(c).toFixed(2)} ${y(v).toFixed(2)}`
    pen = true
  }
  return out
}

/** 横の位置（px。0〜w）→ c（範囲 range の中に収める） */
export function cAtX(px: number, range: [number, number], w: number): number {
  const t = Math.min(1, Math.max(0, w > 0 ? px / w : 0))
  return range[0] + (range[1] - range[0]) * t
}

/** 縦の値 → グラフの縦の位置（px。slicePath と同じ決め方） */
export function yOf(v: number, yRange: [number, number], h: number, pad = 6): number {
  return pad + (1 - (v - yRange[0]) / (yRange[1] - yRange[0])) * (h - 2 * pad)
}

/**
 * 断面の積分を頼み直すかを決める鍵: 式・パラメータ・定義・次元・軸（巡回済み）・回転・断面の値・範囲で重ねる名前・設定の箱・縦の範囲。
 * **断面の位置・画面の範囲（計算する範囲 R）・細かさ・印は入れない**（位置を動かしても頼み直さない。SL6 の 2）
 */
export function sliceAreaKey(req: {
  source: string
  params: unknown
  definitions?: string
  space: unknown
  stacks?: unknown
  ranges?: unknown
  coord?: unknown
  home?: unknown
  complexMode?: unknown
  complexCoords?: unknown
  /** 座標面（SL13）: 写像・名前・並びと、座標の作る範囲（依頼の範囲） */
  surface?: unknown
  domain?: unknown
}, range: [number, number]): string {
  const { source, params, definitions, space, stacks, ranges, coord, home, complexMode, complexCoords, surface, domain } = req
  const key = [source, params, definitions ?? '', space, stacks ?? {}, ranges ?? {}, coord ?? null, home ?? null, complexMode ?? null, complexCoords ?? false, range]
  // 座標面のときだけ足す（平面の断面の鍵は今までと同じ）
  if (surface) key.push(surface, domain ?? null)
  return JSON.stringify(key)
}
