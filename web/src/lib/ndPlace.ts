// 断面として計算した図（陰関数の面・等式の曲線など。元の座標の 3 つだけで届く）を、4 次元以上の空間の中に置く。
//   画面の 3 座標 p → 隠れた座標に断面の値を入れた点 q → 世界の回転・透視（ndFrame.ts の NdLens）→ 画面
// 軸・外枠と同じ変換なので、世界を回しても、面は自分の断面（w = 0 など）に載ったまま一緒に回る。計算し直しは要らない。
// 世界と一緒に回る箱からはみ出た分は、写す前の座標で切る（写した後の画面の箱では切れない）

import { NEAR, type NdLens } from './ndFrame.ts'
import type { MeshData } from './types.ts'

/** 1 次式 a·p + b */
type Plane = [number, number, number, number]
export type Box3 = readonly [readonly [number, number], readonly [number, number], readonly [number, number]]

export interface Placement {
  /** y = (A p + b) / (1 − (c·p + d)) の 3 行と、奥行きの行（2 段の透視なら、段ごとの奥行き ÷ 距離の和） */
  rows: Plane[]
  depth: Plane
  /** 2 段の透視の、段ごとの視点の手前（0 以上なら描く）。1 段なら無し */
  stages?: Plane[]
  /** 何も動かさない（世界を回していなくて、断面の奥行きが 0） */
  same: boolean
}

export function placement(l: NdLens, slice: readonly number[]): Placement {
  const row = (k: number, scale = 1): Plane => {
    const r = l.world[k] ?? []
    const rest = r.reduce((s, v, j) => s + v * ((l.axes.includes(j) ? 0 : (slice[j] ?? 0)) - (l.at?.[j] ?? 0)), 0)
    return [...l.axes.map((a) => scale * (r[a] ?? 0)), scale * rest] as Plane
  }
  const rows = l.axes.map((a) => row(a))
  const first: Plane = l.distance > 0 ? row(l.depth, 1 / l.distance) : [0, 0, 0, 0]
  const then = l.second && row(l.second.depth, 1 / l.second.distance)
  const depth: Plane = then ? (first.map((v, k) => v + then[k]) as Plane) : first
  // 1 − u/D₁ ≥ NEAR と、(1 − NEAR)(1 − u/D₁) ≥ w/D₂
  const stages = then && [first.map((v, k) => (k === 3 ? 1 - NEAR : 0) - v) as Plane, first.map((v, k) => (1 - NEAR) * ((k === 3 ? 1 : 0) - v) - then[k]) as Plane]
  const near = (v: number, w: number) => Math.abs(v - w) < 1e-12
  const same = depth.every((v) => near(v, 0)) && rows.every((r, i) => r.every((v, j) => near(v, i === j ? 1 : 0)))
  return { rows, depth, same, ...(stages ? { stages } : {}) }
}

const on = (r: Plane, x: number, y: number, z: number) => r[0] * x + r[1] * y + r[2] * z + r[3]

/** 2 段の透視の、どちらかの段で視点の後ろ（切った所の丸めの分は許す） */
const behindStage = (m: Placement, x: number, y: number, z: number) => !!m.stages && m.stages.some((r) => on(r, x, y, z) < -0.001 * NEAR)

/** 点の像（視点の手前は NaN） */
export function placePoint(m: Placement, x: number, y: number, z: number): [number, number, number] {
  const w = 1 - on(m.depth, x, y, z)
  if (!(w >= NEAR * 0.999) || behindStage(m, x, y, z)) return [NaN, NaN, NaN]
  return [on(m.rows[0], x, y, z) / w, on(m.rows[1], x, y, z) / w, on(m.rows[2], x, y, z) / w]
}

/** 切る平面（内側で 0 以上）: 箱の 6 面と、視点の手前 */
function planesOf(m: Placement, box: Box3 | null): Plane[] {
  const out: Plane[] = []
  if (box) for (let a = 0; a < 3; a++) {
    const [lo, hi] = box[a]
    const e = (hi - lo) * 1e-5
    const n = [0, 1, 2].map((k) => (k === a ? 1 : 0))
    out.push([n[0], n[1], n[2], e - lo], [-n[0], -n[1], -n[2], hi + e])
  }
  if (m.depth.some((v) => v !== 0)) out.push([-m.depth[0], -m.depth[1], -m.depth[2], 1 - NEAR - m.depth[3]])
  if (m.stages) out.push(...m.stages)
  return out
}

