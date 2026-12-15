/**
 * 像集合の重なりの回数の文（文書 13 docs/plan-relations.md の MP0・2.5・D9）。
 * 計算エンジンは数だけ返す（MeshResult.multiplicity の 9 個）。文は画面側で組み立てる（dimensionText.ts と同じ形）。
 *
 * 像の面積・重なりを数えた面積は、画素で数えた近似なので「≈」と 3 桁で出す。
 * 重なりを数えた面積は、パラメータで積分した面積 ∬|J| du dv と同じもの（#129）。
 */
import type { MultiplicityOptions } from './types'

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
