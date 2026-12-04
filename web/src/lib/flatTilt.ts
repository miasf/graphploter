// 2D の斜めの断面（文書 10 の SL10。D8・D17）。three.js にも Svelte にも依存しない関数だけを置く（flatTilt.test.ts）。
//
// 傾きは [θ, φ]（度）: 今の平面（xy・yz・zx。flatSlice.ts の巡回）の縦の軸 e を、φ の向きに θ だけ倒した向きが面の法線
// n = (sin θ cos φ, sin θ sin φ, cos θ)（今の平面の (横, 奥, 縦) の並び）。θ は 0〜90°、φ は −180〜180°。
//
// 画面の 3D の座標 q̂（利用者の回転の後、平面に合わせて巡回させた並び）を、傾きの回転 T で回した座標 q0 = T (q̂ − π) + π の
// 「縦 = c」の平面が斜めの断面（π は回す中心。ふつうは設定の箱の中心 B）。計算エンジンから見ると、ただの回転
// （依頼の回転 = T · 今の回転。式ごと・グループ・全体の回転の後ろに掛ける。利用者の回転の設定は書き換えない）。
//
// 位置 c は、傾き 0 のときの「縦の座標の値」と同じ数になるよう、面を n · (q̂ − B) = c − B縦 とする
// （c − B縦 が箱の中心から面までの距離。傾き 0 なら q̂縦 = c で今までと同じ）。

import type { Domain } from './types'
import { cycle, uncycle, type FlatPlane } from './flatSlice.ts'

export type V3 = [number, number, number]
/** 3 × 3 の行列（行ごと、9 個） */
export type M3 = number[]

/**
 * 依頼の回転に掛けた傾き（画面の層が、届いた 1 次式を今の傾きに直すため）。q0 = T (q̂ − pivot) + pivot で、
 * その依頼の平面の位置は（画面の位置 c）+ delta（回す中心が箱の中心でないときだけ 0 でない）
 */
export interface TiltFrame {
  T: M3
  pivot: V3
  delta: number
}

export const IDENTITY3: M3 = [1, 0, 0, 0, 1, 0, 0, 0, 1]
/** 傾きなしの枠 */
export const NO_TILT: TiltFrame = { T: IDENTITY3, pivot: [0, 0, 0], delta: 0 }

const RAD = Math.PI / 180

/** φ を −180〜180 に */
export function wrapDegrees(p: number): number {
  if (!Number.isFinite(p)) return 0
  if (p >= -180 && p <= 180) return p
  const w = ((((p + 180) % 360) + 360) % 360) - 180
  return w === -180 ? 180 : w
}

/** 保存データ・状態の傾き（無い・壊れていれば [0, 0]。θ は 0〜90 に収める） */
export function tiltOf(s: { flatTilt?: unknown }): [number, number] {
  const a = Array.isArray(s.flatTilt) ? s.flatTilt : []
  const t = typeof a[0] === 'number' && Number.isFinite(a[0]) ? Math.min(90, Math.max(0, a[0])) : 0
  const p = typeof a[1] === 'number' && Number.isFinite(a[1]) ? wrapDegrees(a[1]) : 0
  return [t, p]
}

/** 傾いているか（θ ≠ 0。φ だけでは面は変わらない） */
export function isTilted(t: readonly [number, number]): boolean {
  return t[0] !== 0
}

/** 面の法線（今の平面の (横, 奥, 縦) の並び） */
export function tiltNormal(theta: number, phi: number): V3 {
  const t = theta * RAD
  const p = phi * RAD
  return [Math.sin(t) * Math.cos(p), Math.sin(t) * Math.sin(p), Math.cos(t)]
}

/**
 * 傾きの回転 T（q0 = T (q̂ − π) + π）。T = Sᵀ で、S は縦の軸 e を法線 n へ最短で倒す回転（軸 (−sin φ, cos φ, 0) の周りに θ。
 * 計画の R_φ · R_θ · R_φ⁻¹ と同じ）。Tᵀ e縦 = n。θ = 0 ならちょうど単位行列
 */
export function tiltMatrix(theta: number, phi: number): M3 {
  const c = Math.cos(theta * RAD)
  const s = Math.sin(theta * RAD)
  const kx = -Math.sin(phi * RAD)
  const ky = Math.cos(phi * RAD)
  const v = 1 - c
  // S の行
  const S = [c + v * kx * kx, v * kx * ky, s * ky, v * kx * ky, c + v * ky * ky, -s * kx, -s * ky, s * kx, c]
  return transpose(S)
}

export function transpose(m: M3): M3 {
  return [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]]
}

export function mul3(a: M3, b: M3): M3 {
  const o = new Array(9).fill(0)
  for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) for (let k = 0; k < 3; k++) o[3 * i + j] += a[3 * i + k] * b[3 * k + j]
  return o
}

