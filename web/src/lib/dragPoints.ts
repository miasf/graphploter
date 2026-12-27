// 点のドラッグ（文書 6 の N4・D5・D6）: 取っ手の一覧と、カーソルの下の点 → スライダー（欄）の値。
// 画面に依らない純粋な関数だけを置く（テストしやすくする）。取っ手は計算エンジン（locus.rs の handles_of）が返し、
// 常微分方程式の初期値の欄の取っ手（D5 の (3)）だけは、欄の文字と状態の名前からここで作る。
// 座標は全部「表示中の座標」（画面の横・奥・縦。2D は縦 0）

import type { SceneWrite } from './views/scene.ts'

export type Vec3 = [number, number, number]

/** ドラッグの取っ手 */
export type Handle =
  /** 1 つのパラメータで決まる点: その曲線に沿って動く。curve は [値, x, y, z, …]（線の切れ目は NaN） */
  | { kind: 'along'; param: string; at: Vec3; curve: Float64Array }
  /** パラメータの 1 次式で決まる点: p = p0 + J (a − a0)。jacobian は 3 × k（行ごと）、values は今の値 a0 */
  | { kind: 'free'; params: string[]; at: Vec3; jacobian: number[]; values: number[] }
  /** 欄の値（常微分方程式の初期値・初期時刻）。fields は表示中の座標ごとの欄（'init:0'・'t0'。無ければ null） */
  | { kind: 'field'; at: Vec3; fields: (string | null)[] }
  /** 動かせない点（パラメータを 2 つ以上使う曲がった式）。押すと札に理由を出す */
  | { kind: 'fixed'; at: Vec3; params: string[] }
  /** ジュリア集合の小窓の固定した点 c（文書 3 の F4）。動かすと c が変わる（スライダー・欄ではない） */
  | { kind: 'julia'; at: Vec3 }
  /** 複素数のスライダーそのものの点（行が `c` だけ）。動かすと c = 横 + 奥 i（文書 3 の Y3 で見つけた。前はつかめなかった） */
  | { kind: 'complex'; param: string; at: Vec3 }
  /** 複素数の行（complexRow.ts）の、押した点 z と、断面の線の両端。輪の代わりにひし形（Viewer の setComplexMarks）で描く */
  | { kind: 'probe'; role: 'probe' | 'p' | 'q' | 'shadow'; at: Vec3 }
  /** 分野ごとの見方の点（文書 25 の FV0b）: 座標ごとに、行の中の k 番目の数・⚙ の値・スライダーへ書き戻す（App の moveSceneHandle） */
  | { kind: 'text'; at: Vec3; write: readonly SceneWrite[]; within?: readonly [number | null, number | null] | null }
  /**
   * 商の類の点（文書 27 の NQ4）: 成分ごとのスライダーの名前（スライダー 1 つでない成分は null）。glued なら貼った形（円・円柱・トーラス）の上の点。
   * 新しい値は計算エンジンに聞く（evalExpr.ts の quotientMove）
   */
  | { kind: 'class'; at: Vec3; names: [string | null, string | null]; glued: boolean }

/** 商の類の点の取っ手（計算エンジンの handles の 1 つから）。動かせないスライダー（`sliders` に無い名前）を使うなら null */
export function classHandle(at: Vec3, write: readonly SceneWrite[], sliders: ReadonlySet<string>): Handle | null {
  const name = (w: SceneWrite | undefined) => (w && 'turn' in w ? w.turn : w && 'param' in w ? w.param : null)
  const names: [string | null, string | null] = [name(write[0]), name(write[1])]
  const used = names.filter((n) => n !== null)
  if (used.length === 0 || used.some((n) => !sliders.has(n))) return null
  return { kind: 'class', at, names, glued: write.some((w) => w !== null && 'turn' in w) }
}

/** 縦（z）にだけ動く取っ手か（支える平面の縁の点など。文書 41 の CG7） */
export const upright = (h: Handle) => h.kind === 'text' && !h.write[0] && !h.write[1] && !!h.write[2]