/** 点の列（切れ目は NaN）。境目で切ってから写す。values は点ごとの値（幅 wide 個） */
export function placeLine(m: Placement, box: Box3 | null, pts: Float32Array, values?: Float32Array): { points: Float32Array; values?: Float32Array } {
  const planes = planesOf(m, box)
  const n = pts.length / 3
  const wide = values && n > 0 ? values.length / n : 0
  const out: number[] = []
  const vals: number[] = []
  const push = (a: number, b: number, t: number) => {
    const at = (k: number) => pts[3 * a + k] + (t === 0 ? 0 : (pts[3 * b + k] - pts[3 * a + k]) * t)
    out.push(...(Number.isNaN(t) ? [NaN, NaN, NaN] : placePoint(m, at(0), at(1), at(2))))
    for (let k = 0; k < wide; k++) vals.push(Number.isNaN(t) ? NaN : values![wide * a + k] + (t === 0 ? 0 : (values![wide * b + k] - values![wide * a + k]) * t))
  }
  const ok = (k: number) => Number.isFinite(pts[3 * k] + pts[3 * k + 1] + pts[3 * k + 2])
  const gap = (p: Plane, k: number) => on(p, pts[3 * k], pts[3 * k + 1], pts[3 * k + 2])
  for (let k = 0; k < n; k++) {
    const good = ok(k)
    if (good && k > 0 && ok(k - 1)) {
      let [t0, t1] = [0, 1]
      for (const p of planes) {
        const [a, b] = [gap(p, k - 1), gap(p, k)]
        if (a < 0 && b < 0) t1 = -1
        else if (a < 0) t0 = Math.max(t0, a / (a - b))
        else if (b < 0) t1 = Math.min(t1, a / (a - b))
      }
      if (t0 > t1) continue
      if (t0 > 0) { push(k - 1, k, NaN); push(k - 1, k, t0) }
      push(k - 1, k, t1)
      if (t1 < 1) push(k - 1, k, NaN)
    } else if (!good) push(k, k, NaN)
    else if (planes.every((p) => gap(p, k) >= 0)) push(k, k, 0)
  }
  return { points: new Float32Array(out), ...(values ? { values: new Float32Array(vals) } : {}) }
}

/** ばらばらの点（白丸・黒丸）。箱の外の点は消す */
const placeDots = (m: Placement, box: Box3 | null, pts: Float32Array) => {
  const planes = planesOf(m, box)
  const out: number[] = []
  for (let k = 0; k + 2 < pts.length; k += 3) {
    const [x, y, z] = [pts[k], pts[k + 1], pts[k + 2]]
    if (planes.every((p) => on(p, x, y, z) >= 0)) out.push(...placePoint(m, x, y, z))
  }
  return new Float32Array(out)
}

/** 三角形を境目で切る。頂点ごとの配列（幅つき）は、切った所で混ぜる */
function clip(planes: Plane[], pos: Float32Array, indices: Uint32Array, more: { data: Float32Array; wide: number }[]) {
  const n = pos.length / 3
  const out = new Uint8Array(n)
  let any = false
  for (const [a, b, c, d] of planes) {
    for (let k = 0; k < n; k++) if (!(a * pos[3 * k] + b * pos[3 * k + 1] + c * pos[3 * k + 2] + d >= 0)) { out[k] = 1; any = true }
  }
  if (!any) return { pos, indices, more: more.map((m) => m.data) }
  const P = Array.from(pos)
  const M = more.map((m) => ({ wide: m.wide, data: Array.from(m.data) }))
  const idx: number[] = []
  const made = new Map<string, number>()
  const at = (p: Plane, v: number) => on(p, P[3 * v], P[3 * v + 1], P[3 * v + 2])
  for (let t = 0; t < indices.length; t += 3) {
    let poly = [indices[t], indices[t + 1], indices[t + 2]]
    if (!out[poly[0]] && !out[poly[1]] && !out[poly[2]]) { idx.push(...poly); continue }
    if (poly.some((v) => !Number.isFinite(P[3 * v] + P[3 * v + 1] + P[3 * v + 2]))) continue
    for (let i = 0; i < planes.length && poly.length >= 3; i++) {
      const g = poly.map((v) => at(planes[i], v))
      if (g.every((v) => v >= 0)) continue
      const next: number[] = []
      poly.forEach((a, k) => {
        const j = (k + 1) % poly.length
        const b = poly[j]
        if (g[k] >= 0) next.push(a)
        if (g[k] < 0 === g[j] < 0) return
        const [p, q, gp, gq] = a < b ? [a, b, g[k], g[j]] : [b, a, g[j], g[k]]
        const key = `${p},${q},${i}`
        let v = made.get(key)
        if (v === undefined) {
          const s = gp / (gp - gq)
          v = P.length / 3
          for (let c = 0; c < 3; c++) P.push(P[3 * p + c] + (P[3 * q + c] - P[3 * p + c]) * s)
          for (const m of M) for (let c = 0; c < m.wide; c++) m.data.push(m.data[m.wide * p + c] + (m.data[m.wide * q + c] - m.data[m.wide * p + c]) * s)
          made.set(key, v)
        }
        next.push(v)
      })
      poly = next
    }
    for (let k = 1; k + 1 < poly.length; k++) idx.push(poly[0], poly[k], poly[k + 1])
  }
  return { pos: new Float32Array(P), indices: new Uint32Array(idx), more: M.map((m) => new Float32Array(m.data)) }
}

