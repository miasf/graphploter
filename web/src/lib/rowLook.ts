// 式の下のボタン・欄で出した見た目の保存（1 つの仕組み）。どの見た目も、下の表に 1 行足すだけで、
// 再読込・共有リンク・サンプル・グラフの一覧・「元に戻す」に乗る（保存データの items[k].looks。古い保存データには無い）。
//
// - `field` のある見た目は PlotItem の同じ名前の項目（計算・図を動かす側が前から使っている）。無いものは PlotItem.looks に入れ、
//   欄（Svelte の部品）は rowLooks.svelte.ts の keptLook で読み書きする
// - `step` が真なら、変えただけで「元に戻す」の 1 段になる。偽（開いている・今のコマだけ）は、行ごと消した・戻したときに一緒に戻る
// 画面・Svelte に依存しない関数だけを置く（rowLook.test.ts）

import type { PlotItem } from './types'

export type LookValue = number | string | boolean
export type RowLooks = Record<string, LookValue>

interface Look {
  /** 使える値か（共有リンクは外から来る） */
  ok: (v: unknown) => boolean
  field?: 'integralLift' | 'integralUnroll' | 'integralFlatten' | 'integralSurface' | 'integralStorySpeed' | 'accumAt' | 'viewFrame' | 'convexWitness'
  step?: boolean
  /** 何も選んでいないときの値（同じなら保存しない） */
  usual?: LookValue
}

const real = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v)
const share = (v: unknown) => real(v) && v >= 0 && v <= 1
const plus = (v: unknown) => real(v) && v > 0
const count = (v: unknown) => real(v) && Number.isInteger(v) && v >= 0
const flag = (v: unknown) => typeof v === 'boolean'
const one = (...names: string[]) => (v: unknown) => typeof v === 'string' && names.includes(v)

export const ROW_LOOKS: Record<string, Look> = {
  // 積分の図: 持ち上げ・幕を広げる・曲面を平らに・被積分関数の曲面の濃さ・通して再生の速さ・累積関数の x₀
  lift: { field: 'integralLift', ok: share, step: true, usual: 1 },
  unroll: { field: 'integralUnroll', ok: share, step: true, usual: 0 },
  // 0 でも残す（一度動かした図は、色の種類の既定が変わる。曲面の行は、濃さ 0 で待っている）
  flatten: { field: 'integralFlatten', ok: share, step: true },
  surface: { field: 'integralSurface', ok: share, step: true },
  storySpeed: { field: 'integralStorySpeed', ok: (v) => v === 0.5 || v === 2, step: true },
  upperEnd: { field: 'accumAt', ok: real, step: true },
  // 式の下の ▶ で選んだコマ
  frame: { field: 'viewFrame', ok: count },
  // 「凸でない ✗」を押して出した反例の弦
  chord: { field: 'convexWitness', ok: (v) => v === true, step: true },
  // ε–δ・ε–N 論法を試す欄
  'lesson.open': { ok: flag, usual: false },
  'lesson.eps': { ok: plus, step: true, usual: 0.1 },
  'lesson.delta': { ok: plus, step: true, usual: 0.5 },
  'lesson.index': { ok: count, step: true, usual: 10 },
  'lesson.value': { ok: real, step: true },
  // 多変数の極限: 極座標の図・調べた経路の一覧
  'multi.radial': { ok: flag, usual: false },
  'multi.paths': { ok: flag, usual: false },
  // 項の表の頁・値の桁
  'table.page': { ok: count, usual: 0 },
  digits: { ok: (v) => v === 1 || v === 2, usual: 0 },
  'exact.digits': { ok: (v) => v === 1 || v === 2, usual: 0 },
  // 論理式・順序回路・多出力の「詳しく」
  'exact.more': { ok: flag, usual: false },
  'logic.tab': { ok: one('forms', 'props', 'kmap', 'circuit', 'table'), usual: 'forms' },
  'logic.kind': { ok: one('and-or', 'or-and', 'nand', 'nor'), usual: 'and-or' },
  'logic.circuit': { ok: flag },
  'logic.zeros': { ok: flag, usual: false },
  'fsm.tab': { ok: one('table', 'diagram', 'design'), usual: 'table' },
  'fsm.minimized': { ok: flag, usual: true },
  'fsm.flipflop': { ok: (v) => typeof v === 'string' && /^[A-Z]{1,3}$/.test(v), usual: 'D' },
  'fsm.gray': { ok: flag, usual: false },
  'outputs.circuit': { ok: flag, usual: true },
  // 行基本変形の、場合の一覧を全部出す
  'elimination.all': { ok: flag, usual: false },
}