/** 値 v を、書き込んでよい範囲（分割の点なら、隣の点の手前まで。文書 28）に収める */
export function withinRange(v: number, within: readonly [number | null, number | null] | null | undefined): number {
  return within ? Math.min(within[1] ?? Infinity, Math.max(within[0] ?? -Infinity, v)) : v
}

/** 下端 a と上端 b の間の割合（0〜1 に収める。代表点が小区間の外へ出ないように。文書 28） */
export function shareOf(v: number, a: number, b: number): number {
  return a < b ? Math.min(1, Math.max(0, (v - a) / (b - a))) : 0
}

/** 取っ手の輪の当たり判定（CSS の画素。D6。タッチは指が太いので広く） */
export const HANDLE_HIT_PX = { mouse: 12, touch: 20 } as const

/** 動かせる取っ手か */
export function draggable(h: Handle): boolean {
  return h.kind !== 'fixed'
}

/**
 * 計算エンジンの取っ手の列（locus.rs の encode_handles）を読む: 取っ手ごとに [種類, x, y, z, k, スライダーの番号 × k, m, データ × m]。
 * `sliders` は計算エンジンに渡したスライダーの名前（番号の元）。読めない所があれば、そこまで
 */
export function decodeHandles(data: ArrayLike<number>, sliders: string[]): Handle[] {
  const out: Handle[] = []
  let i = 0
  while (i + 5 <= data.length) {
    const kind = data[i]
    const at: Vec3 = [data[i + 1], data[i + 2], data[i + 3]]
    const k = data[i + 4]
    if (i + 6 + k > data.length) break
    const params = Array.from({ length: k }, (_, j) => sliders[data[i + 5 + j]] ?? '')
    const m = data[i + 5 + k]
    const from = i + 6 + k
    if (from + m > data.length || params.some((p) => p === '')) break
    const body = Float64Array.from({ length: m }, (_, j) => data[from + j])
    if (kind === 0 && k === 1) out.push({ kind: 'along', param: params[0], at, curve: body })
    else if (kind === 1 && m === 4 * k) out.push({ kind: 'free', params, at, values: Array.from(body.subarray(0, k)), jacobian: Array.from(body.subarray(k)) })
    else if (kind === 2) out.push({ kind: 'fixed', at, params })
    i = from + m
  }
  return out
}

/** 動かせない点の札の文（D5） */
export function fixedNote(h: Handle): string | null {
  if (h.kind !== 'fixed') return null
  return `動かせません（${h.params.join(' と ')} の両方を使う曲がった式のため）`
}

/** 点 p から線分 ab への、一番近い点の比 s（0〜1）と距離 */
function nearest(p: Vec3, a: Vec3, b: Vec3): { s: number; d: number } {
  const ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
  const L = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2]
  const s = L > 0 ? Math.min(1, Math.max(0, ((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1] + (p[2] - a[2]) * ab[2]) / L)) : 0
  return { s, d: Math.hypot(a[0] + s * ab[0] - p[0], a[1] + s * ab[1] - p[1], a[2] + s * ab[2] - p[2]) }
}

/**
 * 曲線に沿って動く取っ手: カーソルの下の点 p に一番近い曲線の点の値（線分の中は直線で補間）。
 * 自分と交わる曲線で交点の向こうの枝へ飛ばないよう、今の値 `now` の前後 1/8（値の幅の）の中で一番近い点が、
 * 全体で一番近い点より 2 画素以上遠くなければ、そちらを使う（2 画素以内に点があれば必ずそちら）
 */
