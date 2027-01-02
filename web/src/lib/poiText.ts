// 注目する点の札の文と、「グラフを押したら値を出す」の設定（文書 15 の PI2）、交点の相手の行の選び方と付けたしの読み方（PI4）。
// 断面の札の座標と、位置を動かした後に札を出し直す点の選び方（PI6）。
// three.js も Svelte も読まない純粋な関数だけ（poiText.test.ts で試す）

import { uncycle, type FlatPlane } from './flatSlice.ts'

/**
 * 種類の番号 → 名前（文書 15 の 2.6。計算エンジンの last_poi の 4 つ目と同じ番号）。
 * `{h}`・`{v}`・`{r}` は表示中の横・縦・動径の座標の名前に置き換える（D16）。0〜5 は前からの番号
 */
export const POI_KIND_NAMES: readonly string[] = [
  '極大', // 0
  '極小', // 1
  '鞍点', // 2
  '零点', // 3
  '{v} 切片', // 4
  '停留点', // 5
  '{h} 切片', // 6
  '{h} の極大', // 7
  '{h} の極小', // 8
  '{v} の極大', // 9
  '{v} の極小', // 10
  '{r} の極大', // 11
  '{r} の極小', // 12
  '交点', // 13
  '端点', // 14
  '角', // 15
  '自分と交わる点', // 16
  '孤立した点', // 17
]

/**
 * 計算エンジンの last_poi の 1 点の長さ（文書 15 の 2.7・PI3）: [x, y, z, 種類, 塗り(1 = ●, 0 = ○), 相手の行の id（無ければ −1)]。
 * 同じ場所に種類がいくつもある点は、種類ごとに同じ座標で並ぶ
 */
export const POI_STRIDE = 6

/** 選んだ行の注目する点を上限（画面の中で 100 個。D13）で切ったときの、札の注意 */
export const POI_CUT_NOTE = '多すぎるので途中まで（画面の中心に近い 100 個）'

/** 交点の種類の番号 */
export const POI_CROSS = 13

/** 場所の種類（札で先に並べる。角・端点・交点・自分と交わる点・孤立した点の順。2.6） */
const PLACE_KINDS = [15, 14, 13, 16, 17]

/** 座標の名前（表示中の名前。prettyName を通したもの）。r が無ければ 'r' */
export interface PoiNames {
  h: string
  v: string
  r?: string
}

/** 種類の名前（座標の名前を入れた後）。知らない番号は空 */
export function poiKindName(kind: number, names: PoiNames): string {
  const t = POI_KIND_NAMES[kind] ?? ''
  return t.replace('{h}', names.h).replace('{v}', names.v).replace('{r}', names.r ?? 'r')
}

/** 札の 1 行目の種類の並び: 場所の種類を先に、残りは番号の順。同じ種類は 1 つ */
export function orderKinds(kinds: readonly number[]): number[] {
  const uniq = [...new Set(kinds)]
  const place = PLACE_KINDS.filter((k) => uniq.includes(k))
  const rest = uniq.filter((k) => !PLACE_KINDS.includes(k)).sort((a, b) => a - b)
  return [...place, ...rest]
}

/**
 * 札の文（2.6・D15）。1 行目に種類（「・」でつなぐ。○ の点は後に「（含まない）」）、2 行目に座標、3 行目から注意（z の値・重なり・上限など）。
 * 種類が無い（曲線・曲面の上の点）なら、座標から始める。`crossWith` は交点の相手の式の番号（式の欄の左の数）で、
 * 交点の名前を「交点（式 3）」「交点（式 2・式 3）」にする（PI4）
 */
export function poiLabel(kinds: readonly number[], filled: boolean, coords: string, notes: readonly string[], names: PoiNames, crossWith: readonly number[] = []): string {
  const head = orderKinds(kinds)
    .map((k) => (k === POI_CROSS && crossWith.length > 0 ? `交点（${crossWith.map((n) => `式 ${n}`).join('・')}）` : poiKindName(k, names)))
    .filter((s) => s !== '')
    .join('・')
  const lines = head === '' ? [] : [head + (filled ? '' : '（含まない）')]
  return [...lines, coords, ...notes].join('\n')
}

/** 重なりの上を押した札の注意（PI4・D14） */
export function overlapNote(n: number): string {
  return `式 ${n} と重なっている`
}

