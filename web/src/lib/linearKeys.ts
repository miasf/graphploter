// 線形写像の行（文書 14 `docs/plan-linear-maps.md` の LX1）の鍵の行列: 補間・頂点に掛ける・行列式。
// three.js を使わない純粋な関数（テストは linearKeys.test.ts）。
//
// 鍵は 3×3 を行ごとに並べた 9 個（2×2 の A は左上に入れ、右下は 1）。段が k 個あり、K_0 = I、K_1 … K_k は計算エンジンが返す（2.2）。
// 移行 s ∈ [0, k] の鍵は、j = ⌊s⌋、τ = s − j の段 j で K(s) = (1 − τ) K_j + τ K_{j+1}（まっすぐの道）。
// 回転として動かす道（極分解。LX9）は、段ごとに stageKey の中で選ぶ

/** 鍵（計算エンジンの linear_keys から）。m は K_1 … K_k の 9k 個。turns・path は回転として動かす道（LX9）で使う */
export interface Keys {
  n: 2 | 3
  k: number
  m: Float64Array
  turns?: Float64Array
  path?: 'auto' | 'straight' | 'turn'
}

/** 単位行列の鍵 */
export const IDENTITY: readonly number[] = [1, 0, 0, 0, 1, 0, 0, 0, 1]

/** 計算エンジンの並び [n, k, K_1 の 9 個, …] を鍵にする（形が合わなければ null） */
export function parseKeys(raw: ArrayLike<number>): Keys | null {
  if (raw.length < 2) return null
  const n = raw[0]
  const k = raw[1]
  if ((n !== 2 && n !== 3) || !Number.isInteger(k) || k < 1 || raw.length !== 2 + 9 * k) return null
  return { n, k, m: Float64Array.from(Array.prototype.slice.call(raw, 2) as number[]) }
}

/** 段の終わりの鍵 K_j（j = 0 は単位行列） */
function keyOf(keys: Keys, j: number): ArrayLike<number> {
  return j === 0 ? IDENTITY : keys.m.subarray(9 * (j - 1), 9 * j)
}

/** 段 j（0 から）の τ ∈ [0, 1] での鍵。今はまっすぐの道だけ（回転として動かす道は LX9 でここに足す） */
function stageKey(prev: ArrayLike<number>, next: ArrayLike<number>, tau: number): Float64Array {
  const out = new Float64Array(9)
  for (let i = 0; i < 9; i++) out[i] = (1 - tau) * prev[i] + tau * next[i]
  return out
}

/** 移行 s の鍵 K(s)（9 個）。s は 0〜k に丸める（NaN なら最後まで写した k） */
export function keyAt(keys: Keys, s: number): Float64Array {
  const k = keys.k
  const v = Number.isNaN(s) ? k : Math.min(k, Math.max(0, s))
  const j = Math.min(k - 1, Math.floor(v))
  const tau = v - j
  // 段の終わり（τ = 1）は鍵そのもの（丸めの差で段の終わりがずれないように）
  if (tau === 1) return Float64Array.from(keyOf(keys, j + 1) as ArrayLike<number>)
  if (tau === 0) return Float64Array.from(keyOf(keys, j) as ArrayLike<number>)
  return stageKey(keyOf(keys, j), keyOf(keys, j + 1), tau)
}

/**
 * 点（3 つずつ）に鍵を掛ける（out があればそこに書く）。NaN の点（線の切れ目）は 3 つとも NaN のまま
 */
export function applyKey(q: Float32Array, K: ArrayLike<number>, out: Float32Array = new Float32Array(q.length)): Float32Array {
  const [a, b, c, d, e, f, g, h, i] = [K[0], K[1], K[2], K[3], K[4], K[5], K[6], K[7], K[8]]
  for (let p = 0; p + 2 < q.length; p += 3) {
    const x = q[p]
    const y = q[p + 1]
    const z = q[p + 2]
    if (Number.isNaN(x) || Number.isNaN(y) || Number.isNaN(z)) {
      out[p] = out[p + 1] = out[p + 2] = NaN
      continue
    }
    out[p] = a * x + b * y + c * z
    out[p + 1] = d * x + e * y + f * z
    out[p + 2] = g * x + h * y + i * z
  }
  return out
}

/** 鍵の行列式 */
export function det3(K: ArrayLike<number>): number {
  return K[0] * (K[4] * K[8] - K[5] * K[7]) - K[1] * (K[3] * K[8] - K[5] * K[6]) + K[2] * (K[3] * K[7] - K[4] * K[6])
}

