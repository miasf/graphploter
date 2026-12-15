// 線形写像の行（文書 14 `docs/plan-linear-maps.md` の LX1）の鍵の行列: 補間・頂点に掛ける・行列式。
// three.js を使わない純粋な関数（テストは linearKeys.test.ts）。
//
// 鍵は 3×3 を行ごとに並べた 9 個（2×2 の A は左上に入れ、右下は 1）。段が k 個あり、K_0 = I、K_1 … K_k は計算エンジンが返す（2.2）。
// 移行 s ∈ [0, k] の鍵は、j = ⌊s⌋、τ = s − j の段 j で K(s) = (1 − τ) K_j + τ K_{j+1}（まっすぐの道）。
// 回転として動かす道（極分解。LX9）は、段ごとに stageKey の中で選ぶ（stagePath）

/** 鍵（計算エンジンの linear_keys から）。m は K_1 … K_k の 9k 個。turns・path は回転として動かす道（LX9）で使う */
export interface Keys {
  n: 2 | 3
  k: number
  m: Float64Array
  turns?: Float64Array
  path?: 'auto' | 'straight' | 'turn'
  /** 元の行列の大きさ [行, 列]（計算エンジンの linear_size。LX6。3×2・2×3 は正方でない） */
  size?: [number, number]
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

/** 段 j（0 から）の τ ∈ [0, 1] での鍵。道は stagePath（まっすぐか回転として。LX9） */
function stageKey(keys: Keys, j: number, tau: number): Float64Array {
  const prev = keyOf(keys, j)
  if (stagePath(keys, j) === 'turn') {
    // 毎コマ呼ぶので、段の数を切り出さず（subarray を作らず）位置で読む。1 段目は K_0 = I なので掛けない
    const P = turnAt(keys.turns!, tau, keys.n, 15 * j)
    return j === 0 ? P : mul3(P, prev)
  }
  const next = keyOf(keys, j + 1)
  const out = new Float64Array(9)
  for (let i = 0; i < 9; i++) out[i] = (1 - tau) * prev[i] + tau * next[i]
  return out
}

// ---- 回転として動かす道（極分解 M = QS。文書 14 の LX9・D2）----
// 計算エンジンの linear_turns が段ごとに 15 個 [有無, 自動, 角, 軸 3 個, S の 9 個] を返す（det M ≤ 0 の段は全部 0）。
// 回転として動かす段は P(τ) = R(τθ)((1 − τ)I + τS)、K(s) = P(τ) K_j（R は軸まわりのロドリゲスの式。2D の軸は z）

/** 段 j（0 から）に回転として動かす道の数があるか（det ≤ 0 の段・turns が来ていなければ無い） */
function hasTurn(keys: Keys, j: number): boolean {
  const t = keys.turns
  return !!t && t.length >= 15 * (j + 1) && t[15 * j] === 1
}

/** 段 j（0 から）の回転として動かす道の数（15 個。無ければ null） */
function turnOf(keys: Keys, j: number): Float64Array | null {
  return hasTurn(keys, j) ? keys.turns!.subarray(15 * j, 15 * j + 15) : null
}

/** 3×3 の積 */
function mul3(a: ArrayLike<number>, b: ArrayLike<number>): Float64Array {
  const c = new Float64Array(9)
  for (let i = 0; i < 3; i++) for (let k = 0; k < 3; k++) c[3 * i + k] = a[3 * i] * b[k] + a[3 * i + 1] * b[3 + k] + a[3 * i + 2] * b[6 + k]
  return c
}

/** 回転として動かす段の P(τ) = R(τθ)((1 − τ)I + τS)（9 個）。turn は 15 個の並び（o から読む）。2D（n = 2）は z 軸まわり */
export function turnAt(turn: ArrayLike<number>, tau: number, n: 2 | 3, o = 0): Float64Array {
  const phi = tau * turn[o + 2]
  const x = n === 2 ? 0 : turn[o + 3]
  const y = n === 2 ? 0 : turn[o + 4]
  const z = n === 2 ? 1 : turn[o + 5]
  const s = Math.sin(phi)
  const c = Math.cos(phi)
  const t = 1 - c
  const R0 = t * x * x + c, R1 = t * x * y - s * z, R2 = t * x * z + s * y
  const R3 = t * x * y + s * z, R4 = t * y * y + c, R5 = t * y * z - s * x
  const R6 = t * x * z - s * y, R7 = t * y * z + s * x, R8 = t * z * z + c
  // B = (1 − τ)I + τS を列ごとに作って R を掛ける（毎コマ呼ぶので配列を作らない）
  const out = new Float64Array(9)
  for (let k = 0; k < 3; k++) {
    const b0 = tau * turn[o + 6 + k] + (k === 0 ? 1 - tau : 0)
    const b1 = tau * turn[o + 9 + k] + (k === 1 ? 1 - tau : 0)
    const b2 = tau * turn[o + 12 + k] + (k === 2 ? 1 - tau : 0)
    out[k] = R0 * b0 + R1 * b1 + R2 * b2
    out[3 + k] = R3 * b0 + R4 * b1 + R5 * b2
    out[6 + k] = R6 * b0 + R7 * b1 + R8 * b2
  }
  return out
}

/** 段 j（0 から）の道: path が straight ならまっすぐ、turn なら回転として、auto（無ければ）なら自動の印。turns の無い段はいつもまっすぐ */
export function stagePath(keys: Keys, j: number): 'straight' | 'turn' {
  if (!hasTurn(keys, j)) return 'straight'
  const p = keys.path ?? 'auto'
  return p === 'turn' || (p === 'auto' && keys.turns![15 * j + 1] === 1) ? 'turn' : 'straight'
}

/** 回転として動かせる段があるか（⚙「回転として」を選べるか） */
export function canTurn(keys: Keys): boolean {
  for (let j = 0; j < keys.k; j++) if (hasTurn(keys, j)) return true
  return false
}

/** まっすぐの道で潰れる s（計算エンジンの linear_collapse）から、回転として動かす段の分を除く（回転として動かす段は潰れない） */
export function collapseOnPath(keys: Keys, collapse: readonly number[]): number[] {
  return collapse.filter((s) => stagePath(keys, Math.max(1, Math.ceil(s)) - 1) === 'straight')
}

/** 有効 6 桁（整数に近ければ整数。負の符号は −） */
function sig6(v: number): string {
  const r = Math.round(v)
  const s = Math.abs(v - r) <= 1e-9 * Math.max(1, Math.abs(v)) ? String(r) : String(Number(v.toPrecision(6)))
  return s === '-0' ? '0' : s.replace('-', '−')
}

/** 対称な S（鍵の 9 個）の固有値（大きい順）。n = 2 は左上の 2×2 */
function symEigen(S: ArrayLike<number>, n: 2 | 3): number[] {
  if (n === 2) {
    const [a, b, d] = [S[0], S[1], S[4]]
    const m = (a + d) / 2
    const r = Math.hypot((a - d) / 2, b)
    return [m + r, m - r]
  }
  // 3×3 の対称行列: 三角関数の解き方
  const p1 = S[1] ** 2 + S[2] ** 2 + S[5] ** 2
  if (p1 === 0) return [S[0], S[4], S[8]].sort((u, v) => v - u)
  const q = (S[0] + S[4] + S[8]) / 3
  const p = Math.sqrt(((S[0] - q) ** 2 + (S[4] - q) ** 2 + (S[8] - q) ** 2 + 2 * p1) / 6)
  const B = Array.from({ length: 9 }, (_, i) => (S[i] - (i % 4 === 0 ? q : 0)) / p)
  const r = Math.min(1, Math.max(-1, det3(B) / 2))
  const phi = Math.acos(r) / 3
  const e1 = q + 2 * p * Math.cos(phi)
  const e3 = q + 2 * p * Math.cos(phi + (2 * Math.PI) / 3)
  return [e1, 3 * q - e1 - e3, e3]
}

/** 段の回転として動かす道の中身（「回転 90° と伸び縮み 1, 1」） */
function turnText(t: ArrayLike<number>, n: 2 | 3): string {
  const deg = sig6((t[2] * 180) / Math.PI)
  const stretch = symEigen(Array.from({ length: 9 }, (_, i) => t[6 + i]), n).map(sig6).join(', ')
  if (n === 2) return `回転 ${deg}° と伸び縮み ${stretch}`
  const big = Math.max(Math.abs(t[3]), Math.abs(t[4]), Math.abs(t[5]))
  const axis = [t[3], t[4], t[5]].map((v) => sig6(Number((v / big).toPrecision(4)))).join(', ')
  return `回転 ${deg}°（軸 (${axis}) の周り）と伸び縮み ${stretch}`
}

/**
 * 式の下の止まった文に足す「動かし方: 回転として（回転 90° と伸び縮み 1, 1。自動）」「動かし方: まっすぐ」。段ごとに違えば「1 段目 …、2 段目 …」。
 * names（写す順の因子の名前。LX7 の linear_stages）が段の数と同じなら、段の番号の代わりに名前で「B 回転として（…）、A まっすぐ」
 */
export function linearPathText(keys: Keys, names?: readonly string[]): string {
  const auto = (keys.path ?? 'auto') === 'auto'
  const one = (j: number) => {
    const t = turnOf(keys, j)
    if (!t || stagePath(keys, j) === 'straight') return 'まっすぐ'
    return `回転として（${turnText(t, keys.n)}${auto ? '。自動' : ''}）`
  }
  const stages = Array.from({ length: keys.k }, (_, j) => one(j))
  if (stages.every((v) => v === stages[0])) return `動かし方: ${stages[0]}`
  const named = !!names && names.length === keys.k
  return `動かし方: ${stages.map((v, j) => `${named ? names[j] : `${j + 1} 段目`} ${v}`).join('、')}`
}

/**
 * ⚙「回転として」を選べないときの理由（回転として動かせる段があれば空）。label は行列の名前（「A」）。
 * det < 0: 回転だけでは裏返せない。det = 0（と 0 に近い正の値）: 回転の向きが 1 つに決まらない。
 * 段が 2 つ以上（合成。LX7）なら、全部掛けた行列ではなく段ごとの話（どの段の因子も det ≤ 0）。names は写す順の因子の名前
 */
export function linearPathReason(keys: Keys, label = 'A', names?: readonly string[]): string {
  if (canTurn(keys)) return ''
  // 正方でない行列（LX6）: 極分解が無い（段には分けない。因子が正方でないので）
  const size = keys.size
  if (size && size[0] !== size[1]) return `${size[0]}×${size[1]} の行列（正方でない）は回転として動かせないので、まっすぐ動かします`
  if (keys.k > 1) {
    const list = names && names.length === keys.k ? `（${names.join('、')}）` : ''
    return `どの段の因子${list}も det ≤ 0（裏返すか潰す）なので、回転として動かせる段がありません。まっすぐ動かします`
  }
  const d = det3(keyOf(keys, keys.k))
  const det = detName(label)
  if (d < 0) return `${det} = ${sig6(d)} ≤ 0: 回転だけでは裏返せない（det が正から負へ移るには、途中で${keys.n === 3 ? '体積' : '面積'} 0 を通る）ので、まっすぐ動かします`
  return `${det} ${d === 0 ? '=' : '≈'} 0: 潰す行列なので、回転の向きが 1 つに決まりません。まっすぐ動かします`
}

/**
 * 計算エンジンの止まった文（行列式と階数「det A = 3 · …」）から行列の名前を読む（読めなければ A）。
 * 積・べきの名前は括弧に続けて書く「det(A⁻¹A) = 1」「det(AB) = det A · det B = …」（計算エンジンの `op_name`）ので、括弧ごと「(A⁻¹A)」を返す
 */
export function linearLabel(texts: readonly string[]): string {
  const m = /^det(?: (.+?)|(\(.+?\))) [=≈]/.exec(texts[1] ?? '')
  return m?.[1] ?? m?.[2] ?? 'A'
}

/** 「det A」「det(AB)」: 括弧でくくった名前は空白を入れずに続ける（止まった文と同じ形） */
export function detName(label: string): string {
  return label.startsWith('(') ? `det${label}` : `det ${label}`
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
  return stageKey(keys, j, tau)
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
  planes: 14,
  /** 2 次形式の主軸（LX10。2 次形式の行だけ） */
  axis: 15,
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

/** 3D の部品（文書 14 の LX6・D8。3×3・2×3）の ⚙ のチェック（どれも既定で出す） */
export const LINEAR_GROUPS_3D: readonly { label: string; bits: number }[] = [
  { label: '床の格子', bits: (1 << ROLE.gridU) | (1 << ROLE.gridV) },
  { label: '単位立方体', bits: 1 << ROLE.cube },
  { label: '単位球', bits: 1 << ROLE.sphere },
  { label: '基底', bits: (1 << ROLE.basis1) | (1 << ROLE.basis2) | (1 << ROLE.basis3) },
]

/** 結果の部品の役のビット（linearRoleBits）から、⚙ の部品のチェック（立方体か球があれば 3D の組）。結果が無ければ 2D の組 */
export function linearGroups(roles: number | undefined): readonly { label: string; bits: number }[] {
  return (roles ?? 0) & ((1 << ROLE.cube) | (1 << ROLE.sphere)) ? LINEAR_GROUPS_3D : LINEAR_GROUPS
}

/** 3D の「3 つの座標平面の格子」（LX6・D8）: x = 0・y = 0 の平面の格子（床の格子と合わせて 3 つ）。既定で出さない。部品が結果にあるときだけ出す */
export const LINEAR_PLANES_GROUP = { label: '3 つの座標平面の格子', bits: 1 << ROLE.planes } as const

/** ⚙ の説明の 1 段落目（行列の大きさで変える。size は計算エンジンの linear_size。無ければ 2×2） */
export function linearHint(size: readonly number[] | undefined): string {
  const [r, c] = size && size.length === 2 ? size : [2, 2]
  if (c === 3) {
    const to = r === 2 ? '床（z = 0）の平面へ潰れる様子' : ' A でどう形を変えるか'
    return `空間の点 x を A x へ移す行列 A の図です。床の方眼・1 辺 1 の立方体・半径 1 の球（の円）が${to}を、移行 s で 0（元の形）から 1（写した形）まで動かして見ます。基底 e₁（赤）・e₂（青）・e₃（緑）の行き先が A の列です`
  }
  if (r === 3) return '平面の点 x を空間の点 A x へ移す行列 A の図です。床の方眼・1 辺 1 の正方形・半径 1 の円が、空間の中の平面へ動きます。基底 e₁ = (1, 0)（赤）・e₂ = (0, 1)（青）の行き先が A の 1 列目と 2 列目です'
  return '点 x を A x へ移す行列 A の図です。方眼・1 辺 1 の正方形・半径 1 の円が A でどう形を変えるかを、移行 s で 0（元の形）から 1（写した形）まで動かして見ます。基底 e₁ = (1, 0)（赤）・e₂ = (0, 1)（青）の行き先が A の 1 列目と 2 列目です'
}

/**
 * ⚙ の 2 つ目の補足（固有ベクトルと特異値の軸）。大きさで図が違う（LX6）: 3×3 は単位球と楕円体、
 * 3×2 は固有ベクトルが無く空間の中の楕円、2×3 は固有ベクトルが無く床の楕円。大きさが無ければ 2×2
 */
export function linearAxesHint(size: readonly number[] | undefined): string {
  const [r, c] = size && size.length === 2 ? size : [2, 2]
  const eigen = '固有ベクトル（紫）は、写しても向きが変わらない向き（A v = λ v）。まっすぐ動かすと、その直線の上の点は直線の上だけを動きます。'
  if (r === 3 && c === 3) return `${eigen}特異値の軸（橙）は単位球の上の直交する 3 本で、s = 1 で写した楕円体の半軸に重なります（長さが特異値）`
  if (r === 3) return '特異値の軸（橙）は単位円の上の直交する 2 本で、s = 1 で空間の中の平面に写った楕円の長い軸と短い軸に重なります（長さが特異値）。正方でない行列には固有ベクトルがありません'
  if (c === 3) return '特異値の軸（橙）は単位球の上の直交する向きで、s = 1 で床に写った楕円の長い軸と短い軸に重なります（長さが特異値。核の向きは 0 に潰れる）。正方でない行列には固有ベクトルがありません'
  return `${eigen}特異値の軸（橙）は単位円の上の直交する 2 本で、s = 1 で写した楕円の長い軸と短い軸に重なります（長さが特異値）`
}

/**
 * ⚙ の「核と像」のチェック（文書 14 の LX4・D3）: 階数が落ちたときだけ出す（部品が結果にあるときだけ）。既定で出し、外すと hide にビットが立つ
 */
export const LINEAR_RANK_GROUP = { label: '核と像', bits: (1 << ROLE.kernel) | (1 << ROLE.image) } as const

/** 結果の部品にある役のビット（1 << 役）。⚙ のチェックを部品があるときだけ出すのに使う */
export function linearRoleBits(parts: readonly { role: number }[]): number {
  let bits = 0
  for (const p of parts) bits |= 1 << p.role
  return bits
}

/** 核の色（D12: 灰色の破線） */
export const KERNEL_COLOR = '#8a8a8a'

/** 像の色（D12: 明るい画面では黒、暗い画面では白の太線）。背景の色の明るさ（0〜1）から */
export function imageColor(backgroundLuminance: number): string {
  return backgroundLuminance > 0.5 ? '#000000' : '#ffffff'
}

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
  // 向きの分かる図形（LX2・D4。裏返ると鏡文字になる）
  { label: 'F の字（向き）', bits: 1 << ROLE.mark },
]

/**
 * 結果に合わせた既定で出さない部品のチェック（LX6）: F の字は部品があるとき（平面の図。3D の 3×3・2×3 には無い）だけ、
 * 固有ベクトルは正方の行列のときだけ（正方でない行列に固有値は無い）。roles・size が無ければ全部
 */
export function linearOptional(roles: number | undefined, size: readonly number[] | undefined): readonly { label: string; bits: number }[] {
  return LINEAR_OPTIONAL.filter((g) => {
    if (g.bits === 1 << ROLE.mark) return roles === undefined || (roles & g.bits) !== 0
    if (g.bits === 1 << ROLE.eigen) return !size || size[0] === size[1]
    return true
  })
}

/** 既定で出さない役のビット（3D の座標平面の格子も。LX6） */
export const LINEAR_OPTIONAL_BITS = LINEAR_OPTIONAL.reduce((b, g) => b | g.bits, 0) | LINEAR_PLANES_GROUP.bits

/** 役ごとの決まった色（D12: 固有ベクトルは紫・特異値の軸は橙。式の色の表にある色）。無い役は式の色 */
export const ROLE_COLORS: Readonly<Partial<Record<number, string>>> = {
  [ROLE.eigen]: '#6042a6',
  // 2 次形式の主軸（LX10）も固有ベクトルなので同じ紫
  [ROLE.axis]: '#6042a6',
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

// ---- 2 次形式の行（文書 14 の LX10）: 主軸の部品を線形写像の層で描く ----

/** 2 次形式の行の説明（計算エンジンの種類の文。「2 次形式 · 楕円（…） · 固有値 3, 1」）か */
export function isQuadraticForm(kind: string | undefined): boolean {
  return /^2 次形式 · /.test(kind ?? '')
}

/** ⚙「主軸」のチェック（既定で出す。外すと PlotItem.linear.hide にビットが立つ。計算し直さない） */
export const QUADRATIC_AXES_GROUP = { label: '主軸', bits: 1 << ROLE.axis } as const

/** 主軸の部品を、線形写像の層に渡す形にする（鍵は単位行列 1 段。部品は動かさない） */
export function quadraticLayerData(axes: { parts: { role: number; shape: number; fixed: boolean; start: number; count: number }[]; points: Float32Array }) {
  return { keys: { n: 3 as const, k: 1, m: Float64Array.from(IDENTITY) }, collapse: [], parts: axes.parts, points: axes.points, texts: [], stages: [] }
}
