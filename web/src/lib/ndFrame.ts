// 4 次元以上の空間から見るときの、軸・目盛り・格子・外枠（計画 ND の 2.3・2.4）。グラフの点と同じ変換で写す。
//   元の点 q（世界の座標）→ 基準点 o からの差に世界の回転 W → 画面の 3 座標 v と奥行き a → y = v / (1 − a/D)
//   5 次元以上では 2 段目（second）も選べる: 1 段目を写した後の w' = w/(1 − u/D₁) をもう一度透視するので、倍率は 1/(1 − u/D₁ − w/D₂)
// 直線は、分母が 1 次式の透視でも直線に写るので、視点の手前で切ってから両端だけを写す。
// 軸の数だけ線がある。奥行きの向きにちょうど重なった軸は 1 点に縮むので、架空の線を足さずに collapsed で知らせる

import { axisTicks, axisTickText } from './axisTicks.ts'

export interface NdLens {
  /** 世界の回転（座標の番号の並びの正方行列。W[i][j]） */
  world: readonly (readonly number[])[]
  /** 画面の横・奥・縦にする座標の番号（回した後） */
  axes: readonly [number, number, number]
  /** 透視の奥行きにする座標の番号（回した後） */
  depth: number
  /** 視点までの距離。0 なら透視なし（隠れた座標を落とすだけ） */
  distance: number
  /** 2 段目の透視: 奥行きにする座標の番号（回した後）と、視点までの距離（1 段目を写した後の値で測る）。無ければ 1 段だけ */
  second?: { depth: number; distance: number }
  /** 投影の基準点 o（世界の座標。視点は o から奥行きの向きに distance の所。無ければ原点） */
  at?: readonly number[]
}
const COLORS = ['#d9534f', '#4caf50', '#3f7fd9', '#b05fd0', '#d98a1f', '#1fa6a0', '#c2518a', '#8a8f2a', '#7a6fe0', '#8b6b4a']
/** 座標 k の色（軸の線・割合の棒・断面のスライダーで同じ。x, y, z は 3 次元の軸と同じ） */
export const ndAxisColor = (k: number) => COLORS[k % COLORS.length]
/** 視点の手前で切る倍率の分母 */
export const NEAR = 0.05

/** 透視の強さ（%）と、基準の半幅 B から、視点までの距離: 1/D = 0.8 (s/100)/B。40% で深さ ±B の倍率は 25/17 と 25/33 */
export const lensDistance = (strength: number, half: number) => (strength > 0 && half > 0 ? half / (0.8 * (strength / 100)) : 0)

export const row = (l: NdLens, k: number, q: readonly number[]) => q.reduce((s, v, j) => { const d = v - (l.at?.[j] ?? 0); return s + (d === 0 ? 0 : (l.world[k]?.[j] ?? 0) * d) }, 0)
/** 1 段目の倍率の分母 1 − a/D（視点の所で 0、後ろで負） */
export const firstWeight = (l: NdLens, q: readonly number[]) => (l.distance > 0 ? 1 - row(l, l.depth, q) / l.distance : 1)
/** 全体の倍率の分母（2 段なら 1 − u/D₁ − w/D₂） */
export const weight = (l: NdLens, q: readonly number[]) => (l.second ? firstWeight(l, q) - row(l, l.second.depth, q) / l.second.distance : firstWeight(l, q))
/** 2 段の透視の、段ごとの「視点の手前」（計算エンジンの stage_fronts と同じ 1 次式。どれも 0 以上なら描く）。1 段なら空 */
const stageFronts = (l: NdLens, q: readonly number[]): number[] => {
  if (!l.second) return []
  const f = firstWeight(l, q)
  return [f - NEAR, weight(l, q) - NEAR * f]
}

/** 点の像。視点の後ろ・手前すぎる点は null */
export function projectNd(l: NdLens, q: readonly number[]): [number, number, number] | null {
  const m = weight(l, q)
  return m >= NEAR && stageFronts(l, q).every((v) => v >= 0) ? [row(l, l.axes[0], q) / m, row(l, l.axes[1], q) / m, row(l, l.axes[2], q) / m] : null
}