export function apply3(m: M3, v: readonly number[]): V3 {
  return [0, 1, 2].map((i) => m[3 * i] * v[0] + m[3 * i + 1] * v[1] + m[3 * i + 2] * v[2]) as V3
}

const dot = (a: readonly number[], b: readonly number[]) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]

/** 箱の中心（並びは d のまま） */
export function boxCenter(d: Domain): V3 {
  return [(d.xmin + d.xmax) / 2, (d.ymin + d.ymax) / 2, (d.zmin + d.zmax) / 2]
}

const halves = (d: Domain): V3 => [(d.xmax - d.xmin) / 2, (d.ymax - d.ymin) / 2, (d.zmax - d.zmin) / 2]

/**
 * 傾けた面の位置の範囲（d は平面に合わせて巡回させた設定の箱）: 箱の中心から角までの、法線の向きの距離。
 * 傾き 0 なら縦の座標の範囲そのもの（今の planeRange と同じ数）
 */
export function tiltRange(d: Domain, theta: number, phi: number): [number, number] {
  if (theta === 0) return [d.zmin, d.zmax]
  const n = tiltNormal(theta, phi)
  const h = halves(d)
  const r = Math.abs(n[0]) * h[0] + Math.abs(n[1]) * h[1] + Math.abs(n[2]) * h[2]
  const bv = (d.zmin + d.zmax) / 2
  return [bv - r, bv + r]
}

// ---- 計算エンジンの回転（equation.rs の Space::rotation_matrix と同じ決まり）----

/** 回転の組 (0,1), (0,2), …, (n−2, n−1) */
function pairs(n: number): [number, number][] {
  const out: [number, number][] = []
  for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) out.push([i, j])
  return out
}

/** 回転角（ラジアン。組の順）から回転行列（n × n。行ごとの配列の配列）。計算エンジンと同じ: 組ごとに行 i, j を回す */
export function rotationMatrix(angles: readonly number[], n: number): number[][] {
  const m: number[][] = Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? 1 : 0)))
  pairs(n).forEach(([i, j], k) => {
    const a = angles[k] ?? 0
    if (a === 0) return
    const c = Math.cos(a)
    const s = Math.sin(a)
    const ri = m[i].slice()
    const rj = m[j].slice()
    for (let col = 0; col < n; col++) {
      m[i][col] = c * ri[col] - s * rj[col]
      m[j][col] = s * ri[col] + c * rj[col]
    }
  })
  return m
}

/**
 * 回転行列 M（n × n、行列式 1）を、計算エンジンの回転角（ラジアン。組の順）に分ける（rotationMatrix の逆）。
 * M = G_K ⋯ G_1 なので、右から G_1ᵀ, G_2ᵀ, … を掛けて単位行列にする: 組 (i, j) で X[i][j] を 0 にする角 atan2(−X[i][j], X[i][i])
 */
export function givensAngles(M: readonly (readonly number[])[]): number[] {
  const n = M.length
  const X = M.map((r) => r.slice())
  return pairs(n).map(([i, j]) => {
    const a = Math.atan2(-X[i][j], X[i][i])
    if (a === 0) return 0
    const c = Math.cos(a)
    const s = Math.sin(a)
    for (let r = 0; r < n; r++) {
      const xi = X[r][i]
      const xj = X[r][j]
      X[r][i] = xi * c - xj * s
      X[r][j] = xi * s + xj * c
    }
    return a
  })
}

/**
 * 依頼の回転に傾きを掛ける（SL10 の 1。flatRequestSpace の後、依頼ごとに 1 回）。rotation はラジアン、axes は巡回させた軸、
 * B は巡回させた設定の箱の中心。回す中心は、回転していない式・回転の中心が箱の中心の式なら B（依頼の回転の中心を B にする）、
 * ほかは利用者の回転の中心（このときだけ、依頼の位置を delta だけずらす。面の中の絵も (T − I)(中心 − B) の面の中の成分だけずれる。0 章）
 */
export function composeTilt(
  rotation: readonly number[],
  center: readonly number[],
  axes: readonly [number, number, number],
  T: M3,
  B: V3,
): { rotation: number[]; center: number[]; frame: TiltFrame } {
  const n = rotation.length > 0 ? Math.round((1 + Math.sqrt(1 + 8 * rotation.length)) / 2) : Math.max(5, center.length)
  const R = rotationMatrix(rotation, n)
  const rotated = rotation.some((a) => a !== 0)
  const frame = tiltFrameOf(rotation, center, axes, T, B)
  const out = Array.from({ length: n }, (_, k) => center[k] ?? 0)
  if (!rotated) axes.forEach((a, k) => (out[a] = B[k]))
  // 埋め込んだ T（表示中の座標の番号の所だけ）× R
  const Tf: number[][] = Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? 1 : 0)))
  for (let a = 0; a < 3; a++) for (let b = 0; b < 3; b++) Tf[axes[a]][axes[b]] = T[3 * a + b]
  const M = Tf.map((row) => Array.from({ length: n }, (_, j) => row.reduce((s, v, k) => s + v * R[k][j], 0)))
  return { rotation: givensAngles(M), center: out, frame }
}

