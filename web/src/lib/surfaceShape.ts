// 座標系の座標面のゆがみ（文書 10 の SL13・D21・D24・D25）の、three.js・Svelte に依存しない部分（surfaceShape.test.ts）。
//
// 計算担当（'surface' の頼み。core/src/surface.rs）は、縦（固定した座標）の範囲のチェビシェフ・ロバットの 65 点ごとに、
// ゆがみの種類（継ぎ目・極・つぶれ・長さを保つ倍率・角度・面積・c が距離か）と、隅の図の 17 枚 × 33 × 33 点の面を返す。
// 頼むのは座標系・並び・範囲・パラメータが変わったときだけ。位置を動かしている間は、倍率は両隣の点の線形補間、ほかは一番近い点の値を使う

/** ゆがみの種類を頼む c の点の数 */
export const SURFACE_NODES = 65
/** 隅の図の面: c の枚数と 1 枚の 1 辺の点の数（surface.rs の LAYERS・LAYER_SIDE） */
export const SURFACE_LAYERS = 17
export const SURFACE_LAYER_SIDE = 33
/** 計算担当の 1 つの c の数の個数（surface.rs の INFO_LEN） */
export const SURFACE_INFO_LEN = 13

/** 1 つの c のゆがみの種類 */
export interface SurfaceInfo {
  /** 横・奥の両端の縁がつながっている（継ぎ目） */
  seam: [boolean, boolean]
  /** 横の最小・最大・奥の最小・最大の縁が 1 点（極） */
  pole: [boolean, boolean, boolean, boolean]
  /** 面がつぶれている */
  collapsed: boolean
  /** 長さを保つ倍率 (√E, √G)。保たなければ null */
  scale: [number, number] | null
  conformal: boolean
  equalArea: boolean
  /** c が面からの距離 */
  distance: boolean
}

export interface SurfaceShapeData {
  /** c の点（小さい順）と、その点のゆがみの種類 */
  cs: number[]
  infos: SurfaceInfo[]
  /** 隅の図の面（17 × 33 × 33 × 3）と、その c の範囲 */
  layers: Float32Array | null
  lo: number
  hi: number
}

/** [lo, hi] のチェビシェフ・ロバットの点 n 個（小さい順。端はちょうど lo・hi） */
export function surfaceNodes(lo: number, hi: number, n = SURFACE_NODES): number[] {
  const m = n - 1
  const mid = (lo + hi) / 2
  const half = (hi - lo) / 2
  return Array.from({ length: n }, (_, k) => (k === 0 ? lo : k === m ? hi : mid - half * Math.cos((Math.PI * k) / m)))
}

/** 計算担当の数の列（c ごとに 13 個）を読む。形が合わなければ null */
export function readSurfaceInfo(v: ArrayLike<number>, cs: number[]): SurfaceInfo[] | null {
  if (v.length !== cs.length * SURFACE_INFO_LEN) return null
  const out: SurfaceInfo[] = []
  for (let k = 0; k < cs.length; k++) {
    const b = (j: number) => v[k * SURFACE_INFO_LEN + j] !== 0
    const x = (j: number) => v[k * SURFACE_INFO_LEN + j]
    out.push({
      seam: [b(0), b(1)],
      pole: [b(2), b(3), b(4), b(5)],
      collapsed: b(6),
      scale: b(7) && Number.isFinite(x(8)) && Number.isFinite(x(9)) ? [x(8), x(9)] : null,
      conformal: b(10),
      equalArea: b(11),
      distance: b(12),
    })
  }
  return out
}

/** c に一番近い点の番号 */
function nearest(d: SurfaceShapeData, c: number): number {
  let best = 0
  for (let k = 1; k < d.cs.length; k++) if (Math.abs(d.cs[k] - c) < Math.abs(d.cs[best] - c)) best = k
  return best
}

/** c のゆがみの種類（一番近い点の値） */
export function infoAt(d: SurfaceShapeData, c: number): SurfaceInfo | null {
  return d.cs.length > 0 ? d.infos[nearest(d, c)] : null
}

/** この座標系の面は長さを保って開けるか（つぶれていない点の全部で長さを保ち、そういう点が 1 つ以上ある） */
export function unrollable(d: SurfaceShapeData | null): boolean {
  if (!d) return false
  const live = d.infos.filter((i) => !i.collapsed)
  return live.length > 0 && live.every((i) => i.scale !== null)
}