/** 相手ごとの付けたし（計算エンジンの last_poi_info の相手の欄） */
export interface PoiPartnerInfo {
  id: number
  /** 画面の中の交点を上限で切った */
  cut: boolean
  /** 0: 重ならない、1: 一部が重なる、2: 全体が重なる（D14） */
  overlap: 0 | 1 | 2
}

/** last_poi_info の形 [自分の点を上限で切った(0/1), 相手の数 m, (相手の id, 切った(0/1), 重なり) × m] を読む（2.7） */
export function readPoiInfo(info: ArrayLike<number>): { cut: boolean; partners: PoiPartnerInfo[] } {
  const m = Math.max(0, Math.floor(info[1] ?? 0))
  const partners: PoiPartnerInfo[] = []
  for (let j = 0; j < m && 2 + 3 * j + 2 < info.length; j++) {
    const o = info[2 + 3 * j + 2]
    partners.push({ id: info[2 + 3 * j], cut: info[2 + 3 * j + 1] === 1, overlap: o === 2 ? 2 : o === 1 ? 1 : 0 })
  }
  return { cut: info[0] === 1 || partners.some((p) => p.cut), partners }
}

/**
 * 交点の相手にする行の種類か（D12。式の欄の下の説明の先頭の種類で見る）。点の行・連立の点・2D の塗り分け・ベクトル場・画像の層・
 * 写像の行・パラメータなどは相手にしない（計算エンジンも曲線の行だけを相手にするが、重い行を読ませないために画面でも先に外す）。
 * 範囲つきの行（「（不等式で切り取り）」）は範囲の中の交点、2D の不等式の領域は境界の線との交点の相手にする（PI5。縦の座標を使う領域の投影は外す）
 */