/** composeTilt の枠だけ（回転角を分けない。傾きを変えたとき、式ごとに毎コマ求める） */
export function tiltFrameOf(rotation: readonly number[], center: readonly number[], axes: readonly [number, number, number], T: M3, B: V3): TiltFrame {
  const rotated = rotation.some((a) => a !== 0)
  const m: V3 = axes.map((a) => center[a] ?? 0) as V3
  const atBox = m.every((v, k) => v === B[k])
  if (!rotated || atBox) return { T: T.slice(), pivot: [B[0], B[1], B[2]], delta: 0 }
  return { T: T.slice(), pivot: m, delta: pivotDelta(T, B, m) }
}

/** 回す中心が π のとき、依頼の位置に足す量: c_e = c − B縦 + n · (B − π) + π縦（π = B なら 0） */
export function pivotDelta(T: M3, B: V3, pivot: V3): number {
  const n: V3 = [T[6], T[7], T[8]]
  return -B[2] + dot(n, [B[0] - pivot[0], B[1] - pivot[1], B[2] - pivot[2]]) + pivot[2]
}

/** 2 つの枠が同じか */
export function sameFrame(a: TiltFrame | null, b: TiltFrame | null): boolean {
  const x = a ?? NO_TILT
  const y = b ?? NO_TILT
  return x.delta === y.delta && x.T.every((v, k) => v === y.T[k]) && x.pivot.every((v, k) => v === y.pivot[k])
}

/**
 * 画素ごとの層の 1 次式（座標ごとに [A_k0, A_k1, A_k2, b_k]。画素の (横, 奥, uPos) から式の座標へ）を、枠 from で作ったものから
 * 枠 to のものに直す（SL10 の 4。依頼を待たずに画面で直す）。uPos は画面の位置 c のまま（to の delta はここで足す。
 * GLSL は位置を畳み込まないので、from の delta は効かない）:
 * q0 = K (h, d, c) + K δ_to e縦 − K π_to + T_from (π_to − π_from) + π_from、K = T_from T_toᵀ
 */
export function retiltAffine(affine: readonly number[], from: TiltFrame | null, to: TiltFrame | null): number[] {
  const f = from ?? NO_TILT
  const t = to ?? NO_TILT
  if (t.delta === 0 && f.T.every((v, k) => v === t.T[k]) && f.pivot.every((v, k) => v === t.pivot[k])) return affine.slice()
  const K = mul3(f.T, transpose(t.T))
  const a = apply3(K, [-t.pivot[0], -t.pivot[1], t.delta - t.pivot[2]])
  const b = apply3(f.T, [t.pivot[0] - f.pivot[0], t.pivot[1] - f.pivot[1], t.pivot[2] - f.pivot[2]])
  const off = [0, 1, 2].map((i) => a[i] + b[i] + f.pivot[i])
  const out = affine.slice()
  for (let k = 0; 4 * k + 3 < affine.length; k++) {
    const A = [affine[4 * k], affine[4 * k + 1], affine[4 * k + 2]]
    for (let j = 0; j < 3; j++) out[4 * k + j] = A[0] * K[j] + A[1] * K[3 + j] + A[2] * K[6 + j]
    out[4 * k + 3] = affine[4 * k + 3] + dot(A, off)
  }
  return out
}

/**
 * 面の上の点 (u, v)（画面の 2D の座標）を、画面の 3D の座標 q̂（巡回させた並び）にする（枠は回す中心 B・delta 0 のもの）。
 * カーソルの下の点の札で、元の座標を出すため
 */
export function planeToSpace(T: M3, B: V3, u: number, v: number, c: number): V3 {
  const q = apply3(transpose(T), [u - B[0], v - B[1], c - B[2]])
  return [q[0] + B[0], q[1] + B[1], q[2] + B[2]]
}

/**
 * 設定の箱 d（巡回させた並び）を、傾けた面（位置 c）で切った多角形。uv は面の上の 2D の座標（画面の横・奥）、
 * pts は画面の 3D の座標 q̂。まわる順。面が箱に当たらなければ空
 */