type Cut = ReturnType<typeof clip>

/** 届いた図形を、行の回転を掛けて箱で切ったもの。世界を回しても変わらないので、図形と箱が同じ間は使い回す */
const boxes = new WeakMap<Float32Array, { key: string; cut: Cut }>()

function boxed(box: Box3 | null, mesh: MeshData): Cut {
  const t = mesh.transform
  const o = mesh.origin ?? [0, 0, 0]
  const key = JSON.stringify([box, o, t && Array.from(t)])
  const had = boxes.get(mesh.positions)
  if (had?.key === key) return had.cut
  let pos = o.some((v) => v !== 0) ? mesh.positions.map((v, k) => v + o[k % 3]) : mesh.positions
  let nor = mesh.normals
  if (t) {
    // 回す前の形で届いた面は、行の回転を先に掛ける
    const move = (a: Float32Array, shift: number) => {
      const out = new Float32Array(a.length)
      for (let i = 0; i + 2 < a.length; i += 3) for (let r = 0; r < 3; r++) out[i + r] = t[4 * r] * a[i] + t[4 * r + 1] * a[i + 1] + t[4 * r + 2] * a[i + 2] + shift * t[4 * r + 3]
      return out
    }
    pos = move(pos, 1)
    nor = move(nor, 0)
  }
  const n = pos.length / 3
  const more = [nor, mesh.gridCoords.length > 0 ? mesh.gridCoords : pos, mesh.complexValues].map((data) => ({ data, wide: n > 0 ? data.length / n : 0 }))
  const cut = clip(planesOf(STILL, box), pos, mesh.indices, more)
  boxes.set(mesh.positions, { key, cut })
  return cut
}
const STILL: Placement = { rows: [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0]], depth: [0, 0, 0, 0], same: true }

/** 視点の手前で切る（手前に入る頂点が無ければ、そのまま） */
function nearCut(m: Placement, c: Cut): Cut {
  const n = c.pos.length / 3
  return clip(planesOf(m, null), c.pos, c.indices, c.more.map((data) => ({ data, wide: n > 0 ? data.length / n : 0 })))
}

/** 値の格子は作り直さず、格子の座標から画面への射影変換を付ける（光線は格子の座標で進める。volumeMaterial.ts の uPlace） */
function placedVolume(m: Placement, v: NonNullable<MeshData['volume']>): NonNullable<MeshData['volume']> {
  const [a, b, c, d] = [...m.rows, m.depth]
  const near = m.stages || d.some((x) => x !== 0) ? [-d[0], -d[1], -d[2], 1 - NEAR - d[3], ...(m.stages ?? []).flat()] : undefined
  return { ...v, place: [...a, ...b, ...c, -d[0], -d[1], -d[2], 1 - d[3]], near }
}

/**
 * 断面の図のメッシュを、世界の中に置いたもの。box は世界と一緒に回る箱（画面の 3 座標の範囲。null なら切らない）。
 * 格子線は元の座標で引く。陰関数の光線・切り口のふたは、写した形では使えないので外す（世界を回していなければ、元のまま）
 */