export function partnerKind(info: string | undefined): boolean {
  const kind = (info ?? '').split(' · ')[0].trim()
  if (kind === '') return false
  if (/^(パラメータ|ベクトル|常微分|数列|極限|等角写像|連立方程式|範囲で重ねた|3 変数|複素数)/.test(kind)) return false
  if (/(の値で塗り分け|の値の|塗らない|体積のある|面積のある|恒等式)/.test(kind)) return false
  if (kind.startsWith('不等式の領域')) return kind === '不等式の領域（2D）'
  return /^(陰関数|媒介変数表示の曲線|\S+ = f\()/.test(kind)
}

/**
 * 同じ平面か（D12: 表示中の軸（断面の平面の巡回の後）・回転・断面（表示していない座標）の値・投影か切り口かが同じ）。描く依頼の space などの一部。
 * 切り口の位置 c は比べない（PI6）: 計算エンジンは相手の行の式も選んだ行の頼みの c で読むので、位置を動かした後に描き直していない
 * 相手の行（縦の座標を使わない行）の依頼の c が古くても、同じ断面の相手になる
 */
export interface PlaneKey {
  space: { dims: number; axes: readonly number[]; rotation: readonly number[]; center: readonly number[]; slice: readonly number[] }
  flatSlice: boolean
  flatPos?: number
}
export function samePlane(a: PlaneKey, b: PlaneKey): boolean {
  const key = (p: PlaneKey) => JSON.stringify([p.space.dims, p.space.axes, p.space.rotation, p.space.center, p.space.slice, p.flatSlice])
  return key(a) === key(b)
}

/**
 * 2D の札の座標の文（D5・D24。数は pickNum）。`pos` が null なら画面の（横, 縦）の 2 つ。数なら、縦の座標（画面に垂直な座標）に pos を入れ、
 * 断面の平面 `plane` の巡回を戻して (x, y, z) の順の 3 つ（xy なら (h, v, pos)、yz なら (pos, h, v)、zx なら (v, pos, h)）。
 * `spans` は（横, 縦, 垂直な座標）の幅（0 にする小さな数の幅）
 */
export function flatCoords(h: number, v: number, pos: number | null, plane: FlatPlane, spans: readonly [number, number, number]): string {
  const nums = [pickNum(h, spans[0]), pickNum(v, spans[1])]
  if (pos === null) return `(${nums.join(', ')})`
  return `(${uncycle([nums[0], nums[1], pickNum(pos, spans[2])], plane).join(', ')})`
}

/**
 * 注目する点の並び `poi`（1 点 POI_STRIDE 個。同じ場所の種類は別々に並ぶ）のうち、場所ごとの種類の集まりが `kinds` と同じで、
 * (x, y) に一番近い点の番号（並びの何点目か。無ければ null）。断面の位置を動かして隠した札を、止まった後の同じ種類の点に出し直す（PI6）
 */
export function nearestSameKinds(poi: ArrayLike<number>, kinds: readonly number[], x: number, y: number): number | null {
  const want = JSON.stringify([...new Set(kinds)].sort((a, b) => a - b))
  const n = Math.floor(poi.length / POI_STRIDE)
  let best: { i: number; d: number } | null = null
  for (let i = 0; i < n; i++) {
    const [px, py] = [poi[POI_STRIDE * i], poi[POI_STRIDE * i + 1]]
    const tol = 1e-9 * (1 + Math.abs(px) + Math.abs(py))
    const here: number[] = []
    for (let j = 0; j < n; j++) {
      if (Math.abs(poi[POI_STRIDE * j] - px) + Math.abs(poi[POI_STRIDE * j + 1] - py) <= tol) here.push(poi[POI_STRIDE * j + 3])
    }
    if (JSON.stringify([...new Set(here)].sort((a, b) => a - b)) !== want) continue
    const d = Math.hypot(px - x, py - y)
    if (!best || d < best.d) best = { i, d }
  }
  return best ? best.i : null
}

/**
 * 札に出す数（有効 6 桁。幅 span の 1e-9 より小さい数は 0。負の符号は −）。2D の幅は画面 V の幅（2.6）。
 * 拡大していて、6 桁では隣の点と見分けられないとき（幅 0.001 の画面の 1000.0005）は、幅の 1/10 万まで出す
 */
export function pickNum(v: number, span: number): string {
  const size = Math.abs(v)
  const width = span > 0 && Number.isFinite(span) ? span : 1
  if (size < 1e-9 * width) return '0'
  const digits = Math.min(15, Math.max(6, Math.ceil(Math.log10(size / width)) + 5))
  return Number(v.toPrecision(digits)).toString().replace(/-/g, '−')
}

// ---- 設定（D3・D19）----

/** 前の 1 つの設定のキー（'1' = 入, '0' = 切）。読んだら新しい 2 つのキーに移して消す */
export const PICK_KEY_OLD = 'graphploter.pickValues'
export const PICK_KEY_2D = 'graphploter.pick2d'
export const PICK_KEY_3D = 'graphploter.pick3d'

export interface PickSetting {
  pick2d: boolean
  pick3d: boolean
  /** 古いキーを読んだ（新しいキーに書いて、古いキーを消す） */
  migrate: boolean
}

/**
 * 保存した値から設定を読む。新しいキーがあればそれ（2D の既定は入・3D の既定は切）。
 * 新しいキーが無く古いキーがあれば、'1' なら 2D・3D とも入、'0' なら 2D は入・3D は切（D19。2D の新しい既定を全員に届ける）
 */
export function readPickSetting(get: (key: string) => string | null): PickSetting {
  const old = get(PICK_KEY_OLD)
  const n2 = get(PICK_KEY_2D)
  const n3 = get(PICK_KEY_3D)
  if (n2 !== null || n3 !== null) return { pick2d: n2 !== '0', pick3d: n3 === '1', migrate: old !== null }
  if (old !== null) return { pick2d: true, pick3d: old === '1', migrate: true }
  return { pick2d: true, pick3d: false, migrate: false }
}

/** 保存の場所（localStorage と同じ形の一部） */
export interface PickStore {
  getItem(key: string): string | null
  setItem(key: string, value: string): void
  removeItem(key: string): void
}

/** 設定を読み、古いキーなら新しい 2 つのキーに書いて古いキーを消す（保存できない環境では読むだけ） */
export function loadPickSetting(store: PickStore): { pick2d: boolean; pick3d: boolean } {
  const s = readPickSetting((k) => store.getItem(k))
  if (s.migrate) {
    try {
      store.setItem(PICK_KEY_2D, s.pick2d ? '1' : '0')
      store.setItem(PICK_KEY_3D, s.pick3d ? '1' : '0')
      store.removeItem(PICK_KEY_OLD)
    } catch {
      // 書けなくても、読んだ値で動く
    }
  }
  return { pick2d: s.pick2d, pick3d: s.pick3d }
}
