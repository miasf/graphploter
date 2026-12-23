// 分野ごとの見方の絵（文書 25）の、数の並びだけの計算（three.js・画面を使わない。テストする）:
// 折れ線 → 線分、面の向き、かたまりの番号、たたいた所の当たり判定、マスの番号の札、▶ の間隔。
import type { SceneCells, SceneData, SceneTrack } from './scene.ts'
import { part } from './scene.ts'

/** 頂点 k の 3 つの数がどれも有限か */
export const finiteAt = (p: ArrayLike<number>, k: number): boolean => Number.isFinite(p[3 * k]) && Number.isFinite(p[3 * k + 1]) && Number.isFinite(p[3 * k + 2])

/**
 * 折れ線（NaN で切る）の頂点 from から count 個を、線分（2 点ずつ 6 個の数）にして out に詰める。線分の数を返す。
 * colors（頂点ごとの 3 つの数）があれば、同じ順に outColors に詰める
 */
export function packSegments(p: ArrayLike<number>, from: number, count: number, out: Float32Array, colors?: ArrayLike<number>, outColors?: Float32Array): number {
  let s = 0
  const end = Math.min(from + count, Math.floor(p.length / 3))
  let ok = from < end && finiteAt(p, from)
  for (let k = from; k + 1 < end; k++) {
    const next = finiteAt(p, k + 1)
    if (ok && next) {
      for (let j = 0; j < 6; j++) out[6 * s + j] = p[3 * k + j]
      if (colors && outColors) for (let j = 0; j < 6; j++) outColors[6 * s + j] = colors[3 * k + j]
      s++
    }
    ok = next
  }
  return s
}

/** before[c] = 初めの c 個の頂点だけで引ける線分の数（見せる頂点の数だけを変えるとき、詰め直さずに本数だけを変える） */
export function segmentsBefore(p: ArrayLike<number>): Uint32Array {
  const n = Math.floor(p.length / 3)
  const out = new Uint32Array(n + 1)
  for (let k = 1; k < n; k++) out[k + 1] = out[k] + (finiteAt(p, k - 1) && finiteAt(p, k) ? 1 : 0)
  return out
}

/** 同じ場所の頂点の組の番号（面の向きをなめらかにする。頂点ごとに 0, 1, …） */
export function weldGroups(p: ArrayLike<number>): { group: Uint32Array; count: number } {
  const n = Math.floor(p.length / 3)
  const group = new Uint32Array(n)
  const seen = new Map<string, number>()
  for (let k = 0; k < n; k++) {
    const key = `${p[3 * k]},${p[3 * k + 1]},${p[3 * k + 2]}`
    let g = seen.get(key)
    if (g === undefined) seen.set(key, (g = seen.size))
    group[k] = g
  }
  return { group, count: seen.size }
}

/** 三角形の並び（頂点 3 つずつ）の、頂点ごとの向き。同じ組の頂点は、隣の三角形の向きを面積の重みで平均する */
export function smoothNormals(p: ArrayLike<number>, weld: { group: Uint32Array; count: number }, out: Float32Array): void {
  const sum = new Float32Array(3 * weld.count)
  const n = Math.floor(p.length / 9)
  for (let t = 0; t < n; t++) {
    const a = 9 * t
    const [ux, uy, uz] = [p[a + 3] - p[a], p[a + 4] - p[a + 1], p[a + 5] - p[a + 2]]
    const [vx, vy, vz] = [p[a + 6] - p[a], p[a + 7] - p[a + 1], p[a + 8] - p[a + 2]]
    const nx = uy * vz - uz * vy
    const ny = uz * vx - ux * vz
    const nz = ux * vy - uy * vx
    if (!Number.isFinite(nx + ny + nz)) continue
    for (let j = 0; j < 3; j++) {
      const g = 3 * weld.group[3 * t + j]
      // 隣どうしで頂点の回り方が逆の三角形があっても打ち消し合わないように、向きをそろえて足す
      const s = sum[g] * nx + sum[g + 1] * ny + sum[g + 2] * nz < 0 ? -1 : 1
      sum[g] += s * nx
      sum[g + 1] += s * ny
      sum[g + 2] += s * nz
    }
  }
  for (let k = 0; k < 3 * n; k++) {
    const g = 3 * weld.group[k]
    const l = Math.hypot(sum[g], sum[g + 1], sum[g + 2]) || 1
    out[3 * k] = sum[g] / l
    out[3 * k + 1] = sum[g + 1] / l
    out[3 * k + 2] = sum[g + 2] / l
  }
}

/** 格子の点（横 w × 縦 h。下の行から）に張る三角形の、頂点の番号 */
export function gridTriangles(w: number, h: number): Uint32Array {
  const out = new Uint32Array(6 * (w - 1) * (h - 1))
  let k = 0
  for (let j = 0; j + 1 < h; j++) {
    for (let i = 0; i + 1 < w; i++) {
      const a = j * w + i
      for (const v of [a, a + 1, a + w + 1, a, a + w + 1, a + w]) out[k++] = v
    }
  }
  return out
}