/** 線分の像。視点の手前（分母が NEAR より小さい所）を切ってから写す。全部が手前なら null */
export function projectSegment(l: NdLens, p: readonly number[], q: readonly number[]): [number, number, number, number, number, number] | null {
  if (l.second) {
    // 段ごとの境目でも切る（どれも 1 次式なので、線分の上の区間が残る）
    let [from, to] = [0, 1]
    const [s, t] = [stageFronts(l, p), stageFronts(l, q)]
    s.forEach((u, k) => {
      const v = t[k]
      if (u < 0 && v < 0) to = -1
      else if (u < 0) from = Math.max(from, u / (u - v))
      else if (v < 0) to = Math.min(to, u / (u - v))
    })
    if (!(from < to)) return null
    const [p0, q0] = [p, q]
    const cut = (r: number) => p0.map((v, k) => v + r * (q0[k] - v))
    if (from > 0) p = cut(from)
    if (to < 1) q = cut(to)
  }
  let [a, b] = [p, q]
  const [ma, mb] = [weight(l, p), weight(l, q)]
  if (ma < NEAR && mb < NEAR) return null
  if (ma < NEAR || mb < NEAR) {
    const t = (NEAR - ma) / (mb - ma)
    const cut = p.map((v, k) => v + t * (q[k] - v))
    if (ma < NEAR) a = cut
    else b = cut
  }
  const at = (r: readonly number[]) => {
    const m = Math.max(NEAR, weight(l, r))
    return l.axes.map((k) => row(l, k, r) / m) as [number, number, number]
  }
  return [...at(a), ...at(b)]
}

export interface NdAxis {
  /** 座標の番号 */
  k: number
  name: string
  /** 像の線分（視点の手前だけなら null。形の範囲で切ると、いくつかに分かれることがある） */
  line: number[] | null
  /** 名前を置く所 */
  end: [number, number, number] | null
  ticks: { at: [number, number, number]; text: string; edge: boolean }[]
  /** 奥行きの向きに重なって、1 点に見えている */
  collapsed: boolean
  /** 1 点に見えている軸のうち、奥行きの向きのもの。ほかは、画面にも奥行きにも使わずに落ちている軸 */
  depth: boolean
}
export interface NdFrame {
  box: number[]
  /** 格子の面ごとの線分 */
  grids: { pair: readonly [number, number]; lines: number[] }[]
  axes: NdAxis[]
  /** 外枠を描いた座標の番号（多すぎるときは、はじめの MAX_BOX 本だけ） */
  boxed: number[]
  /** 範囲の箱が画面に固定（今までの直方体で切る）。無ければ、世界と一緒に回る箱（図は届く前に切ってある） */
  fixed?: boolean
}
/** 画面に固定した直方体の 12 辺 */
export function boxLines(b: readonly (readonly [number, number])[]): number[] {
  const out: number[] = []
  const at = (c: number) => b.map((r, k) => r[(c >> k) & 1])
  for (let c = 0; c < 8; c++) for (let k = 0; k < 3; k++) if (!((c >> k) & 1)) out.push(...at(c), ...at(c | (1 << k)))
  return out
}
/** 外枠を全部描く次元の上限（6 次元で 192 辺） */
const MAX_BOX = 6

/** 形の範囲（球・トーラスなど）で切る口。cut は、ばらばらの線分（点は size 個の座標）の内側の部分。screen なら、写した後の 3 座標で切る */
export interface FrameClip {
  cut: (ends: number[], size: number) => number[]
  screen: boolean
}

