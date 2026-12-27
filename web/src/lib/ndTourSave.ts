// 世界の向きの巡回（ndTour.ts）の、保存する分: 名前を付けた向きと、巡りの続き。
// 見方（ndView.ts の NdView）に入るので、保存・共有リンク・元に戻すは見方と一緒に動く

/** 世界の回転。座標の組 '0.3' → 度（NdView の turn と同じ） */
export type Turn = Record<string, number>
/** axes: 軸を順に入れ替える・seed: 種による巡り */
export type TourKind = 'axes' | 'seed'

export interface NamedTurn {
  name: string
  /** 覚えたときに見ていた次元 */
  n: number
  turn: Turn
}
export interface TourState {
  kind: TourKind
  seed: number
  /** 区間の番号（at 番目の向き → at + 1 番目の向き。始めの向きへ向かっている間は −1）と、その中の進み 0〜1 */
  at: number
  t: number
  /** 動かし始める前の世界の回転（［元の画面に戻す］で、この角そのものに戻す） */
  home: Turn
}

const isObject = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null
const whole = (v: unknown, d: number) => (typeof v === 'number' && Number.isInteger(v) && v >= 0 && v <= 1e6 ? v : d)

export function savedTurn(raw: unknown): Turn {
  return Object.fromEntries(Object.entries(isObject(raw) ? raw : {}).filter((e): e is [string, number] => /^\d\.\d$/.test(e[0]) && typeof e[1] === 'number' && Number.isFinite(e[1]) && e[1] !== 0))
}
export function savedTurns(raw: unknown): NamedTurn[] | undefined {
  const out = (Array.isArray(raw) ? raw : []).flatMap((r): NamedTurn[] => {
    if (!isObject(r) || typeof r.name !== 'string' || typeof r.n !== 'number' || !Number.isInteger(r.n) || r.n < 4 || r.n > 10) return []
    return [{ name: r.name, n: r.n, turn: savedTurn(r.turn) }]
  })
  return out.length > 0 ? out : undefined
}
export function savedTour(raw: unknown): TourState | undefined {
  if (!isObject(raw) || (raw.kind !== 'axes' && raw.kind !== 'seed')) return undefined
  const t = raw.t
  return { kind: raw.kind, seed: whole(raw.seed, 1), at: raw.at === -1 ? -1 : whole(raw.at, 0), t: typeof t === 'number' && t >= 0 && t <= 1 ? t : 0, home: savedTurn(raw.home) }
}
/** 見方に書く分（無いものは書かない） */
export function savedTourParts(raw: object): { turns?: NamedTurn[]; tour?: TourState } {
  const r = raw as Record<string, unknown>
  const [turns, tour] = [savedTurns(r.turns), savedTour(r.tour)]
  return { ...(turns ? { turns } : {}), ...(tour ? { tour } : {}) }
}