// ---- ほかの式を写す（文書 14 の LX5）: 写される式の頂点・法線に鍵を掛ける ----

/** 鍵が単位行列か（s = 0 では頂点をそのまま使う） */
export function isIdentityKey(K: ArrayLike<number>): boolean {
  for (let i = 0; i < 9; i++) if (K[i] !== IDENTITY[i]) return false
  return true
}

/**
 * 基準点 o（文書 3 の K0。頂点は o からの差）のある点に鍵を掛ける: 本当の位置 q + o を K で移し、また o からの差にする
 * （K (q + o) − o = K q + (K o − o)）。o が無い・0 なら applyKey と同じ
 */
export function applyKeyFrom(q: Float32Array, K: ArrayLike<number>, o?: readonly number[] | null): Float32Array {
  const out = applyKey(q, K)
  if (!o || (o[0] === 0 && o[1] === 0 && o[2] === 0)) return out
  const d = [0, 1, 2].map((i) => K[3 * i] * o[0] + K[3 * i + 1] * o[1] + K[3 * i + 2] * o[2] - o[i])
  for (let p = 0; p + 2 < out.length; p += 3) {
    out[p] += d[0]
    out[p + 1] += d[1]
    out[p + 2] += d[2]
  }
  return out
}

/** 余因子行列 cof K = (det K) K^{−T}（行ごとの 9 個）。法線を移す（2.2: n′ ∥ (cof K) n） */
export function cofactor(K: ArrayLike<number>): Float64Array {
  const [a, b, c, d, e, f, g, h, i] = [K[0], K[1], K[2], K[3], K[4], K[5], K[6], K[7], K[8]]
  return Float64Array.from([e * i - f * h, f * g - d * i, d * h - e * g, c * h - b * i, a * i - c * g, b * g - a * h, b * f - c * e, c * d - a * f, a * e - b * d])
}

/**
 * 面の法線（3 つずつ）を鍵で移す: 余因子行列を掛けて長さ 1 にする。det K < 0 では三角形の回る向きと一緒に反転する（表裏は保たれる）。
 * 移した法線が 0 になる（潰れている）頂点があれば null（呼び出し側が三角形から作り直す）。NaN の法線はそのまま
 */
export function moveNormals(n: Float32Array, K: ArrayLike<number>): Float32Array | null {
  const C = cofactor(K)
  // 0 とみなす長さ: 余因子行列の大きさに比べて丸め誤差の程度
  let scale = 0
  for (let i = 0; i < 9; i++) scale = Math.max(scale, Math.abs(C[i]))
  const tiny = 1e-9 * scale
  const out = new Float32Array(n.length)
  for (let p = 0; p + 2 < n.length; p += 3) {
    const x = n[p]
    const y = n[p + 1]
    const z = n[p + 2]
    if (Number.isNaN(x) || Number.isNaN(y) || Number.isNaN(z)) {
      out[p] = out[p + 1] = out[p + 2] = NaN
      continue
    }
    const u = C[0] * x + C[1] * y + C[2] * z
    const v = C[3] * x + C[4] * y + C[5] * z
    const w = C[6] * x + C[7] * y + C[8] * z
    const len = Math.hypot(u, v, w)
    // 元の法線が 0（面積 0 の三角形だけの頂点）なら 0 のまま
    if (!(len > tiny)) {
      if (x === 0 && y === 0 && z === 0) continue
      return null
    }
    out[p] = u / len
    out[p + 1] = v / len
    out[p + 2] = w / len
  }
  return out
}

// ---- 部品の役と形・画面の決まり（three.js を使わない所からも読む） ----

/** 部品の役（計算エンジンの linear_map::Role と同じ番号） */
export const ROLE = {
  gridU: 0,
  gridV: 1,
  square: 2,
  circle: 3,
  basis1: 4,
  basis2: 5,
  basis3: 6,
  mark: 7,
  eigen: 8,
  singular: 9,
  kernel: 10,
  image: 11,
  cube: 12,
  sphere: 13,
} as const

/** 部品の形（計算エンジンの linear_map::Shape と同じ番号） */
export const SHAPE = { lines: 0, strip: 1, fill: 2, tips: 3 } as const