/** clip があれば、格子・軸・目盛りは範囲の中だけ。rest は見ていない座標の値。ranges は座標の番号 → 範囲、observed は見ている座標の番号、grids は格子を描く座標の組 */
export function ndFrame(l: NdLens, v: { observed: readonly number[]; ranges: Record<number, readonly [number, number]>; names: (k: number) => string; grids: readonly (readonly [number, number])[]; clip?: FrameClip; rest?: readonly number[] }): NdFrame {
  const size = l.world.length
  const point = (at: Record<number, number>) => Array.from({ length: size }, (_, k) => at[k] ?? v.rest?.[k] ?? 0)
  const { clip } = v
  /** 線分の像。形の範囲があれば、その中だけ */
  const images = (ends: number[]): number[] => {
    const raw = clip && !clip.screen ? clip.cut(ends, size) : ends
    const out: number[] = []
    for (let k = 0; k + 2 * size <= raw.length; k += 2 * size) {
      const s = projectSegment(l, raw.slice(k, k + size), raw.slice(k + size, k + 2 * size))
      if (s) out.push(...s)
    }
    return clip?.screen ? clip.cut(out, 3) : out
  }
  const clamp = (k: number) => Math.min(v.ranges[k][1], Math.max(v.ranges[k][0], 0))
  /** 原点（範囲の外なら端に寄せる） */
  const home = Object.fromEntries(v.observed.map((k) => [k, clamp(k)]))
  const add = (out: number[], a: Record<number, number>, b: Record<number, number>) => {
    const s = projectSegment(l, point(a), point(b))
    if (s) out.push(...s)
  }

  const boxed = v.observed.length <= MAX_BOX ? [...v.observed] : v.observed.slice(0, MAX_BOX)
  const box: number[] = []
  for (let c = 0; c < 1 << boxed.length; c++) {
    const corner = { ...home, ...Object.fromEntries(boxed.map((k, b) => [k, v.ranges[k][(c >> b) & 1]])) }
    boxed.forEach((k, b) => { if (!((c >> b) & 1)) add(box, corner, { ...corner, [k]: v.ranges[k][1] }) })
  }

  const grids = v.grids.map((pair) => {
    const ends: number[] = []
    for (const [a, b] of [pair, [pair[1], pair[0]]]) for (const t of axisTicks(...v.ranges[a]).grid) ends.push(...point({ ...home, [a]: t, [b]: v.ranges[b][0] }), ...point({ ...home, [a]: t, [b]: v.ranges[b][1] }))
    return { pair, lines: images(ends) }
  })

  const axes = v.observed.map((k): NdAxis => {
    const [lo, hi] = v.ranges[k]
    const line = projectSegment(l, point({ ...home, [k]: lo }), point({ ...home, [k]: hi }))
    const long = line ? Math.hypot(line[3] - line[0], line[4] - line[1], line[5] - line[2]) : 0
    const collapsed = !!line && long < 1e-6 * (hi - lo)
    const depth = collapsed && (l.world[l.depth]?.[k] ?? 0) ** 2 + (l.second ? (l.world[l.second.depth]?.[k] ?? 0) ** 2 : 0) > 0.5
    const { step, labels } = axisTicks(lo, hi)
    // 形の範囲: 軸は中を通る所だけ。目盛りは、その上にあるものだけ。名前は、範囲を出る所のすぐ外
    const kept = clip && line && !collapsed ? images([...point({ ...home, [k]: lo }), ...point({ ...home, [k]: hi })]) : null
    const along = (p: readonly number[]) => [0, 1, 2].reduce((s, c) => s + (p[c] - line![c]) * (line![c + 3] - line![c]), 0) / (long * long)
    const spans = kept ? Array.from({ length: kept.length / 6 }, (_, i) => [along(kept.slice(6 * i, 6 * i + 3)), along(kept.slice(6 * i + 3, 6 * i + 6))].sort((a, b) => a - b)) : null
    const seen = (p: readonly number[]) => !!spans?.some(([a, b]) => along(p) >= a - 1e-6 && along(p) <= b + 1e-6)
    const over = projectNd(l, point({ ...home, [k]: hi + 0.4 * step }))
    const last = spans?.length ? Math.max(...spans.map((s) => s[1])) + (0.4 * step) / (hi - lo) : null
    if (spans) {
      const end = last === null ? null : ([0, 1, 2].map((c) => line![c] + last * (line![c + 3] - line![c])) as [number, number, number])
      const inside = axisTicks(lo, hi).labels.flatMap(({ value, edge }) => {
        const at = value === home[k] || edge ? null : projectNd(l, point({ ...home, [k]: value }))
        return at && seen(at) ? [{ at, text: axisTickText(value, step), edge }] : []
      })
      return { k, name: v.names(k), line: kept!.length > 0 ? kept : null, end, ticks: inside, collapsed, depth }
    }
    const end = collapsed ? projectNd(l, point(home)) : (over ?? (line ? [line[3], line[4], line[5]] : null))
    const ticks = collapsed ? [] : labels.flatMap(({ value, edge }) => {
      const at = value === home[k] ? null : projectNd(l, point({ ...home, [k]: value }))
      return at ? [{ at, text: axisTickText(value, step), edge }] : []
    })
    return { k, name: v.names(k), line, end, ticks, collapsed, depth }
  })
  return { box, grids, axes, boxed }
}