type Looked = Pick<PlotItem, 'looks' | NonNullable<Look['field']>>

/** 保存する分（既定のまま・使えない値は残さない。何も無ければ undefined） */
export function savedLooks(item: Looked): RowLooks | undefined {
  const out: RowLooks = {}
  for (const [key, look] of Object.entries(ROW_LOOKS)) {
    const v = look.field ? item[look.field] : item.looks?.[key]
    if (v !== undefined && v !== look.usual && look.ok(v)) out[key] = v
  }
  return Object.keys(out).length > 0 ? out : undefined
}

/** 保存したもの → PlotItem の項目（全部の項目を返す: 無いものは undefined で、前の値を消す） */
export function restoredLooks(v: unknown): Looked {
  const from = v && typeof v === 'object' && !Array.isArray(v) ? (v as Record<string, unknown>) : {}
  const out: Record<string, unknown> = {}
  const looks: RowLooks = {}
  for (const [key, look] of Object.entries(ROW_LOOKS)) {
    const x = Object.hasOwn(from, key) && look.ok(from[key]) ? (from[key] as LookValue) : undefined
    if (look.field) out[look.field] = x
    else if (x !== undefined) looks[key] = x
  }
  return { ...out, looks: Object.keys(looks).length > 0 ? looks : undefined } as Looked
}

/** 変えただけで「元に戻す」の 1 段になるか */
export const lookIsStep = (key: string) => ROW_LOOKS[key]?.step === true

/** 積分の図を作り直す・動かす見た目（「元に戻す」で変わったら、図へ渡し直す） */
export const INTEGRAL_LOOKS: readonly string[] = ['lift', 'unroll', 'flatten', 'surface', 'upperEnd']

/** ▶ で動いている見た目の鍵（App.svelte の playingLift の名前 → looks の鍵） */
export const PLAYED_LOOKS: Record<string, string> = { integral: 'lift', unroll: 'unroll', flatten: 'flatten' }

// ---- 「定義を開く」の「元に戻す」 ----

/** 保存する形: 押す前と後の式・足した行の式・注（行の番号は保存で変わるので、式で持つ） */
export interface SavedDefinition { before: string; after: string; rows: string[]; note: string }

/** 開いた後の式は、今の行の式で持つ（入力欄が書き方だけを整えていても、開き直した後で見分けられるように） */
export function savedDefinition({ definition: d, latex }: Pick<PlotItem, 'definition' | 'latex'>): SavedDefinition | undefined {
  return d && 'before' in d ? { before: d.before, after: latex, rows: d.rows.map((r) => r.latex), note: d.note } : undefined
}

/**
 * 保存した形 → 今の行の番号で。足した行は、この行より下の、同じ式の行を上から 1 つずつ取る（書き換えた・消した行は、元に戻すときに消さない。
 * 押した直後の決まりと同じ）
 */
export function restoredDefinition(v: unknown, row: { id: number; latex: string }, rows: readonly { id: number; latex: string }[]): PlotItem['definition'] {
  const d = v as SavedDefinition | undefined
  if (!d || typeof d !== 'object' || ![d.before, d.after, d.note].every((t) => typeof t === 'string') || !Array.isArray(d.rows) || !d.rows.every((t) => typeof t === 'string')) return undefined
  if (d.after !== row.latex) return undefined
  const below = rows.slice(rows.findIndex((r) => r.id === row.id) + 1)
  const used = new Set<number>()
  const found = d.rows.flatMap((latex) => {
    const hit = below.find((r) => r.latex === latex && !used.has(r.id))
    if (!hit) return []
    used.add(hit.id)
    return [{ id: hit.id, latex: hit.latex }]
  })
  return { before: d.before, after: d.after, rows: found, note: d.note }
}
