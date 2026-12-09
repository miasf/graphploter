// 座標系の座標面で切る（文書 10 の SL12。2.8・D20〜D25）。three.js にも Svelte にも依存しない関数だけを置く（flatCoord.test.ts）。
//
// 2D の切り口の「平面 = 位置」の代わりに「座標系の座標 q_k = c」の面で切る。画面の横・奥・縦には座標系の座標を置く:
// 固定する座標 k が縦、残りの 2 つが ((k+1) mod 3, (k+2) mod 3) の順に横・奥（⇄ で入れ替える。入れ替えは並び order だけで扱う）。
// 2D の画面の箱は、座標の範囲（横, 奥, 位置の範囲）。計算エンジンには flat_surface(写像, 名前, 並び) と位置 c を渡す

import { COORD_PRESETS } from './coords.ts'
import type { CoordSystem, Domain, FlatCoordState } from './types'

export type CoordPlane = 0 | 1 | 2

/** 1 つの座標系の状態（無い・壊れていれば、座標 0 を固定・位置は範囲の中ほどにする前の 0・入れ替えなし） */
function stateOf(v: unknown): FlatCoordState {
  const raw = (v && typeof v === 'object' ? v : {}) as { plane?: unknown; pos?: unknown; swap?: unknown; unroll?: unknown }
  const plane: CoordPlane = raw.plane === 1 || raw.plane === 2 ? raw.plane : 0
  const pos = Array.isArray(raw.pos) ? raw.pos : []
  const swap = Array.isArray(raw.swap) ? raw.swap : []
  return {
    plane,
    pos: [0, 1, 2].map((k) => (typeof pos[k] === 'number' && Number.isFinite(pos[k]) ? (pos[k] as number) : 0)) as [number, number, number],
    swap: [0, 1, 2].map((k) => swap[k] === true) as [boolean, boolean, boolean],
    // 長さで開く（SL13）: 既定は入。切ったときだけ持つ
    ...(raw.unroll === false ? { unroll: false } : {}),
  }
}

/** 保存データの座標系ごとの状態（鍵は座標系の番号）を、壊れた所を直して読む。無い・空なら undefined */
export function coordStatesOf(v: unknown): Record<string, FlatCoordState> | undefined {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return undefined
  const out: Record<string, FlatCoordState> = {}
  for (const [k, s] of Object.entries(v)) if (/^-?\d+$/.test(k)) out[k] = stateOf(s)
  return Object.keys(out).length > 0 ? out : undefined
}

/** 座標系 id（既定は今の flatCoord）の座標面の状態（まだ選んだことが無ければ既定） */
export function coordStateOf(s: { flatCoord?: number; flatCoordState?: unknown }, id = s.flatCoord): FlatCoordState {
  const all = s.flatCoordState && typeof s.flatCoordState === 'object' ? (s.flatCoordState as Record<string, unknown>) : {}
  return stateOf(id === undefined ? undefined : all[String(id)])
}

/** 座標系 id の状態を st にした、座標系ごとの状態の表（ほかの座標系の状態は残す） */
export function withCoordState(s: { flatCoordState?: unknown }, id: number, st: FlatCoordState): Record<string, FlatCoordState> {
  return { ...(coordStatesOf(s.flatCoordState) ?? {}), [String(id)]: st }
}

/** 座標系 id の状態を除いた表（座標系を消したとき。空なら undefined） */
export function withoutCoordState(s: { flatCoordState?: unknown }, id: number): Record<string, FlatCoordState> | undefined {
  const all = { ...(coordStatesOf(s.flatCoordState) ?? {}) }
  delete all[String(id)]
  return Object.keys(all).length > 0 ? all : undefined
}

/** 画面の横・奥・縦に置く座標の番号（縦 = 固定する座標 k。⇄ なら横と奥を入れ替える） */
export function surfaceOrder(k: CoordPlane, swap: boolean): [number, number, number] {
  const a = (k + 1) % 3
  const b = (k + 2) % 3
  return swap ? [b, a, k] : [a, b, k]
}

/**
 * 座標面の地図の奥（画面の縦）を上下に反転して描くか（文書 10 の SL11 の続き。2026-12-09 の決定 (11)）: 球座標（式が用意した球座標のまま）の
 * θ（z 軸からの角）を奥に置いたときだけ。θ が画面の上から下へ増え、北極 θ = 0 が上・南極 θ = π が下になる（地球の地図と同じ向き）。
 * r 一定の ⇄（横 φ・奥 θ）と φ 一定（横 r・奥 θ）が当たる。ほかの座標系・並び・平面の断面は反転しない。
 * 反転は表示だけ（Viewer.setFlatScale の flip）で、座標の値・計算する範囲・保存の形は変えない
 */
export function surfaceFlip(sys: Pick<CoordSystem, 'map'>, order: readonly [number, number, number]): boolean {
  if (order[1] !== 1) return false
  const norm = (s: string) => s.replace(/\s+/g, '')
  const sphere = COORD_PRESETS.sphere.map
  return sys.map.length === 3 && sys.map.every((m, k) => norm(m) === norm(sphere[k]))
}

/** 座標の範囲（座標系の順）から、2D の画面の箱（横, 奥, 位置の範囲） */
export function surfaceDomain(ranges: readonly (readonly [number, number])[], order: readonly [number, number, number]): Domain {
  const [h, d, v] = order.map((k) => ranges[k])
  return { xmin: h[0], xmax: h[1], ymin: d[0], ymax: d[1], zmin: v[0], zmax: v[1] }
}

/**
 * 計算する範囲（画面に合わせた横・奥の範囲）を、座標の範囲の箱に収める（座標の範囲の外は座標面に入らない: 球の θ < 0 は別の点の写し）。
 * 重ならなければ null
 */
export function clipToDomain(r: { x0: number; x1: number; y0: number; y1: number }, d: Domain): { x0: number; x1: number; y0: number; y1: number } | null {
  const x0 = Math.max(r.x0, d.xmin)
  const x1 = Math.min(r.x1, d.xmax)
  const y0 = Math.max(r.y0, d.ymin)
  const y1 = Math.min(r.y1, d.ymax)
  return x0 < x1 && y0 < y1 ? { x0, x1, y0, y1 } : null
}

/** 位置の初めの値（範囲の中ほど。範囲が 0 を含めば 0 でなく中ほど: r = 0 は点に縮むので） */
export function startPosition(range: readonly [number, number]): number {
  const [a, b] = range
  return Number.isFinite(a) && Number.isFinite(b) ? (a + b) / 2 : 0
}

/** 平面のボタンの名前（「r 一定」） */
export function coordPlaneName(names: readonly [string, string, string], k: CoordPlane): string {
  return `${names[k]} 一定`
}