/**
 * n 本の軸を、画面の中で同じ長さ（各 √(3/n)）に見せる世界の回転。order は軸の番号（画面の 3 本を先に）。
 * 4 本は正四面体の頂点の向き、5 本からは輪の形。画面の外の行は正規直交に補い、全体の行列式を 1 にする
 */
export function equalAxes(order: readonly number[], size: number): number[][] {
  const n = order.length
  const columns = n === 4
    ? [[1, 1, 1], [1, -1, -1], [-1, 1, -1], [-1, -1, 1]].map((c) => c.map((v) => v / 2))
    : order.map((_, j) => [Math.sqrt(2 / n) * Math.cos((2 * Math.PI * j) / n), Math.sqrt(2 / n) * Math.sin((2 * Math.PI * j) / n), 1 / Math.sqrt(n)])
  const rows: number[][] = [0, 1, 2].map((r) => columns.map((c) => c[r]))
  for (let e = 0; rows.length < n; e++) {
    let v: number[] = order.map((_, j) => (j === e % n ? 1 : 0))
    for (let twice = 0; twice < 2; twice++) for (const r of rows) {
      const dot = r.reduce((s, x, j) => s + x * v[j], 0)
      v = v.map((x, j) => x - dot * r[j])
    }
    const long = Math.hypot(...v)
    if (long > 1e-6) rows.push(v.map((x) => x / long))
  }
  if (determinant(rows) < 0) rows[n - 1] = rows[n - 1].map((x) => -x)
  const out = Array.from({ length: size }, (_, i) => Array.from({ length: size }, (_, j): number => (i === j ? 1 : 0)))
  order.forEach((a, i) => order.forEach((b, j) => (out[a][b] = rows[i][j])))
  return out
}

export function determinant(m: readonly (readonly number[])[]): number {
  const a = m.map((r) => [...r])
  let d = 1
  for (let c = 0; c < a.length; c++) {
    const p = a.reduce((best, r, k) => (k >= c && Math.abs(r[c]) > Math.abs(a[best][c]) ? k : best), c)
    if (a[p][c] === 0) return 0
    if (p !== c) [a[p], a[c], d] = [a[c], a[p], -d]
    d *= a[c][c]
    for (let r = c + 1; r < a.length; r++) {
      const f = a[r][c] / a[c][c]
      for (let k = c; k < a.length; k++) a[r][k] -= f * a[c][k]
    }
  }
  return d
}

/** 軸 k が、どれだけ見えているか: 画面の中・奥行き・2 段目の奥行き・残り（正射影の、向きの内訳。割合の和は 1） */
export function axisShare(l: NdLens, k: number): { shown: number; depth: number; second?: number; rest: number } {
  const shown = l.axes.reduce((s, a) => s + (l.world[a]?.[k] ?? 0) ** 2, 0)
  const depth = l.world[l.depth]?.[k] ?? 0
  if (l.second) {
    const second = l.world[l.second.depth]?.[k] ?? 0
    return { shown, depth, second, rest: Math.max(0, 1 - shown - depth ** 2 - second ** 2) }
  }
  return { shown, depth, rest: Math.max(0, 1 - shown - depth ** 2) }
}