/** ⚙ の部品のチェック（外すと PlotItem.linear.hide にビットが立つ。D3: どれも既定で出す） */
export const LINEAR_GROUPS: readonly { label: string; bits: number }[] = [
  { label: '格子', bits: (1 << ROLE.gridU) | (1 << ROLE.gridV) },
  { label: '単位正方形', bits: 1 << ROLE.square },
  { label: '単位円', bits: 1 << ROLE.circle },
  { label: '基底', bits: (1 << ROLE.basis1) | (1 << ROLE.basis2) | (1 << ROLE.basis3) },
]

/** 基底の色（D12: e₁ 赤・e₂ 青・e₃ 緑。式の色の表にある色） */
export const BASIS_COLORS = ['#c74440', '#2d70b3', '#388c46'] as const

/** 線形写像の行の計算エンジンの式（`@linear(…)`。latex.ts が `\vec{x}\mapsto A\vec{x}` から作る） */
export const LINEAR_ROW = /^\s*@linear\s*\(/

/** 式の下の説明に足す止まった文（種類の名前・行列式と階数。D5。固有値・特異値は LX3 でチェックがオンのときだけ） */
export function linearTexts(texts: string[]): string[] {
  return texts.slice(0, 2).filter((t) => t !== '')
}

// ---- 既定で出さない部品（固有ベクトル・特異値の軸。LX3・D3）と、その文 ----

/** ⚙ の既定で出さない部品のチェック（入れると PlotItem.linear.show にビットが立つ） */
export const LINEAR_OPTIONAL: readonly { label: string; bits: number }[] = [
  { label: '固有ベクトル', bits: 1 << ROLE.eigen },
  { label: '特異値の軸（楕円の軸）', bits: 1 << ROLE.singular },
]

/** 既定で出さない役のビット */
export const LINEAR_OPTIONAL_BITS = LINEAR_OPTIONAL.reduce((b, g) => b | g.bits, 0)

/** 役ごとの決まった色（D12: 固有ベクトルは紫・特異値の軸は橙。式の色の表にある色）。無い役は式の色 */
export const ROLE_COLORS: Readonly<Partial<Record<number, string>>> = {
  [ROLE.eigen]: '#6042a6',
  [ROLE.singular]: '#fa7e19',
}

/** 部品の出し入れの設定（PlotItem.linear の一部） */
export interface LinearShowing {
  hide?: number
  show?: number
}

/** 層が出さない役のビット: 外した部品（hide）と、既定で出さない部品のうちチェックを入れていないもの */
export function linearHiddenBits(l: LinearShowing | undefined): number {
  return (l?.hide ?? 0) | (LINEAR_OPTIONAL_BITS & ~(l?.show ?? 0))
}

/** ⚙ のチェック（bits の部品）が入っているか */
export function linearGroupShown(l: LinearShowing | undefined, bits: number): boolean {
  return (linearHiddenBits(l) & bits) === 0
}

/** ⚙ のチェックを変えた後の hide・show（既定で出す部品は hide、既定で出さない部品は show のビット。0 なら undefined） */
export function linearToggled(l: LinearShowing | undefined, bits: number, shown: boolean): { hide: number | undefined; show: number | undefined } {
  let hide = l?.hide ?? 0
  let show = l?.show ?? 0
  const opt = bits & LINEAR_OPTIONAL_BITS
  const base = bits & ~LINEAR_OPTIONAL_BITS
  if (opt) show = shown ? show | opt : show & ~opt
  if (base) hide = shown ? hide & ~base : hide | base
  return { hide: hide === 0 ? undefined : hide, show: show === 0 ? undefined : show }
}

/**
 * 式の下の説明に足す文: 止まった文（種類・行列式と階数）と、チェックが入っているときだけ固有値の文・特異値の文（D5・LX3 の 6）。
 * texts は計算エンジンの linear_texts を \n で分けたもの（種類／行列式と階数／固有値／特異値）
 */
export function linearInfoTexts(texts: string[], l: LinearShowing | undefined): string[] {
  const show = l?.show ?? 0
  const extra = [show & (1 << ROLE.eigen) ? texts[2] : '', show & (1 << ROLE.singular) ? texts[3] : '']
  return [...linearTexts(texts), ...extra.filter((t) => !!t)]
}

/** チェックを変えたとき、説明（info）の中の文を入れ替える（計算し直さない）。見つからなければそのまま */
export function swapLinearInfo(info: string, texts: string[], before: LinearShowing | undefined, after: LinearShowing | undefined): string {
  const old = linearInfoTexts(texts, before).join(' · ')
  const now = linearInfoTexts(texts, after).join(' · ')
  if (old === now || old === '' || !info.includes(old)) return info
  return info.replace(old, now)
}
