// 2 つの見方を並べて比べる（右上の ▾ の［見方を比べる］）の、画面に依らない中身: 右の窓に出す見方の選び・保存する形・右の窓の変換。
// 窓の分け方は comparePane.ts、描くのは Viewer.ts、操作の欄は CompareBar.svelte。
// 左の窓はいつも今の見方。右の窓は、左の見方の 1 か所だけを替えたもの。だから 3D の視点・スライダー・選んだ点は、替えた所のほかは同じになる

import { depthAxis, isMany, wideAxes } from './manyAxes.ts'
import { projectNd, type NdLens } from './ndFrame.ts'
import { savedTurn, type Turn } from './ndTourSave.ts'
import { observedAxes, type NdView } from './ndView.ts'
import type { CompareFrom } from './comparePane.ts'
import type { Space } from './types.ts'

/**
 * flat: 遠近感を全部外す（もう外していれば、付ける）・look: 隠れた座標の透視だけを外す（座標を保つ見方なら、付ける）・
 * before: 前の回転・swap: 2 本の軸を入れ替える・saved: 覚えた向き・top / front / side: 上・正面・横から
 */
export type CompareWith = 'flat' | 'look' | 'before' | 'swap' | 'saved' | CompareFrom
export interface CompareView {
  v: 1
  with: CompareWith
  /** 1 枚の図を仕切りで分ける（無ければ 2 枚に並べる） */
  wipe?: true
  /** 仕切りの場所（0〜1。無ければ真ん中） */
  at?: number
  /** 入れ替える 2 つの座標 */
  swap?: [number, number]
  /** before・saved: 右の窓の世界の回転と視点 */
  turn?: Turn
  eye?: Record<string, number>
  /** saved: 覚えた名前 */
  name?: string
}

const isObject = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null
const WITHS: readonly CompareWith[] = ['flat', 'look', 'before', 'swap', 'saved', 'top', 'front', 'side']
const axis = (v: unknown): v is number => typeof v === 'number' && Number.isInteger(v) && v >= 0 && v < 100

/** 保存データ・共有リンクから。読めなければ undefined（比べない） */
export function savedCompare(raw: unknown): CompareView | undefined {
  if (!isObject(raw) || raw.v !== 1 || !WITHS.includes(raw.with as CompareWith)) return undefined
  const turn = savedTurn(raw.turn)
  const eye = Object.fromEntries(Object.entries(isObject(raw.eye) ? raw.eye : {}).filter((e): e is [string, number] => /^\d$/.test(e[0]) && typeof e[1] === 'number' && Number.isFinite(e[1]) && e[1] !== 0))
  const s = raw.swap
  return {
    v: 1,
    with: raw.with as CompareWith,
    ...(raw.wipe === true ? { wipe: true as const } : {}),
    ...(typeof raw.at === 'number' && raw.at >= 0 && raw.at <= 1 ? { at: raw.at } : {}),
    ...(Array.isArray(s) && s.length === 2 && axis(s[0]) && axis(s[1]) && s[0] !== s[1] ? { swap: [s[0], s[1]] as [number, number] } : {}),
    ...(Object.keys(turn).length > 0 ? { turn } : {}),
    ...(Object.keys(eye).length > 0 ? { eye } : {}),
    ...(typeof raw.name === 'string' ? { name: raw.name } : {}),
  }
}

/** 今の見方で、右の窓に出せるもの。選びがこの中に無ければ（4D の選びのまま 3D に戻した）、「遠近感なし」として見せる */
export function shownWith(c: CompareView, view: NdView | undefined): CompareWith {
  const only4 = c.with === 'look' || c.with === 'before' || c.with === 'swap' || c.with === 'saved'
  return only4 && !view ? 'flat' : c.with
}

/** 入れ替える 2 本の軸（選んだものが見ている空間に無ければ、画面の横と奥行き） */
export function swapPair(c: CompareView, space: Pick<Space, 'axes'>, view: NdView): [number, number] {
  const ok = (k: number) => k < view.n || (!isMany(view) && space.axes.includes(k))
  if (c.swap && ok(c.swap[0]) && ok(c.swap[1])) return c.swap
  return isMany(view) ? [wideAxes(space, view)[0], depthAxis(space, view)] : [space.axes[0], observedAxes(space, view.n, view.depth)[3]]
}

/** 右の窓の、4 次元以上の見方（変換の元。軸の入れ替えは swapped で） */
export function rightView(c: CompareView, view: NdView, measured: boolean): { view: NdView; look: NdView['look'] } {
  const { turn: _t, eye: _e, ...rest } = view
  const own = measured ? 'keep' : view.look
  const w = shownWith(c, view)
  if (w === 'before' || w === 'saved') return { view: { ...rest, ...(c.turn ? { turn: c.turn } : {}), ...(w === 'before' && c.eye ? { eye: c.eye } : {}) }, look: own }
  if (w === 'look') return { view, look: own === 'keep' ? 'lens' : 'keep' }
  if (w === 'flat') return { view, look: measured ? view.look : 'keep' }
  return { view, look: own }
}

/** 右の窓の、画面の遠近感の強さ（0〜1）。strength は設定の強さ（0〜1） */
export function rightPerspective(c: CompareView, view: NdView | undefined, measured: boolean, strength: number): number {
  const own = measured ? 0 : strength
  if (shownWith(c, view) !== 'flat') return own
  // 左がもう平行投影（強さ 0）なら、右に標準の遠近感を付ける。4 次元以上の透視だけを使っているときは、それを外すほう
  if (own > 0 || (!measured && view?.look === 'lens')) return 0
  return strength > 0 ? strength : 0.41
}

/** 座標 i と j を入れ替えた変換: 点の i 番目を j 番目の、j 番目を i 番目の座標の向きに置く（W P。P は 2 つの座標の入れ替え） */
export function swapped(l: NdLens, i: number, j: number): NdLens {
  const flip = <T>(a: readonly T[]): T[] => {
    const out = [...a]
    if (Math.max(i, j) < a.length) [out[i], out[j]] = [a[j], a[i]]
    return out
  }
  return { ...l, world: l.world.map((r) => flip(r)), ...(l.at ? { at: flip(l.at) } : {}) }
}

/** 右の窓の視点の向き */
export const rightFrom = (c: CompareView): CompareFrom | undefined => (c.with === 'top' || c.with === 'front' || c.with === 'side' ? c.with : undefined)

/** 元の点（座標は番号の順。足りない分は 0）の像。視点の後ろの点は抜く */
export function images(l: NdLens, points: readonly (readonly number[])[]): [number, number, number][] {
  return points.flatMap((p) => {
    const at = projectNd(l, l.world.map((_, k) => p[k] ?? 0))
    return at ? [at] : []
  })
}

/**
 * 「前の回転」: 1 回の操作（つまみを押してから離すまで・ボタン 1 回）の前の姿勢。
 * 操作の区切りは時計で決めず、押した・キーを打ったとき（next）で決める
 */
export class PoseMemory {
  private open = true
  before: { turn?: Turn; eye?: Record<string, number> } = {}
  /** 次の操作が始まる */
  next() {
    this.open = true
  }
  /** 姿勢が変わる直前に呼ぶ。新しい操作の初めての変化なら、前の姿勢を覚えて true */
  note(now: { turn?: Turn; eye?: Record<string, number> }): boolean {
    if (!this.open) return false
    this.open = false
    this.before = { ...(now.turn ? { turn: { ...now.turn } } : {}), ...(now.eye ? { eye: { ...now.eye } } : {}) }
    return true
  }
}
