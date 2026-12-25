// 式の一覧の並べ替え（#271）: 式 1 本・フォルダごと（中身をまとめて）を動かす。画面に依らない純粋な関数だけを置く。
//
// 並びの決まり: 同じフォルダの式はいつも続けて並ぶ（フォルダの見出しは、そのフォルダの最初の式の前に出る）。フォルダの入れ子は無い。
// ドラッグは、始めたときの並びから「動かすもの（式 1 本・フォルダの中身全部）を抜いた残り」`rest` を作り、
// 残りの中のどこに入れるか（0〜rest.length）で毎回並べ直す（途中で通ったフォルダに入った・出たが残らない。元の位置へ戻せば元どおり）

/** 並べ替える行（式）。folder はフォルダの番号（無ければフォルダの外） */
export interface Movable {
  folder?: number
}

/** フォルダ fid の式の範囲 [start, end)（無ければ null） */
export function folderSpan<T extends Movable>(list: readonly T[], fid: number): [number, number] | null {
  const start = list.findIndex((it) => it.folder === fid)
  if (start < 0) return null
  let end = start
  while (end < list.length && list[end].folder === fid) end++
  return [start, end]
}

/**
 * 式を、残りの並び rest の位置 p に入れたときの並びと、式のフォルダ。
 * フォルダ: 元のフォルダの式の隣にいる間は元のフォルダのまま。前後の式が同じフォルダなら、その間に入るとそのフォルダに入る。
 * それ以外はフォルダの外（今までのドラッグと同じ決まり）
 */
export function placeItem<T extends Movable>(rest: readonly T[], item: T, p: number, folder: number | undefined): { list: T[]; folder: number | undefined } {
  p = Math.max(0, Math.min(rest.length, p))
  const prev = rest[p - 1]?.folder
  const next = rest[p]?.folder
  const keep = folder !== undefined && (prev === folder || next === folder)
  return { list: [...rest.slice(0, p), item, ...rest.slice(p)], folder: keep ? folder : prev !== undefined && prev === next ? prev : undefined }
}

/**
 * フォルダの中身 block を、残りの並び rest の位置 p に入れた並び。p がほかのフォルダの中なら、そのフォルダの前か後ろの近いほうへ寄せる
 * （フォルダの入れ子は作らない）
 */
export function placeBlock<T extends Movable>(rest: readonly T[], block: readonly T[], p: number): T[] {
  p = Math.max(0, Math.min(rest.length, p))
  const g = rest[p - 1]?.folder
  if (g !== undefined && rest[p]?.folder === g) {
    const [s, e] = folderSpan(rest, g)!
    p = p - s <= e - p ? s : e
  }
  return [...rest.slice(0, p), ...block, ...rest.slice(p)]
}

/** 一覧の 1 行の位置（画面の縦の座標）と、その行の前・後ろに入れるときの残りの並びの位置 */
export interface DropRow {
  top: number
  bottom: number
  before: number
  after: number
}

/**
 * ドラッグ中に入れる位置（残りの並びの位置）。rows は動かすもの以外の行（上から順）、`top`・`bottom` は指に付いて動く
 * 動かすものの上端・下端、`now` は今の上端（画面に出ている位置）。
 * 上へ動かしたら、上端が真ん中より上になった最初の行の前。下へ動かしたら、下端が真ん中より下になった最後の行の後ろ
 */
export function dropPosition(rows: readonly DropRow[], top: number, bottom: number, now: number, restLength: number): number {
  if (top <= now) {
    const r = rows.find((r) => (r.top + r.bottom) / 2 > top)
    return r ? r.before : restLength
  }
  const r = rows.findLast((r) => (r.top + r.bottom) / 2 < bottom)
  return r ? r.after : 0
}

/**
 * キーボード・メニューの「上へ」「下へ」（Alt+↑↓）: 式を一覧の見た目で 1 つ上・下へ。
 * フォルダの端から外へ出るときは、まずフォルダから出る（位置はそのまま）。外の式が開いたフォルダの端に着いたら、そのフォルダに入る。
 * 折りたたんだフォルダは中身ごと飛び越える。動かせなければ null。式の folder を書き換える
 */
export function stepItem<T extends Movable>(list: readonly T[], item: T, dir: -1 | 1, collapsed: (fid: number) => boolean): T[] | null {
  const k = list.indexOf(item)
  if (k < 0) return null
  const out = [...list]
  const swap = (j: number) => {
    out.splice(k, 1)
    out.splice(j, 0, item)
  }
  if (item.folder !== undefined) {
    const n = list[k + dir]
    if (n && n.folder === item.folder) swap(k + dir)
    else item.folder = undefined // フォルダの端: フォルダから出る（見出しの上・最後の式の下）
    return out
  }
  const n = list[k + dir]
  if (!n) return null
  if (n.folder === undefined) {
    swap(k + dir)
    return out
  }
  if (!collapsed(n.folder)) {
    item.folder = n.folder // 開いたフォルダの端に入る（位置はそのまま）
    return out
  }
  const [s, e] = folderSpan(list, n.folder)!
  // 折りたたんだフォルダは中身ごと飛び越える
  if (dir < 0) swap(s)
  else swap(e - 1)
  return out
}

/** フォルダごと 1 つ上・下へ（隣がフォルダなら、そのフォルダを中身ごと飛び越える）。動かせなければ null */
export function stepFolder<T extends Movable>(list: readonly T[], fid: number, dir: -1 | 1): T[] | null {
  const span = folderSpan(list, fid)
  if (!span) return null
  const [s, e] = span
  const block = list.slice(s, e)
  const rest = [...list.slice(0, s), ...list.slice(e)]
  const n = dir < 0 ? list[s - 1] : list[e]
  if (!n) return null
  // 残りの並びでの隣の行（またはフォルダ）の前・後ろ
  const j = dir < 0 ? s - 1 : s
  if (n.folder === undefined) return placeBlock(rest, block, dir < 0 ? j : j + 1)
  const [gs, ge] = folderSpan(rest, n.folder)!
  return placeBlock(rest, block, dir < 0 ? gs : ge)
}

/** 押したまま指が震えただけのときは動かさない幅（px） */
export const DRAG_SLOP = 6

/** 並べ替える前の並びの覚え（式の番号と、入っていたフォルダ） */
export type Order = readonly { id: number; folder?: number }[]

export const orderOf = (list: readonly (Movable & { id: number })[]): Order => list.map((it) => ({ id: it.id, folder: it.folder }))

/** 並びとフォルダが同じか（途中で動かして元へ戻したドラッグは、覚えない） */
export const sameOrder = (a: Order, b: Order): boolean => a.length === b.length && a.every((x, k) => x.id === b[k].id && x.folder === b[k].folder)

/**
 * 並べ替えを取り消した並び（「移動を戻す」）。覚えた後で消えた式は飛ばし、足した式は、今その前にある式の後ろに置く。
 * `exists` は今あるフォルダか（消えたフォルダへは戻さない）。式の folder を書き換える
 */
export function restoreOrder<T extends Movable & { id: number }>(list: readonly T[], before: Order, exists: (fid: number) => boolean): T[] {
  const out: T[] = []
  for (const b of before) {
    const it = list.find((x) => x.id === b.id)
    if (!it) continue
    it.folder = b.folder !== undefined && exists(b.folder) ? b.folder : undefined
    out.push(it)
  }
  list.forEach((it, k) => {
    if (!out.includes(it)) out.splice(k === 0 ? 0 : out.indexOf(list[k - 1]) + 1, 0, it)
  })
  return out
}