export function slicePolygon(d: Domain, theta: number, phi: number, c: number): { uv: [number, number][]; pts: V3[] } {
  const T = tiltMatrix(theta, phi)
  const n = tiltNormal(theta, phi)
  const B = boxCenter(d)
  const lo: V3 = [d.xmin, d.ymin, d.zmin]
  const hi: V3 = [d.xmax, d.ymax, d.zmax]
  if (![0, 1, 2].every((k) => Number.isFinite(lo[k]) && Number.isFinite(hi[k]) && hi[k] > lo[k])) return { uv: [], pts: [] }
  const corner = (i: number): V3 => [i & 1 ? hi[0] : lo[0], i & 2 ? hi[1] : lo[1], i & 4 ? hi[2] : lo[2]]
  const side = (p: V3) => dot(n, [p[0] - B[0], p[1] - B[1], p[2] - B[2]]) - (c - B[2])
  const size = Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2])
  const pts: V3[] = []
  const add = (p: V3) => {
    if (!pts.some((q) => Math.hypot(q[0] - p[0], q[1] - p[1], q[2] - p[2]) <= 1e-12 * size)) pts.push(p)
  }
  for (let i = 0; i < 8; i++) {
    for (const bit of [1, 2, 4]) {
      if (i & bit) continue
      const p = corner(i)
      const q = corner(i | bit)
      const sp = side(p)
      const sq = side(q)
      if (sp === 0) add(p)
      if (sq === 0) add(q)
      if ((sp < 0 && sq > 0) || (sp > 0 && sq < 0)) {
        const t = sp / (sp - sq)
        add([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t])
      }
    }
  }
  if (pts.length < 3) return { uv: [], pts: [] }
  const uv = pts.map((p) => {
    const q = apply3(T, [p[0] - B[0], p[1] - B[1], p[2] - B[2]])
    return [q[0] + B[0], q[1] + B[1]] as [number, number]
  })
  const cu = uv.reduce((s, p) => s + p[0], 0) / uv.length
  const cv = uv.reduce((s, p) => s + p[1], 0) / uv.length
  const order = uv.map((p, k) => ({ k, a: Math.atan2(p[1] - cv, p[0] - cu) })).sort((x, y) => x.a - y.a)
  return { uv: order.map((o) => uv[o.k]), pts: order.map((o) => pts[o.k]) }
}

// ---- 面の式の欄（D17）----

/**
 * 1 次式の面 a · p = d（a は設定の (横, 奥, 縦) の並び。巡回させる前）から、今の平面の傾き [θ, φ] と位置 c。
 * a を平面の並びに巡回させ、縦の成分が負なら a と d の符号を両方変える（同じ面。θ ≤ 90°）。θ = 0 なら φ は prevPhi のまま。
 * 角度は丸めない。B は巡回させた設定の箱の中心
 */
export function planeFromCoefficients(aIn: V3, d: number, plane: FlatPlane, prevPhi: number, B: V3): { tilt: [number, number]; pos: number } {
  let a = cycle(aIn, plane)
  let dd = d
  if (a[2] < 0) {
    a = a.map((v) => -v) as V3
    dd = -d
  }
  const len = Math.hypot(a[0], a[1], a[2])
  const n = a.map((v) => v / len) as V3
  const theta = Math.acos(Math.min(1, Math.max(-1, n[2]))) / RAD
  const phi = n[0] === 0 && n[1] === 0 ? prevPhi : Math.atan2(n[1], n[0]) / RAD
  const pos = dd / len - dot(n, B) + B[2]
  return { tilt: [theta, phi], pos: pos === 0 ? 0 : pos }
}

/** 係数を有効数字 3 桁で（-0 は 0） */
function num3(v: number): string {
  const r = Number(v.toPrecision(3))
  return String(r === 0 ? 0 : r)
}

/**
 * 今の面の式（灰色で出す。D17）: |a| = 1 にそろえ、係数は有効数字 3 桁（例 0.577x+0.577y+0.577z=0）。
 * names は設定の (横, 奥, 縦) の座標の名前（巡回させる前）、B は巡回させた設定の箱の中心
 */
export function planeText(theta: number, phi: number, c: number, plane: FlatPlane, names: readonly [string, string, string], B: V3): string {
  const n = tiltNormal(theta, phi)
  const d = c - B[2] + dot(n, B)
  const a = uncycle(n, plane)
  let s = ''
  a.forEach((v, k) => {
    // 単位の法線の丸めの誤差（cos 90° = 6e-17 など）は 0 とみなす
    if (Math.abs(v) < 1e-9) return
    const t = num3(v)
    if (t === '0') return
    const sign = v < 0 ? '-' : s === '' ? '' : '+'
    const abs = t.replace(/^-/, '')
    s += `${sign}${abs === '1' ? '' : abs}${names[k]}`
  })
  return `${s === '' ? '0' : s}=${num3(Math.abs(d) < 1e-12 ? 0 : d)}`
}
