// 回転の再生（▶）の進め方と、2 つの座標平面の同時の回転の速さの比（文書 44 の CN10）。画面に依らない中身。
// 角は度で、−180 以上 180 未満。画面・保存の角は小数第 1 位までなので、再生の間は丸める前の角を別に覚える

/** 再生の速さ（度 / 秒）。比が 1 のとき */
export const PLAY_SPEED = 30

export const wrap = (a: number) => ((((a + 180) % 360) + 360) % 360) - 180
const tenth = (a: number) => Math.round(a * 10) / 10

/** 座標の組 (i, j) の鍵（次元を変えても同じ組を指す） */
export const rateKey = (i: number, j: number) => `${i}.${j}`

/**
 * 1 コマ進めた角の一覧。ks は回している組の番号、rates はその速さの比。pos は丸める前の角（鍵は 名前:番号）。
 * 画面の角が、覚えている角を丸めたものと違えば（つまみで動かした）、画面の角から
 */
export function advance(pos: Map<string, number>, name: string, rotation: readonly number[], ks: readonly number[], rates: readonly number[], dt: number): number[] {
  const out = [...rotation]
  ks.forEach((k, n) => {
    const key = `${name}:${k}`
    const known = pos.get(key)
    const from = known !== undefined && Math.abs(wrap(tenth(known) - rotation[k])) < 0.06 ? known : rotation[k]
    const next = wrap(from + PLAY_SPEED * rates[n] * dt)
    pos.set(key, next)
    out[k] = tenth(next) === 180 ? -180 : tenth(next) || 0
  })
  return out
}

/** 1 つ目の角を from から to へ動かしたときの、2 つ目の角 */
export const partnerAngle = (from: number, to: number, partner: number, ratio: number) => tenth(wrap(partner + ratio * (to - from))) || 0

/** 保存した速さの比（1 でないものだけ） */
export function savedRates(v: unknown): Record<string, number> | undefined {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return undefined
  const out = Object.entries(v).filter(([k, r]) => {
    const m = /^(\d+)\.(\d+)$/.exec(k)
    return m && Number(m[1]) < Number(m[2]) && typeof r === 'number' && Number.isFinite(r)
  })
  return out.length > 0 ? Object.fromEntries(out) : undefined
}

export interface Plane {
  i: number
  j: number
  /** 回転角の並びの中の番号 */
  k: number
}

/** 同時に回す 2 つの面の初めの選び: 今回している面。無ければ、横と隠れた座標 h の面と、座標の重ならない面（4 次元の二重回転） */
export function twinPlanes(planes: readonly Plane[], h: number, rotation: readonly number[], rates: Readonly<Record<string, number>>): [number, number] {
  const moved = planes.filter((p) => rotation[p.k] !== 0)
  const paced = (p: Plane) => (rates[rateKey(p.i, p.j)] !== undefined ? 1 : 0)
  const [a, b] = [...moved].sort((p, q) => paced(p) - paced(q))
  const first = a ?? planes.find((p) => p.i === 0 && p.j === h) ?? planes[0]
  const apart = planes.find((p) => ![p.i, p.j].some((c) => c === first.i || c === first.j))
  return [first.k, (b ?? apart ?? planes.find((p) => p !== first) ?? first).k]
}
