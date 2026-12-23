// 極集合の小窓（文書 30 の DF10）の、絵の部品 → SVG の線の文。画面を使わない計算だけ（テストする）
import { part, type SceneData, type SceneLayer } from './scene.ts'

/** 1 辺 size の正方形の窓に、中心が原点・半分の幅 half の範囲を写す */
export interface DualWindow {
  half: number
  size: number
}

const place = (w: DualWindow, x: number, y: number): [number, number] => [((x / w.half + 1) * w.size) / 2, ((1 - y / w.half) * w.size) / 2]
const text = ([x, y]: [number, number]) => `${x.toFixed(2)} ${y.toFixed(2)}`

/** 線の層（NaN で切れる）を SVG の道に */
export function linePath(scene: SceneData, layer: SceneLayer, w: DualWindow): string {
  const p = part(scene, layer)
  let out = ''
  let fresh = true
  for (let k = 0; k + 2 < p.length; k += 3) {
    if (!Number.isFinite(p[k]) || !Number.isFinite(p[k + 1])) {
      fresh = true
      continue
    }
    out += `${fresh ? 'M' : 'L'}${text(place(w, p[k], p[k + 1]))}`
    fresh = false
  }
  return out
}

/** 原点から扇のように並ぶ三角形の塗りを、外の縁 1 本の閉じた道に（三角形の継ぎ目の線が出ないように） */
export function fanPath(scene: SceneData, layer: SceneLayer, w: DualWindow): string {
  const p = part(scene, layer)
  let out = ''
  for (let k = 0; k + 8 < p.length; k += 9) {
    if ([3, 4, 6, 7].every((j) => Number.isFinite(p[k + j]))) out += `${out ? 'L' : 'M'}${text(place(w, p[k + 3], p[k + 4]))}L${text(place(w, p[k + 6], p[k + 7]))}`
  }
  return out && `${out}Z`
}
