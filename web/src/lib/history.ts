// 「元に戻す」「やり直す」の段（App.svelte）。保存する状態（persist.ts の SavedState）を平らな表（道 → JSON の文字）にし、
// 段ごとに、変わった道の前と後の値だけを覚える。何が変わったかを操作ごとに書かないので、設定が増えても覚え落とさない。
// 画面・Svelte に依存しない関数だけを置く（history.test.ts）。

import type { SavedState } from './persist.ts'
import { lookIsStep } from './rowLook.ts'

/** 道（`domain/xmin`・`row/3/color` など）→ 値の JSON */
export type Flat = Record<string, string>

/** 今の状態と、行の番号（並びの順。保存する状態の行は番号を持たない） */
export interface Snap {
  state: SavedState
  ids: number[]
}

/** 番号のついた組の並び（グループ・座標系・フォルダ） */
const LISTS = ['groups', 'coordSystems', 'folders'] as const
/** 中の項目ごとに分けて比べる物（行の札の、開いているかだけの変化などを見分ける） */
const NESTED = new Set(['shadow', 'lines', 'complexRow', 'multiRow', 'looks'])
/** 覚えない項目（グラフの名前・マウスの操作・保存の形の印） */
const SKIP = new Set(['title', 'version', 'rotOwn', 'odeT0', 'controlMode'])

type Obj = Record<string, unknown>

function put(out: Flat, path: string, v: unknown) {
  const text = v === undefined ? undefined : JSON.stringify(v)
  if (text !== undefined) out[path] = text
}

/** 状態 → 平らな表。行の番号で指す項目（写像の行・図を出している積分）は、並びの位置でなく行の番号にする */
export function flatten({ state, ids }: Snap): Flat {
  const out: Flat = {}
  for (const [key, v] of Object.entries(state)) {
    if (SKIP.has(key) || key === 'items' || (LISTS as readonly string[]).includes(key)) continue
    if (key === 'domain' || key === 'space') for (const [k, x] of Object.entries(v as Obj)) put(out, `${key}/${k}`, x)
    else if (key === 'integralsShown') put(out, 'g/integralsShown', (v as number[] | undefined)?.map((k) => ids[k]))
    else put(out, `g/${key}`, v)
  }
  for (const key of LISTS) {
    const list = (state[key] ?? []) as { id: number }[]
    put(out, `${key}#`, list.map((x) => x.id))
    for (const x of list) for (const [k, v] of Object.entries(x)) put(out, `${key}/${x.id}/${k}`, v)
  }
  put(out, 'rows#', ids)
  state.items.forEach((it, n) => {
    for (const [k, v] of Object.entries(it)) {
      if (k === 'mapCoordRow') put(out, `row/${ids[n]}/mapCoord`, v === undefined ? undefined : ids[v as number])
      else if (NESTED.has(k) && v && typeof v === 'object') for (const [j, x] of Object.entries(v)) put(out, `row/${ids[n]}/${k}/${j}`, x)
      else put(out, `row/${ids[n]}/${k}`, v)
    }
  })
  return out
}

const list = (text: string | undefined) => JSON.parse(text ?? '[]') as number[]

/** flatten の逆 */
export function unflatten(flat: Flat): Snap {
  const ids = list(flat['rows#'])
  const state: Obj = { version: 1, rotOwn: true, odeT0: true, domain: {}, space: {} }
  const rows = new Map<string, Obj>(ids.map((id) => [String(id), {}]))
  const lists = new Map<string, Map<string, Obj>>(LISTS.map((key) => [key, new Map(list(flat[`${key}#`]).map((id) => [String(id), {}]))]))
  for (const [path, text] of Object.entries(flat)) {
    const [head, a, b, c] = path.split('/')
    if (a === undefined) continue
    const v = JSON.parse(text) as unknown
    if (head === 'g') state[a] = v
    else if (head === 'domain' || head === 'space') (state[head] as Obj)[a] = v
    else if (head === 'row') {
      const row = rows.get(a)
      if (!row) continue
      if (c === undefined) row[b] = v
      else ((row[b] ??= {}) as Obj)[c] = v
    } else {
      const x = lists.get(head)?.get(a)
      if (x) x[b] = v
    }
  }
  const at = (id: unknown) => ids.indexOf(id as number)
  if (state.integralsShown) state.integralsShown = (state.integralsShown as number[]).map(at).filter((k) => k >= 0)
  for (const row of rows.values()) {
    if (row.mapCoord !== undefined && at(row.mapCoord) >= 0) row.mapCoordRow = at(row.mapCoord)
    delete row.mapCoord
  }
  state.items = [...rows.values()]
  for (const [key, items] of lists) state[key] = [...items.values()]
  return { state: state as unknown as SavedState, ids }
}

/** 1 つの道の、前と後の値（無ければ undefined） */
export interface Patch {
  path: string
  before?: string
  after?: string
}

export interface Step {
  patches: Patch[]
  /** 開いたサンプルの題（サンプルを開いた段） */
  sample?: string
  /** 名前がぶつかって新しいグラフで開いた段: もう片方のグラフの id（patches は空） */
  graph?: string
}

/** 式の下の欄の、1 段にしない見た目（開いているだけ・今のコマ） */
const lookOnly = (path: string) => {
  const key = /^row\/\d+\/looks\/(.+)$/.exec(path)?.[1]
  return key !== undefined && !lookIsStep(key)
}
/** 開いている・畳んでいるだけの項目（値ではないので、それだけでは段にしない。行・フォルダごと消えた・戻ったときは一緒に戻す） */
const openOnly = (path: string) =>
  path === 'g/sliceInset' || /^folders\/\d+\/collapsed$/.test(path) || /^row\/\d+\/(showSequenceTable|shadow\/open|lines\/open|complexRow\/more)$/.test(path) || lookOnly(path)