/**
 * c の「長さで開く」の倍率（両隣の点の線形補間。c が範囲の外なら端の点）。一番近い点がつぶれている・長さを保たないなら null
 */
export function unrollScale(d: SurfaceShapeData, c: number): [number, number] | null {
  const n = d.cs.length
  if (n === 0) return null
  const near = d.infos[nearest(d, c)]
  if (near.collapsed || !near.scale) return null
  if (c <= d.cs[0]) return d.infos[0].scale
  if (c >= d.cs[n - 1]) return d.infos[n - 1].scale
  let k = 0
  while (k < n - 2 && d.cs[k + 1] < c) k++
  const a = d.infos[k].scale
  const b = d.infos[k + 1].scale
  if (!a || !b) return near.scale
  const t = (c - d.cs[k]) / (d.cs[k + 1] - d.cs[k] || 1)
  return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/** 倍率が 1 に近いか（長さで開いても変わらない向き） */
const nearOne = (s: number) => Math.abs(s - 1) <= 1e-6

/**
 * 長さで開いた図の軸の名前（D24 のやること 3）: 倍率が 1 なら元の名前、倍率が固定した座標の値と同じなら「ρθ」のように前に付け、
 * ほかは「θ（長さ）」。axis は 0（横）・1（奥）
 */
export function unrolledName(d: SurfaceShapeData, axis: 0 | 1, name: string, fixed: string): string {
  const live: { c: number; s: number }[] = []
  d.cs.forEach((c, k) => {
    const s = d.infos[k].scale
    if (s && !d.infos[k].collapsed) live.push({ c, s: s[axis] })
  })
  if (live.length === 0 || live.every((p) => nearOne(p.s))) return name
  if (live.every((p) => Math.abs(p.s - Math.abs(p.c)) <= 1e-6 * Math.max(1, Math.abs(p.c)))) return `${fixed}${name}`
  return `${name}（長さ）`
}

/**
 * ゆがみの 1 行（D24 のやること 2）。unrolled は長さで開いた図か。fixed は固定した座標の名前（「この r では…」）
 */
export function distortionText(i: SurfaceInfo | null, unrolled: boolean, fixed: string): string {
  if (!i) return ''
  if (i.collapsed) return `この ${fixed} では面がつぶれています`
  if (i.scale && (unrolled || (nearOne(i.scale[0]) && nearOne(i.scale[1])))) return '長さ・角度・面積は本当の値（開いた図）'
  if (i.scale) return '長さで開くと、長さ・角度・面積が本当の値になります'
  if (i.conformal) return '角度は正しい（長さ・面積はゆがむ）'
  if (i.equalArea) return '面積の比は正しい（長さ・角度はゆがむ）'
  return '長さ・角度・面積がゆがむ'
}

/**
 * 隅の図の面の、c の点（両隣の枚の線形補間）を out に書く（33 × 33 × 3。設定の座標）。c は範囲に収める。
 * 計算できない点（NaN）はそのまま NaN
 */
export function layerAt(layers: Float32Array, lo: number, hi: number, c: number, out: Float32Array): void {
  const per = SURFACE_LAYER_SIDE * SURFACE_LAYER_SIDE * 3
  const m = SURFACE_LAYERS - 1
  const t = hi > lo ? Math.min(1, Math.max(0, (c - lo) / (hi - lo))) * m : 0
  const k = Math.min(m - 1, Math.floor(t))
  const f = t - k
  const a = k * per
  const b = (k + 1) * per
  for (let j = 0; j < per; j++) out[j] = layers[a + j] + (layers[b + j] - layers[a + j]) * f
}

/** 座標面の形の頼みの鍵（座標系の式・名前・並び・範囲・パラメータ・定義） */
export function surfaceShapeKey(req: { map: string; names: string; order: readonly number[]; ranges: readonly number[]; params: unknown; definitions?: string }): string {
  return JSON.stringify([req.map, req.names, req.order, req.ranges, req.params, req.definitions ?? ''])
}

/** 2D の範囲の縁の印（Viewer.setSurfaceMarks）: c のゆがみの種類から。つぶれていれば印なし */
export function surfaceMarks(i: SurfaceInfo | null): { seam: [boolean, boolean]; pole: [boolean, boolean, boolean, boolean] } | null {
  if (!i || i.collapsed) return null
  if (!i.seam.some(Boolean) && !i.pole.some(Boolean)) return null
  return { seam: [...i.seam], pole: [...i.pole] }
}