export function alongValue(curve: Float64Array, p: Vec3, now: number, pixel: number): number | null {
  let lo = Infinity
  let hi = -Infinity
  for (let i = 0; i + 3 < curve.length; i += 4) {
    const v = curve[i]
    if (Number.isFinite(v)) {
      lo = Math.min(lo, v)
      hi = Math.max(hi, v)
    }
  }
  if (!(lo <= hi)) return null
  const window = (hi - lo) / 8
  let all: { d: number; v: number } | null = null
  let near: { d: number; v: number } | null = null
  for (let i = 4; i + 3 < curve.length; i += 4) {
    const v0 = curve[i - 4]
    const v1 = curve[i]
    if (!Number.isFinite(v0) || !Number.isFinite(v1)) continue
    const a: Vec3 = [curve[i - 3], curve[i - 2], curve[i - 1]]
    const b: Vec3 = [curve[i + 1], curve[i + 2], curve[i + 3]]
    if (![...a, ...b].every(Number.isFinite)) continue
    const { s, d } = nearest(p, a, b)
    const v = v0 + s * (v1 - v0)
    if (!all || d < all.d) all = { d, v }
    if (Number.isFinite(now) && Math.abs(v - now) <= window && (!near || d < near.d)) near = { d, v }
  }
  if (!all) return null
  return near && near.d <= all.d + 2 * pixel ? near.v : all.v
}

/** k × k の連立 1 次方程式（部分ピボット選択のガウスの消去法）。解けなければ null */
function solve(m: number[][], b: number[], tiny = 0): number[] | null {
  const n = b.length
  const a = m.map((row, i) => [...row, b[i]])
  for (let c = 0; c < n; c++) {
    let p = c
    for (let r = c + 1; r < n; r++) if (Math.abs(a[r][c]) > Math.abs(a[p][c])) p = r
    if (!(Math.abs(a[p][c]) > tiny)) return null
    ;[a[c], a[p]] = [a[p], a[c]]
    for (let r = c + 1; r < n; r++) {
      const f = a[r][c] / a[c][c]
      for (let j = c; j <= n; j++) a[r][j] -= f * a[c][j]
    }
  }
  const x = new Array<number>(n).fill(0)
  for (let c = n - 1; c >= 0; c--) {
    let s = a[c][n]
    for (let j = c + 1; j < n; j++) s -= a[c][j] * x[j]
    x[c] = s / a[c][c]
  }
  return x.every(Number.isFinite) ? x : null
}

/**
 * 自由に動く取っ手: a = a0 + J⁺ (p − p0)（J⁺ は擬似逆行列 (JᵀJ)⁻¹Jᵀ。2D で 2 つのパラメータなら J の逆行列と同じ）。
 * J の列が平行（同じ向きにしか動かない）なら、ごく小さな正則化で一番小さい動きにする
 */
export function freeValues(h: Extract<Handle, { kind: 'free' }>, p: Vec3): number[] | null {
  const k = h.params.length
  const J = (r: number, c: number) => h.jacobian[r * k + c]
  const d = [p[0] - h.at[0], p[1] - h.at[1], p[2] - h.at[2]]
  const jtj = Array.from({ length: k }, (_, i) => Array.from({ length: k }, (_, j) => J(0, i) * J(0, j) + J(1, i) * J(1, j) + J(2, i) * J(2, j)))
  const trace = jtj.reduce((s, row, i) => s + row[i], 0)
  const jtd = Array.from({ length: k }, (_, i) => J(0, i) * d[0] + J(1, i) * d[1] + J(2, i) * d[2])
  let delta = solve(jtj, jtd, 1e-10 * trace)
  if (!delta) {
    for (let i = 0; i < k; i++) jtj[i][i] += 1e-9 * trace
    delta = solve(jtj, jtd)
  }
  return delta && h.values.map((v, i) => v + delta[i])
}

/** 欄に書く刻み: 表示範囲の幅の 10⁻³ を、10 のべきに丸めたもの */
export function fieldStep(span: number): number {
  return 10 ** Math.floor(Math.log10(Math.max(span, 1e-300) * 1e-3))
}

/** 欄に書く文字（刻みに丸め、刻みの桁まで） */
export function fieldText(v: number, span: number): string {
  const step = fieldStep(span)
  const digits = Math.max(0, -Math.round(Math.log10(step)))
  const s = (Math.round(v / step) * step).toFixed(Math.min(digits, 12))
  return s === '-0' || /^-0\.0*$/.test(s) ? s.slice(1) : s
}

