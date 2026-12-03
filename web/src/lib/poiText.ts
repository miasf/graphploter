// 注目する点の札の文と、「グラフを押したら値を出す」の設定（文書 15 の PI2）。
// three.js も Svelte も読まない純粋な関数だけ（poiText.test.ts で試す）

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
 * 札の文（2.6・D15）。1 行目に種類（「・」でつなぐ。○ の点は後に「（含まない）」）、2 行目に座標、3 行目から注意（相手の行・z の値など）。
 * 種類が無い（曲線・曲面の上の点）なら、座標から始める
 */
export function poiLabel(kinds: readonly number[], filled: boolean, coords: string, notes: readonly string[], names: PoiNames): string {
  const head = orderKinds(kinds)
    .map((k) => poiKindName(k, names))
    .filter((s) => s !== '')
    .join('・')
  const lines = head === '' ? [] : [head + (filled ? '' : '（含まない）')]
  return [...lines, coords, ...notes].join('\n')
}

/** 札に出す数（有効 6 桁。幅 span の 1e-9 より小さい数は 0。負の符号は −）。2D の幅は画面 V の幅（2.6） */
export function pickNum(v: number, span: number): string {
  if (Math.abs(v) < 1e-9 * Math.max(1, span)) return '0'
  return Number(v.toPrecision(6)).toString().replace('-', '−')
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