export function placeInWorld(m: Placement, box: Box3 | null, mesh: MeshData): MeshData {
  const o = mesh.origin ?? [0, 0, 0]
  const shifted = (a: Float32Array) => (o.some((v) => v !== 0) ? a.map((v, k) => v + o[k % 3]) : a)
  const line = (a: Float32Array | undefined, v?: Float32Array) => (a && a.length > 0 ? placeLine(m, box, shifted(a), v) : { points: a, values: v })
  const outline = line(mesh.outline, mesh.outlineValues)
  const common: Partial<MeshData> = {
    outline: outline.points,
    outlineValues: outline.values,
    outlineDashed: line(mesh.outlineDashed).points,
    geodesic: line(mesh.geodesic).points,
    holes: mesh.holes && placeDots(m, box, shifted(mesh.holes)),
    extra: line(mesh.extra).points,
  }
  const kept = Object.fromEntries(Object.entries(common).filter(([, v]) => v !== undefined))
  if (mesh.curve) {
    const c = line(mesh.positions, mesh.complexValues.length > 0 ? mesh.complexValues : undefined)
    return { ...mesh, ...kept, origin: undefined, positions: c.points!, complexValues: c.values ?? mesh.complexValues }
  }
  const cut = m.stages || m.depth.some((v) => v !== 0) ? nearCut(m, boxed(box, mesh)) : boxed(box, mesh)
  const flags = { ...mesh, ...kept, origin: undefined, transform: null, gridSide: undefined, lodIndices: new Uint32Array(0), lod: null }
  const [normals, gridCoords, complexValues] = cut.more
  if (m.same) return { ...flags, positions: cut.pos, normals, gridCoords, complexValues, indices: cut.indices }
  const positions = new Float32Array(cut.pos.length)
  const turned = new Float32Array(normals.length)
  // 世界を回す間は毎コマ、全部の頂点で計算するので、途中の配列を作らない
  const [[a0, a1, a2, a3], [b0, b1, b2, b3], [c0, c1, c2, c3]] = m.rows
  const [d0, d1, d2, d3] = m.depth
  const at = cut.pos
  const some = normals.length > 0
  for (let k = 0; k < at.length; k += 3) {
    const x = at[k], y = at[k + 1], z = at[k + 2]
    const w = 1 - (d0 * x + d1 * y + d2 * z + d3)
    if (!(w >= NEAR * 0.999) || (m.stages && behindStage(m, x, y, z))) {
      positions[k] = positions[k + 1] = positions[k + 2] = NaN
      if (some) turned[k + 2] = 1
      continue
    }
    const p = (a0 * x + a1 * y + a2 * z + a3) / w
    const q = (b0 * x + b1 * y + b2 * z + b3) / w
    const r = (c0 * x + c1 * y + c2 * z + c3) / w
    positions[k] = p
    positions[k + 1] = q
    positions[k + 2] = r
    if (!some) continue
    // 面の向き: 写像の微分（の定数倍）B = A + y ⊗ c の余因子行列を掛ける
    const e0 = a0 + p * d0, e1 = a1 + p * d1, e2 = a2 + p * d2
    const f0 = b0 + q * d0, f1 = b1 + q * d1, f2 = b2 + q * d2
    const g0 = c0 + r * d0, g1 = c1 + r * d1, g2 = c2 + r * d2
    const n0 = normals[k], n1 = normals[k + 1], n2 = normals[k + 2]
    const u = (f1 * g2 - f2 * g1) * n0 + (f2 * g0 - f0 * g2) * n1 + (f0 * g1 - f1 * g0) * n2
    const v = (g1 * e2 - g2 * e1) * n0 + (g2 * e0 - g0 * e2) * n1 + (g0 * e1 - g1 * e0) * n2
    const s = (e1 * f2 - e2 * f1) * n0 + (e2 * f0 - e0 * f2) * n1 + (e0 * f1 - e1 * f0) * n2
    const long = Math.sqrt(u * u + v * v + s * s)
    if (long > 0) {
      turned[k] = u / long
      turned[k + 1] = v / long
      turned[k + 2] = s / long
    } else turned[k + 2] = 1
  }
  return { ...flags, positions, normals: turned, gridCoords, complexValues, indices: cut.indices, solid: false, gpu3d: undefined, volume: mesh.volume && placedVolume(m, mesh.volume) }
}
