/**
 * 像集合の重なりの回数の文（文書 13 docs/plan-relations.md の MP0・2.5・D9）。
 * 計算エンジンは数だけ返す（MeshResult.multiplicity の 9 個）。文は画面側で組み立てる（dimensionText.ts と同じ形）。
 *
 * 像の面積・重なりを数えた面積は、画素で数えた近似なので「≈」と 3 桁で出す。
 * 重なりを数えた面積は、パラメータで積分した面積 ∬|J| du dv と同じもの（#129）。
 */
import type { MultiplicityOptions } from './types'
import { branchNum } from './branchText.ts'

/** 有効数字 digits 桁（負の数は −） */
function sig(v: number, digits: number): string {
  if (v === 0 || !Number.isFinite(v)) return '0'
  return String(Number(v.toPrecision(digits))).replace('-', '−')
}

/**
 * 情報の行の文（面積は計算する範囲（画面の 1.5 倍。README の「余白と作り直しの決まり」）の中で数えたもの）。`r` は [最大, 像の面積, 重なりを数えた面積, 向きを付けた面積, 1 重, 2 重, 3 重, 4 重以上の面積, 重なりか（0・1）]。
 * 重なりが無ければ（2 重以上が像の面積の 0.5 % 以下。つなぎ目の画素だけ）null。`signed` なら向きを付けた面積も添える
 */
export function multiplicityText(r: ArrayLike<number> | undefined, digits = 3, signed = false): string | null {
  if (!r || r.length < 9 || r[8] !== 1) return null
  const [max, image, counted, oriented] = Array.from(r).slice(0, 4)
  const parts = [`パラメータが像を最大 ${Math.round(max)} 重に覆う`, `像の面積 ≈ ${sig(image, digits)}`, `重なりを数えた面積 ≈ ${sig(counted, digits)}`]
  // 向きを付けた面積: 像の面積の 0.1 % より小さければ 0（裏返った所と打ち消し合う (u², v) など）
  if (signed) parts.push(`向きを付けた面積 ≈ ${sig(Math.abs(oriented) < 1e-3 * image ? 0 : oriented, digits)}`)
  // 画像は計算する範囲で数える（範囲の外の部分は入らない）
  return parts.join(' · ') + '（計算する範囲の中）'
}

/** 保存データの重なりの色分けの設定を確かめる（外から来る共有リンクのため。既定 = 自動・向きなしなら undefined） */
export function savedMultiplicity(v: unknown): MultiplicityOptions | undefined {
  if (!v || typeof v !== 'object') return undefined
  const o = v as Record<string, unknown>
  const mode = o.mode === 'on' || o.mode === 'off' ? o.mode : undefined
  const signed = o.signed === true ? true : undefined
  return mode || signed ? { ...(mode ? { mode } : {}), ...(signed ? { signed } : {}) } : undefined
}

/**
 * 「写像か」の色分けの文（文書 13 の RL8・D7）。`r` は MeshData.relationCounts の並び:
 * [向き（0 x ごと・1 y ごと）, 下, 上, 列の数, 帯を出したか（0 なら null）, 続きの数 m, (始め, 終わり, 個数, 確か) × m]。
 * 個数は 0 以上・−1 無限・−2 画面の外にだけある・−3 台の外。
 * 文は「x ∈ [−2, −1) ∪ (1, 2] で y が無い · x ∈ (−1, 1) で y が 2 つ」（同じ個数の続きを区間にしてつなぐ）。区間の端は、画面の端なら閉じ、
 * 個数の変わる所なら開く（その点そのものの個数は言わない）。数えたのは画面の中だけ（グラフが画面の外にだけある所は塗らず、文にも出さない）。
 * `kinds` は色の見本に出す種類（0・2・3・4（4 以上）・−1（無限））
 */
export interface FibreText {
  text: string
  kinds: number[]
  /** 触れる根を含む（確かでない）続きがあるか */
  unsure: boolean
}

/** 1 つの個数の言い方で、区間を何個まで書くか（ほかは「など」） */
const FIBRE_MAX_INTERVALS = 4

export function fibreText(r: ArrayLike<number> | undefined): FibreText | null {
  if (!r || r.length < 6) return null
  const a = Array.from(r)
  const [axis, lo, hi, , shown, m] = a
  if (shown !== 1 || a.length < 6 + 4 * m) return null
  const [v, w] = axis === 1 ? ['y', 'x'] : ['x', 'y']
  const span = hi - lo
  // 端は画面の幅の 1/1000 の刻みに丸めてから（二分法で詰めた 0.99997 を 1 と書く）、π の分数・整数で読みやすく
  const step = span > 0 ? Math.pow(10, Math.floor(Math.log10(span)) - 3) : 0
  const num = (x: number) => {
    if (!(step > 0)) return branchNum(x, span)
    // 刻みの半分より近い π の分数（分母 1・2・3・4・6）は π で書く
    for (const q of [1, 2, 3, 4, 6]) {
      const p = Math.round((x * q) / Math.PI)
      if (p !== 0 && Math.abs(x - (p * Math.PI) / q) <= step / 2) return branchNum((p * Math.PI) / q, span)
    }
    return branchNum(Math.round(x / step) * step, span)
  }
  const groups = new Map<number, { from: number; to: number; sure: boolean }[]>()
  for (let k = 0; k < m; k++) {
    const [from, to, n, sure] = a.slice(6 + 4 * k, 10 + 4 * k)
    if (!(n === 0 || n === -1 || n >= 2)) continue
    const list = groups.get(n) ?? []
    list.push({ from, to, sure: sure === 1 })
    groups.set(n, list)
  }
  const interval = (s: { from: number; to: number }) =>
    `${s.from <= lo ? '[' : '('}${num(s.from)}, ${num(s.to)}${s.to >= hi ? ']' : ')'}`
  const what = (n: number) => {
    if (n === 0) return `${w} が無い`
    if (n === -1) return `${w} が無数（区間）`
    return n < 10 ? `${w} が ${n} つ` : `${w} が ${n} 個`
  }
  // 並び: 0 個、2 個以上（少ない順）、無限
  const order = [...groups.keys()].sort((p, q) => (p === -1 ? 1 : q === -1 ? -1 : p - q))
  const parts = order.map((n) => {
    const list = groups.get(n) ?? []
    const shown = list.slice(0, FIBRE_MAX_INTERVALS).map(interval).join(' ∪ ')
    const more = list.length > FIBRE_MAX_INTERVALS ? ` など ${list.length} か所` : ''
    return `${v} ∈ ${shown}${more} で ${what(n)}`
  })
  const text = parts.length > 0 ? parts.join(' · ') : `どの ${v} にも ${w} が 1 つ`
  const kinds = [...new Set(order.map((n) => (n >= 4 ? 4 : n)))]
  const unsure = order.some((n) => (groups.get(n) ?? []).some((s) => !s.sure))
  return { text: `${text}（画面の中で数えた）`, kinds, unsure }
}
