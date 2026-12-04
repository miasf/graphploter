// 軌跡の行の残像（文書 6 の L2）: スライダー（軌跡の媒介変数と同じ名前）を動かしたときの今の点を、点の列として残す。
// 古いものほど薄く描く（Viewer.ts が段ごとに不透明度の違う点の集まりにする）。three.js を使わない（テストする）

/** 残しておく点の数の上限（▶ は 4 秒で 1 周。60 コマ / 秒でも 2 周分） */
export const PARAM_TRAIL_MAX = 480
/** 薄さの段の数 */
export const PARAM_TRAIL_BANDS = 4
/** 一番古い段と一番新しい段の不透明度 */
const OPACITY = [0.18, 0.7] as const

export interface ParamTrail {
  /** 表示中の座標を変える設定（回転・表示する軸）。変わったら初めから */
  key: string
  /** 点（表示中の座標。3 つずつ、古い順） */
  points: number[]
  /** 点ごとの媒介変数の値 */
  values: number[]
}

/**
 * 今の点 now = [x, y, z, 媒介変数の値]（計算エンジンの locus_now）を足す。
 * key が前と違えば初めから。直前と同じ媒介変数の値（ほかのスライダーだけが動いた）なら足さない。
 * 上限を超えたら古いものから捨てる。added は足したか
 */
export function addTrailPoint(trail: ParamTrail | undefined, now: readonly number[], key: string): { trail: ParamTrail; added: boolean } {
  const t = trail && trail.key === key ? trail : { key, points: [], values: [] }
  if (now.length < 4 || !now.slice(0, 3).every(Number.isFinite)) return { trail: t, added: false }
  const value = now[3]
  if (t.values.length > 0 && t.values[t.values.length - 1] === value) return { trail: t, added: false }
  t.points.push(now[0], now[1], now[2])
  t.values.push(value)
  const over = t.values.length - PARAM_TRAIL_MAX
  if (over > 0) {
    t.values.splice(0, over)
    t.points.splice(0, 3 * over)
  }
  return { trail: t, added: true }
}

/**
 * 点を古い順に bands 個の段に分ける（段 0 が一番古い）。段ごとの点の位置と不透明度（新しい段ほど濃い）。
 * 点の少ない段は空にしない（点が bands 個より少なければ、段の数を減らす）
 */
export function trailBands(trail: ParamTrail, bands = PARAM_TRAIL_BANDS): { positions: Float32Array; opacity: number }[] {
  const n = trail.values.length
  const k = Math.min(bands, n)
  const out: { positions: Float32Array; opacity: number }[] = []
  for (let b = 0; b < k; b++) {
    const from = Math.floor((b * n) / k)
    const to = Math.floor(((b + 1) * n) / k)
    const opacity = k === 1 ? OPACITY[1] : OPACITY[0] + ((OPACITY[1] - OPACITY[0]) * b) / (k - 1)
    out.push({ positions: new Float32Array(trail.points.slice(3 * from, 3 * to)), opacity })
  }
  return out
}