/**
 * カーソルの下の点 p から、新しいパラメータ（欄）の値。動かせなければ null。
 * `now` は今のスライダーの値、`pixel` は 1 画素の長さ（表示中の座標で）、`span` は表示範囲の幅（欄の刻み。対数の軸では座標ごと）
 */
export function valuesFor(h: Handle, p: Vec3, now: Record<string, number>, pixel: number, span: number | readonly number[] = pixel * 1000): Record<string, number> | null {
  switch (h.kind) {
    case 'along': {
      const v = alongValue(h.curve, p, now[h.param] ?? NaN, pixel)
      return v === null ? null : { [h.param]: v }
    }
    case 'free': {
      const a = freeValues(h, p)
      return a && Object.fromEntries(h.params.map((n, i) => [n, a[i]]))
    }
    case 'field': {
      const out: Record<string, number> = {}
      h.fields.forEach((f, k) => {
        if (f !== null) out[f] = Number(fieldText(p[k], typeof span === 'number' ? span : (span[k] ?? span[0])))
      })
      return Object.keys(out).length > 0 ? out : null
    }
    case 'fixed':
    case 'julia':
    case 'complex':
    case 'text':
    case 'class':
    case 'probe':
      return null
  }
}

/**
 * 複素数のスライダーの点を、カーソルの下の点 p（横・奥）へ動かしたときの値（実部, 虚部）。
 * スライダーの複素平面（ComplexPad）と同じく刻みにそろえる（行の文と値の文が刻みの桁のまま）
 */
export function complexValueAt(p: Vec3, step: number): [number, number] | null {
  if (!Number.isFinite(p[0]) || !Number.isFinite(p[1])) return null
  const snap = (v: number) => (step > 0 ? Math.round(v / step) * step : v)
  return [snap(p[0]), snap(p[1])]
}

/** 欄の文字が数だけか（D5 の (3)。空なら既定の値なので `empty` を返す） */
function plainNumber(latex: string | undefined): number | 'empty' | null {
  const s = (latex ?? '').trim().replace(/^\\?−/, '-')
  if (s === '') return 'empty'
  return /^[-+]?(\d+\.?\d*|\.\d+)$/.test(s) ? Number(s) : null
}

/**
 * 常微分方程式の初期値の取っ手（D5 の (3)）。表示中の座標の名前 `shown`（2D は 2 つ、3D は 3 つ）のうち、状態の名前は初期値の欄、
 * 独立変数の名前は初期時刻の欄から位置を決める。欄が数だけ（空なら既定: 初期値 1・初期時刻 t0）でなければ取っ手なし。
 * 2D は表示中の 2 つとも、3D は 2 つ以上が欄に対応しているときだけ（残りの座標は 0）
 */
export function odeFieldHandle(states: string[], indep: string | undefined, init: string[], t0: string | undefined, solvedT0: number, shown: string[], flat: boolean): Handle | null {
  const at: Vec3 = [0, 0, 0]
  const fields: (string | null)[] = [null, null, null]
  let mapped = 0
  for (let k = 0; k < shown.length && k < 3; k++) {
    const name = shown[k]
    const j = states.indexOf(name)
    if (j >= 0) {
      const v = plainNumber(init[j])
      if (v === null) return null
      at[k] = v === 'empty' ? 1 : v
      fields[k] = `init:${j}`
      mapped++
    } else if (indep !== undefined && name === indep) {
      const v = plainNumber(t0)
      if (v === null) return null
      at[k] = v === 'empty' ? (Number.isFinite(solvedT0) ? solvedT0 : 0) : v
      fields[k] = 't0'
      mapped++
    }
  }
  if (mapped < (flat ? Math.min(2, shown.length) : 2)) return null
  return { kind: 'field', at, fields }
}
