// 4 次元の超立方体 [−1,1]⁴ を、座標平面 6 組のそれぞれで同じ角だけ回して、同じ見方で写した 6 枚の小図（画面に依らない中身）。
// 写し方は本体の NdLens（ndFrame.ts）をそのまま使い、世界の回転だけを「1 組を θ」に替える。
// 超立方体の半幅は 1 なので、視点までの距離も本体の基準の半幅 B で割る（小図は、半幅 B の本体の箱のちょうど 1/B）

import { rotationMatrix } from './flatTilt.ts'
import { projectNd, projectSegment, row, weight, type NdLens } from './ndFrame.ts'
import { coordName, pairs, prettyName } from './params.ts'

/** 札を狭い画面の形（1 枚＋6 つの候補）にする、グラフの所の幅 */
export const NARROW_SIX = 640

export type Plane = readonly [number, number]
/** 選んだもの（頂点か辺の番号） */
export type Picked = { kind: 'vertex' | 'edge'; k: number }

/** 使う 4 本の軸。seen は見ている軸（画面の 3 本・奥行き・残り）、want は選び。足りない・重なった分は並びの順に補う */
export function chooseAxes(seen: readonly number[], want: readonly number[]): number[] {
  const kept = new Set(want.filter((k) => seen.includes(k)).slice(0, 4))
  for (const k of seen) if (kept.size < 4) kept.add(k)
  return seen.filter((k) => kept.has(k))
}
/** 6 組: はじめの 3 本どうしの 3 組、4 本目が混ざる 3 組の順。向きは本体の回転と同じ（番号の若いほうから） */
export const sixPlanes = (four: readonly number[]): Plane[] =>
  ([[0, 1], [0, 2], [1, 2], [0, 3], [1, 3], [2, 3]] as const).map(([a, b]) => [Math.min(four[a], four[b]), Math.max(four[a], four[b])])
export const planeName = (p: Plane) => p.map((k) => prettyName(coordName(k))).join('')
/** 本体の世界の回転（NdView の turn）にしたもの */
export const turnOf = (p: Plane, degrees: number): Record<string, number> => (degrees === 0 ? {} : { [`${p[0]}.${p[1]}`]: degrees })

/** 小図の見方。half は本体の透視の基準の半幅 */
export function sixLens(l: NdLens, half: number, p: Plane, degrees: number): NdLens {
  const n = l.world.length
  const world = rotationMatrix(pairs(n).map(([i, j]) => (i === p[0] && j === p[1] ? (degrees * Math.PI) / 180 : 0)), n)
  return { ...l, world, distance: l.distance / half, ...(l.second ? { second: { ...l.second, distance: l.second.distance / half } } : {}) }
}

/** 頂点 c（b 番目の軸が + なら 2ᵇ の位が 1）の、元の座標。選ばなかった軸は 0 */
export function vertexPoint(four: readonly number[], size: number, c: number): number[] {
  const q = Array<number>(size).fill(0)
  four.forEach((k, b) => (q[k] = (c >> b) & 1 ? 1 : -1))
  return q
}
/** 32 辺: 端の頂点と、向き（4 本の軸の何番目か） */
export const EDGES: readonly { a: number; b: number; axis: number }[] = [0, 1, 2, 3].flatMap((axis) =>
  Array.from({ length: 16 }, (_, c) => c).filter((c) => !((c >> axis) & 1)).map((a) => ({ a, b: a | (1 << axis), axis })))

export interface Figure {
  /** at は写した 3 座標。視点の後ろ・手前すぎるなら at・factor は null */
  vertices: { at: [number, number, number] | null; depth: number; factor: number | null }[]
  /** line は描く線（視点の手前は切ってある）、ratio は見えている長さ ÷ 元の長さ 2（端が写せないなら null） */
  edges: { line: number[] | null; ratio: number | null }[]
}
export function figure(l: NdLens, four: readonly number[]): Figure {
  const q = Array.from({ length: 16 }, (_, c) => vertexPoint(four, l.world.length, c))
  const vertices = q.map((p) => {
    const at = projectNd(l, p)
    return { at, depth: row(l, l.depth, p), factor: at && 1 / weight(l, p) }
  })
  const edges = EDGES.map(({ a, b }) => {
    const [p, r] = [vertices[a].at, vertices[b].at]
    return { line: projectSegment(l, q[a], q[b]), ratio: p && r ? Math.hypot(r[0] - p[0], r[1] - p[1], r[2] - p[2]) / 2 : null }
  })
  return { vertices, edges }
}