/** 格子の点の、面の向き（左右の点の差 × 上下の点の差） */
export function gridNormals(p: ArrayLike<number>, w: number, h: number, out: Float32Array): void {
  for (let j = 0; j < h; j++) {
    const [low, high] = [Math.max(0, j - 1) * w, Math.min(h - 1, j + 1) * w]
    for (let i = 0; i < w; i++) {
      const [l, r, d, u] = [3 * (j * w + Math.max(0, i - 1)), 3 * (j * w + Math.min(w - 1, i + 1)), 3 * (low + i), 3 * (high + i)]
      const [ax, ay, az] = [p[r] - p[l], p[r + 1] - p[l + 1], p[r + 2] - p[l + 2]]
      const [bx, by, bz] = [p[u] - p[d], p[u + 1] - p[d + 1], p[u + 2] - p[d + 2]]
      const [nx, ny, nz] = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
      const s = 1 / (Math.sqrt(nx * nx + ny * ny + nz * nz) || 1)
      const k = 3 * (j * w + i)
      out[k] = nx * s
      out[k + 1] = ny * s
      out[k + 2] = nz * s
    }
  }
}

/** 頂点 v のかたまりの番号（pieces は始まりの頂点の番号。どのかたまりにも入らなければ −1） */
export function pieceOf(pieces: readonly number[], v: number): number {
  let lo = 0
  let hi = pieces.length
  while (lo < hi) {
    const mid = (lo + hi) >> 1
    if (pieces[mid] <= v) lo = mid + 1
    else hi = mid
  }
  return lo - 1
}

/** 画面の点 s から線分 ab までの距離と、いちばん近い所（0〜1） */
export function segmentDistance(sx: number, sy: number, ax: number, ay: number, bx: number, by: number): { d: number; t: number } {
  const dx = bx - ax
  const dy = by - ay
  const l2 = dx * dx + dy * dy
  const t = l2 > 0 ? Math.min(1, Math.max(0, ((sx - ax) * dx + (sy - ay) * dy) / l2)) : 0
  return { d: Math.hypot(ax + t * dx - sx, ay + t * dy - sy), t }
}

/** 画面の点 s の、三角形 abc の中での重み（外なら null） */
export function insideTriangle(sx: number, sy: number, a: readonly number[], b: readonly number[], c: readonly number[]): [number, number, number] | null {
  const det = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
  if (!(Math.abs(det) > 1e-9)) return null
  const u = ((b[1] - c[1]) * (sx - c[0]) + (c[0] - b[0]) * (sy - c[1])) / det
  const v = ((c[1] - a[1]) * (sx - c[0]) + (a[0] - c[0]) * (sy - c[1])) / det
  const w = 1 - u - v
  return u >= 0 && v >= 0 && w >= 0 ? [u, v, w] : null
}

/** 平面の点 (x, y) のマスの番号（下の行から。範囲の外なら −1） */
export function cellAt(cells: Pick<SceneCells, 'w' | 'h' | 'rect'>, x: number, y: number): number {
  const [x0, x1, y0, y1] = cells.rect
  const i = Math.floor(((x - x0) / (x1 - x0)) * cells.w)
  const j = Math.floor(((y - y0) / (y1 - y0)) * cells.h)
  return i >= 0 && i < cells.w && j >= 0 && j < cells.h ? j * cells.w + i : -1
}

/** 値の短い書き方（6 桁まで。マイナスは −） */
export const shortNumber = (v: number, digits = 6): string => (Number.isFinite(v) ? String(Number(v.toPrecision(digits))).replace('-', '−') : '—')

/** カーソルの札: 「(3, 5): 1」（番号の無いマスは値だけ）。番号の色分けに名前があれば「（余り 1）」を付ける。値が無いマスは null */
export function cellText(cells: SceneCells, k: number, v: number): string | null {
  const own = cells.texts[k]
  if (!own && !Number.isFinite(v)) return null
  const name = cells.kind === 'value' ? undefined : cells.labels[Math.round(v)]
  const value = own || (cells.unit ? `${shortNumber(v, 3)}${cells.unit}` : shortNumber(v))
  const text = name && name !== value ? `${value}（${name}）` : value
  const ix = cells.index
  if (!ix) return text
  const i = k % cells.w
  const j = Math.floor(k / cells.w)
  const at = [0, 1].map((c) => String(ix.first[c] + i * ix.right[c] + j * ix.up[c]).replace('-', '−'))
  return `(${at.join(', ')}): ${text}`
}

/** 相手と部分が合うコマの列 */
export function trackOf(scene: SceneData, layer: SceneTrack['layer'], index: number, part: SceneTrack['part']): SceneTrack | undefined {
  return scene.frames?.tracks.find((t) => t.layer === layer && (t.layer === 'arrows' || t.layer === 'cells' || t.index === index) && t.part === part)
}

/** 値の範囲を決めるための数の列（初めの絵の値と、全部のコマの値。▶ の間に色の範囲が変わらないように） */
export function valueLists(scene: SceneData, layer: SceneTrack['layer'], index: number, own: ArrayLike<number> | null): ArrayLike<number>[] {
  const t = trackOf(scene, layer, index, 'values') ?? trackOf(scene, layer, index, 'raised')
  return [...(own ? [own] : []), ...(t ? [part(scene, t)] : [])]
}

/** ▶ の 1 コマの長さ（ミリ秒）: 全部で約 6 秒。少ないコマ（1 歩ずつ）は 1 コマ 0.4 秒まで、多いコマは画面の 1 コマまで */
export function playInterval(count: number): number {
  return Math.min(400, Math.max(1000 / 60, 6000 / Math.max(count, 1)))
}
