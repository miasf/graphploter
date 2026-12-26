// 複素数の行の 3D の小窓（ComplexSurface.svelte）の、画面に依らない中身: 値の格子 → 高さと色の面、投影、奥からの順。
// 値は計算エンジンの答え。ここでは面の張り方だけを決める

import { compress, type HeightKind, type Point, type Turn4 } from './complexRow.ts'

/**
 * 偏角の色と、絶対値が 2 倍になるごとの明暗の縞（本体の色の図と同じ式。surfaceMaterial・volumeMaterial の argColor）。0〜255
 */
export function argColor([re, im]: Point): [number, number, number] {
  const hue = Math.atan2(im, re) / (2 * Math.PI)
  const t = Math.log2(Math.max(Math.hypot(re, im), 1e-30))
  const m = 0.72 + 0.28 * (t - Math.floor(t))
  const mod = (v: number) => ((v % 6) + 6) % 6
  // 式の色は光の強さなので、画面の値（sRGB）に直す
  const srgb = (v: number) => (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055)
  return [0, 4, 2].map((d) => Math.round(255 * srgb(m * (0.15 + 0.85 * Math.min(1, Math.max(0, Math.abs(mod(hue * 6 + d) - 3) - 1)))))) as [number, number, number]
}

/** 押した点・値の高さ */
export function heightOf([re, im]: readonly [number, number] | Point, kind: HeightKind, squeezed = false): number {
  if (kind === 're') return re
  if (kind === 'im') return im
  if (kind === 'arg') return Math.atan2(im, re)
  const abs = Math.hypot(re, im)
  return squeezed ? compress(abs) : abs
}

export interface Cell {
  /** 4 つの角（格子の番号） */
  at: [number, number, number, number]
  /** 色を決める値（角の平均） */
  value: [number, number]
}

/** 隣の値へ飛んでいるか（主値の切れ目・極）。枠の高さ half に比べて小さい差は、つながっているとみなす */
export function jumps(a: Point, b: Point, half: number): boolean {
  const d = Math.hypot(a[0] - b[0], a[1] - b[1])
  return d > 0.15 * half && d > 0.6 * (Math.hypot(...a) + Math.hypot(...b))
}

/** (n + 1) × (n + 1) の値の格子の、張ってよい四角。値の無い角・切れ目をまたぐ四角は張らない */
export function cellsOf(values: readonly (Point | null)[], n: number, kind: HeightKind, half: number): Cell[] {
  const out: Cell[] = []
  for (let j = 0; j < n; j++) {
    for (let i = 0; i < n; i++) {
      const k = j * (n + 1) + i
      const at: Cell['at'] = [k, k + 1, k + n + 2, k + n + 1]
      const w = at.map((m) => values[m])
      if (w.some((v) => !v)) continue
      const c = w as Point[]
      if (c.some((v, m) => jumps(v, c[(m + 1) % 4], half))) continue
      // 偏角の高さは、−π と π の間を壁でつながない
      if (kind === 'arg' && c.some((v, m) => Math.abs(heightOf(v, 'arg') - heightOf(c[(m + 1) % 4], 'arg')) > Math.PI)) continue
      out.push({ at, value: [(c[0][0] + c[1][0] + c[2][0] + c[3][0]) / 4, (c[0][1] + c[1][1] + c[2][1] + c[3][1]) / 4] })
    }
  }
  return out
}

/** 高さの枠 [下, 上]: 値の多くが入る広さ。0 を含める */
export function heightRange(heights: readonly number[], kind: HeightKind): [number, number] {
  if (kind === 'arg') return [-Math.PI, Math.PI]
  const ok = heights.filter(Number.isFinite).sort((a, b) => a - b)
  if (ok.length === 0) return [0, 1]
  const at = (q: number) => ok[Math.min(ok.length - 1, Math.floor(q * ok.length))]
  const lo = Math.min(0, at(0.04))
  const hi = Math.max(0, at(0.96))
  return hi - lo > 1e-12 ? [lo, hi] : [lo - 1, hi + 1]
}

export type Vec4 = readonly [number, number, number, number]

/**
 * グラフの点 (x, y, u, v) を、選んだ面の中で回す。1 組 (a, b) は a cos θ + b sin θ・−a sin θ + b cos θ。
 * 3 つ目が高さ、4 つ目が隠れた軸（uv の面なら、0° で高さが実部、90° で虚部）
 */
export function turn4(p: Vec4, plane: Turn4['plane'], degrees: number): Vec4 {
  // 直角では余りを出さない
  const quarter = degrees % 90 === 0 ? ((degrees / 90) % 4 + 4) % 4 : -1
  const [c, s] = quarter >= 0 ? [[1, 0, -1, 0][quarter], [0, 1, 0, -1][quarter]] : [Math.cos((degrees * Math.PI) / 180), Math.sin((degrees * Math.PI) / 180)]
  const out: [number, number, number, number] = [...p]
  for (const [a, b] of { uv: [[2, 3]], xu: [[0, 2]], yv: [[1, 3]], xv: [[0, 3]], yu: [[1, 2]], both: [[0, 2], [1, 3]] }[plane]) {
    out[a] = p[a] * c + p[b] * s
    out[b] = p[b] * c - p[a] * s
  }
  return out
}

/** 隠れた軸を落として 3 次元の点に。near なら、隠れた軸の手前（正の側）ほど大きく */
export function drop4([x, y, h, q]: Vec4, near = false): [number, number, number] {
  const k = near ? 3 / (3 - q) : 1
  return [x * k, y * k, h * k]
}

/** 4 次元の図の、値の縮尺: この大きさの値が箱の端。極のまわりだけ大きいときは、9 割の値が入る大きさ */
export function valueScale(sizes: readonly number[]): number {
  const ok = sizes.filter(Number.isFinite).sort((a, b) => a - b)
  const top = ok[ok.length - 1] ?? 1
  const most = ok[Math.floor(ok.length * 0.9)] ?? 1
  return (top <= 2 * most ? top : most) || 1
}

/** 隠れた軸の値 −1〜1 の色（負が青、0 が灰、正が橙） */
export function hiddenColor(q: number): [number, number, number] {
  const t = Math.min(1, Math.abs(q))
  const end = q < 0 ? [38, 96, 190] : [226, 112, 18]
  return end.map((e) => Math.round(205 + (e - 205) * t)) as [number, number, number]
}

/** 箱の中の点（どの向きも −1〜1）→ 画面の位置（−1〜1 ほど。上が正）と奥行き（大きいほど手前） */
export function project([x, y, z]: readonly [number, number, number], yaw: number, pitch: number): [number, number, number] {
  const [c, s] = [Math.cos(yaw), Math.sin(yaw)]
  const [u, v] = [c * x - s * y, s * x + c * y]
  const [cp, sp] = [Math.cos(pitch), Math.sin(pitch)]
  return [u * 0.68, v * sp * 0.68 + z * cp * 0.55, z * sp - v * cp]
}