const SAME = 1e-9
/** 写した 3 座標が同じ頂点の組（1 つだけの点も入れる。写せない頂点は入れない） */
export function clusters(f: Figure): number[][] {
  const out: number[][] = []
  f.vertices.forEach(({ at }, c) => {
    if (!at) return
    const same = out.find((g) => at.every((v, k) => Math.abs(v - f.vertices[g[0]].at![k]) < SAME * (1 + Math.abs(v))))
    if (same) same.push(c)
    else out.push([c])
  })
  return out
}
/** 0° の図と比べて、見えている長さが変わった辺の数と、端が写せず比べられない辺の数 */
export function changedEdges(f: Figure, base: Figure): { changed: number; unknown: number } {
  let [changed, unknown] = [0, 0]
  f.edges.forEach(({ ratio }, k) => {
    const r = base.edges[k].ratio
    if (ratio === null || r === null) unknown++
    else if (Math.abs(ratio - r) > SAME) changed++
  })
  return { changed, unknown }
}

/** 0〜90° の往復。進む量 step（度）と向き dir から、次の角と向き */
export function bounce(angle: number, dir: number, step: number): [number, number] {
  const next = angle + dir * step
  return next > 90 ? [Math.max(0, 180 - next), -1] : next < 0 ? [Math.min(90, -next), 1] : [next, dir]
}

/** 3 次元の点を、まわり（方位）・上から（仰角）の視点で平面に。平行投影で、右・上が正 */
export function viewFrom(p: readonly number[], around: number, above: number): [number, number] {
  const [a, e] = [(around * Math.PI) / 180, (above * Math.PI) / 180]
  return [p[1] * Math.cos(a) - p[0] * Math.sin(a), p[2] * Math.cos(e) - Math.sin(e) * (p[0] * Math.cos(a) + p[1] * Math.sin(a))]
}

/** 枠の上限（強い透視では、視点の近くの点がどこまでも大きくなるため） */
export const MAX_HALF = 5
/** 6 枚・0〜90°（5° おき）の頂点が入る、枠の半幅。角や面を替えても縮尺が変わらない */
export function frameHalf(l: NdLens, half: number, four: readonly number[]): number {
  let r = 1
  for (const p of sixPlanes(four)) for (let d = 0; d <= 90; d += 5) for (const { at } of figure(sixLens(l, half, p, d), four).vertices) if (at) r = Math.max(r, Math.hypot(...at))
  return Math.min(MAX_HALF, r)
}

/** 押した所の頂点か辺。近い頂点（14 px）、無ければ近い辺（10 px）。同じ所に重なっていれば、押すたびに次へ */
export function pickAt(f: Figure, flat: (p: readonly number[]) => [number, number], x: number, y: number, now: Picked | null): Picked | null {
  const nearest = (kind: Picked['kind'], far: (number | null)[], reach: number): Picked | null => {
    const best = Math.min(...far.map((d) => d ?? Infinity))
    if (!(best <= reach)) return null
    const same = far.flatMap((d, k) => (d !== null && d <= best + 0.5 ? [k] : []))
    return { kind, k: same[(now?.kind === kind ? same.indexOf(now.k) + 1 : 0) % same.length] }
  }
  const dots = f.vertices.map(({ at }) => {
    if (!at) return null
    const p = flat(at)
    return Math.hypot(p[0] - x, p[1] - y)
  })
  const lines = f.edges.map(({ line }) => {
    if (!line) return null
    const [p, q] = [flat(line.slice(0, 3)), flat(line.slice(3))]
    const [u, v] = [q[0] - p[0], q[1] - p[1]]
    const long = u * u + v * v
    const t = long > 0 ? Math.min(1, Math.max(0, ((x - p[0]) * u + (y - p[1]) * v) / long)) : 0
    return Math.hypot(p[0] + t * u - x, p[1] + t * v - y)
  })
  return nearest('vertex', dots, 14) ?? nearest('edge', lines, 10)
}

/** 小数 3 桁に丸めた数（−0 は 0） */
export function num(v: number): string {
  const r = Math.round(v * 1000) / 1000
  return (r === 0 ? '0' : String(r)).replace('-', '−')
}
