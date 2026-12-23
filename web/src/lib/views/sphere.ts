// 曲面の法線・主方向・平行移動（文書 30 の DF6）の、画面に依らない部分: ⚙ の鍵・出す行の見分け・単位球の小窓に描く順と色・つまんだ点の値。
// 計算は core/src/views/surface_geometry.rs、⚙ は SurfaceGeometrySettings.svelte、小窓は SpherePane.svelte。
import type { PlotItem } from '../types'
import type { SceneData, SceneLayer, SceneWrite } from './scene'
import { part } from './scene.ts'
import { roleColor, type Rgb } from './sceneColors.ts'

/** 3 つの見方の ⚙ の鍵 */
export const NORMALS = 'normals'
export const PRINCIPAL = 'principal'
export const CARRY = 'carry'

type Row = Pick<PlotItem, 'error' | 'param'> & { geodesicVars?: string[] }

/** ⚙ を出す行か: 測地線を引ける面の行（計算エンジンが知らせる。媒介変数の面・陽関数・陰関数） */
export const isSurfaceRow = (item: Row): boolean => !item.error && !item.param && (item.geodesicVars?.length ?? 0) > 0

/** 単位球の小窓を出す行: 「法線の写す先」を入れた、見えている行のいちばん上（絵が届いているもの） */
export function sphereRow(items: readonly PlotItem[]): PlotItem | undefined {
  return items.find((it) => it.visible && !it.error && it.view?.[NORMALS] === true && hasSphere(it.scene))
}

const hasSphere = (s: SceneData | null | undefined): boolean => !!s?.surface && s.surface.fills.length + s.surface.lines.length + s.surface.points.length > 0

/** 小窓の大きさと位置（CSS px。右下から）。`below` は、もう積んである小窓の高さ。収まらなければ左下 */
export function sphereBox(narrow: boolean, below: number, viewH: number): { size: number; left?: number; right?: number; bottom: number } {
  const size = narrow ? 128 : 208
  if (below > 0 && 8 + below + size + 8 > viewH) return { size, left: 8, bottom: 8 }
  return { size, right: 8, bottom: 8 + below }
}

/** 画面の右・上・手前の向き（元の座標で、長さ 1） */
export interface Look {
  right: readonly number[]
  up: readonly number[]
  back: readonly number[]
}

export interface Pen {
  /** 塗りの三角形（画面の座標は、球の中心が 0・半径 1・上が正） */
  fill: (p: readonly number[], color: string, front: boolean) => void
  line: (p: readonly number[], color: string, front: boolean, width: number) => void
  dot: (x: number, y: number, color: string, front: boolean, r: number, label: string) => void
}

const css = (c: Rgb) => `rgb(${c.map((v) => Math.round(v * 255)).join(',')})`

/** 球の絵を、裏側 → 表側の順に描く（`front` が偽の分は、うすく描く） */
export function paintSphere(scene: SceneData, look: Look, row: Rgb, background: Rgb, pen: Pen): void {
  const s = scene.surface
  if (!s) return
  const see = (d: Float32Array, k: number) => {
    const p = [d[3 * k], d[3 * k + 1], d[3 * k + 2]]
    const at = (v: readonly number[]) => v[0] * p[0] + v[1] * p[1] + v[2] * p[2]
    return [at(look.right), at(look.up), at(look.back)]
  }
  const color = (l: SceneLayer) => css(roleColor(l.role, l.tone, row, background))
  for (const front of [false, true]) {
    const side = (z: number) => z >= 0 === front
    for (const l of s.fills) {
      const d = part(scene, l)
      for (let k = 0; k + 2 < d.length / 3; k += 3) {
        const [a, b, c] = [see(d, k), see(d, k + 1), see(d, k + 2)]
        if (side(a[2] + b[2] + c[2])) pen.fill([a[0], a[1], b[0], b[1], c[0], c[1]], color(l), front)
      }
    }
    for (const l of s.lines) {
      const d = part(scene, l)
      const width = l.role === 'aux' || l.role === 'faint' ? 0.6 : 1.8
      let run: number[] = []
      const flush = () => {
        if (run.length > 2) pen.line(run, color(l), front, width)
        run = []
      }
      for (let k = 0; k < d.length / 3; k++) {
        const p = see(d, k)
        if (Number.isFinite(p[0]) && side(p[2])) run.push(p[0], p[1])
        else flush()
      }
      flush()
    }
    for (const l of s.points) {
      const d = part(scene, l)
      const r = l.role === 'faint' ? 0.8 : l.role === 'result' ? 4 : 3
      for (let k = 0; k < d.length / 3; k++) {
        const p = see(d, k)
        if (Number.isFinite(p[0]) && side(p[2])) pen.dot(p[0], p[1], color(l), front, r, l.role === 'main' ? l.name : '')
      }
    }
  }
}

/** 曲がった面の上の点をつまんで、`from` から `to` へ動かしたときの媒介変数の値 */
export function slideValue(w: Extract<NonNullable<SceneWrite>, { slide: string }>, from: readonly number[], to: readonly number[]): number {
  const [lo, hi] = [Math.min(...w.range), Math.max(...w.range)]
  let v = w.value + [0, 1, 2].reduce((s, k) => s + w.slope[k] * (to[k] - from[k]), 0)
  if (!Number.isFinite(v)) return w.value
  // 1 回の動きは範囲の 1/4 まで（特異点の近くで跳ばない）
  const most = (hi - lo) / 4
  v = Math.min(w.value + most, Math.max(w.value - most, v))
  if (w.around && hi > lo) return lo + ((((v - lo) % (hi - lo)) + (hi - lo)) % (hi - lo))
  return Math.min(hi, Math.max(lo, v))
}