/** 2D で動かした画面（3D の視点と同じく、それだけでは段にしない） */
const screenPath = (path: string) => path === 'g/view2d' || path === 'g/deep'
/** これが変わると画面が合わせ直される（前の画面も一緒に覚える） */
const movesScreen = (path: string) => /^(domain\/|g\/(flat|flatSlice|aspect2d|log2d)$|space\/(axes|dims|flatPlane|flatCoord|flatCoordState)$)/.test(path)

/** before から after への変化のうち、段として覚えるもの */
export function diff(before: Flat, after: Flat): Patch[] {
  const both = (kind: string, id: string) => [before, after].every((f) => list(f[kind === 'row' ? 'rows#' : `${kind}#`]).includes(Number(id)))
  const all: Patch[] = []
  for (const path of new Set([...Object.keys(before), ...Object.keys(after)])) {
    if (before[path] === after[path]) continue
    if (openOnly(path)) {
      const [kind, id, key] = path.split('/')
      if (key === undefined || both(kind, id)) continue
    }
    all.push({ path, before: before[path], after: after[path] })
  }
  return all.some((p) => movesScreen(p.path)) ? all : all.filter((p) => !screenPath(p.path))
}

/** 続いた 2 つの変化を 1 つに（行って戻った道は消える） */
export function merge(first: Patch[], next: Patch[]): Patch[] {
  const out = new Map(first.map((p) => [p.path, { ...p }]))
  for (const p of next) {
    const old = out.get(p.path)
    if (old) old.after = p.after
    else out.set(p.path, { ...p })
  }
  return [...out.values()].filter((p) => p.before !== p.after)
}

function patched(flat: Flat, patches: Patch[], side: 'before' | 'after'): Flat {
  const out = { ...flat }
  for (const p of patches) {
    const v = p[side]
    if (v === undefined) delete out[p.path]
    else out[p.path] = v
  }
  return out
}

/** 段の大きさ（覚える文字の数） */
const sizeOf = (s: Step) => s.patches.reduce((n, p) => n + p.path.length + (p.before?.length ?? 0) + (p.after?.length ?? 0) + 32, 64)

/** 空の行を 1 つ足しただけの段なら、その行の道の頭（続けて打った式と 1 段にする） */
function blankAdded(s: Step | undefined): string | null {
  const p = s?.patches.find((x) => x.path === 'rows#')
  if (!s || !p) return null
  const before = list(p.before)
  const added = list(p.after).filter((id) => !before.includes(id))
  if (added.length !== 1) return null
  const head = `row/${added[0]}/`
  if (!s.patches.every((x) => x.path === 'rows#' || x.path.startsWith(head))) return null
  const text = (k: string) => String(JSON.parse(s.patches.find((x) => x.path === head + k)?.after ?? '""')).trim()
  return text('latex') === '' && text('note') === '' ? head : null
}

export class History {
  past: Step[] = []
  future: Step[] = []
  /** 最後に数えた状態 */
  base: Flat
  /** 覚える文字の数の上限。超えたら古い段から忘れる（段の数に上限は無い） */
  private limit: number
  /** 直前が「元に戻す」「やり直す」か（後から届いた変化を、前の段に足さない） */
  private travelled = false

  constructor(base: Flat, limit = 4_000_000) {
    this.base = base
    this.limit = limit
  }

  /**
   * 今の状態までの変化を 1 段にする。user が偽（利用者が触っていないのに、計算の結果などで後から変わった）なら、前の段に足す。
   * hold の道（▶ で動いている値）は数えずに残す。段が増えたら true
   */
  commit(now: Flat, opts: { user: boolean; hold?: (path: string) => boolean; sample?: string } = { user: true }): boolean {
    let next = now
    if (opts.hold) {
      next = { ...now }
      for (const path of new Set([...Object.keys(this.base), ...Object.keys(now)])) {
        if (!opts.hold(path)) continue
        if (this.base[path] === undefined) delete next[path]
        else next[path] = this.base[path]
      }
    }
    const patches = diff(this.base, next)
    this.base = next
    if (patches.length === 0) return false
    const last = this.past.at(-1)
    if (last && !last.graph && !this.travelled) {
      const blank = opts.sample === undefined ? blankAdded(last) : null
      if (!opts.user || (blank !== null && patches.every((p) => p.path.startsWith(blank)))) {
        last.patches = merge(last.patches, patches)
        if (last.patches.length === 0) this.past.pop()
        this.trim()
        return false
      }
    }
    if (!opts.user) return false
    this.past.push({ patches, ...(opts.sample === undefined ? {} : { sample: opts.sample }) })
    this.future = []
    this.travelled = false
    this.trim()
    return true
  }

  /** 1 段戻した・進めた状態。段が無ければ null。画面に入れたら settle を呼ぶ */
  travel(dir: 'undo' | 'redo'): { target: Flat; step: Step } | null {
    const [from, to] = dir === 'undo' ? [this.past, this.future] : [this.future, this.past]
    const step = from.pop()
    if (!step) return null
    to.push(step)
    this.travelled = true
    this.base = patched(this.base, step.patches, dir === 'undo' ? 'before' : 'after')
    return { target: this.base, step }
  }

  /** 画面に入れた後の状態（値を入れたときの丸めなどのずれを、次の段にしない） */
  settle(now: Flat) {
    this.base = now
  }

  /** 覚えている文字の数 */
  size(): number {
    return [...this.past, ...this.future].reduce((n, s) => n + sizeOf(s), 0)
  }

  private trim() {
    let n = this.size()
    while (n > this.limit && this.past.length > 1) n -= sizeOf(this.past.shift()!)
  }
}
