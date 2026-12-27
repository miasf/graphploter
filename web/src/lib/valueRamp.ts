// 値の色の、選んだ配色（用意した配色・自分で作った色の止まり・逆順）。フラクタルの配色（fractalColor.ts の PaletteSpec）と同じものを、
// 値で塗るどの図でも使う。シェーダーは色の対応表の番号 RAMP のとき、256 色の表 uRampTex を読む（valueColor.ts の colormap）
import * as THREE from 'three'
import { linearToSrgb, savedPalette, specColors } from './fractalColor.ts'
import type { PaletteSpec } from './types.ts'

/** 行の値の色（無ければ、その図の今までの配色） */
export interface ValueColors {
  palette: PaletteSpec
  reverse?: boolean
  /** 色の範囲を −q 〜 q にそろえて、0 を真ん中に置く */
  zero?: boolean
}
/** 色の範囲 r を、0 が真ん中に来る範囲に広げる */
export function zeroed(r: readonly [number, number], c: ValueColors | undefined): [number, number] {
  const q = Math.max(Math.abs(r[0]), Math.abs(r[1]))
  return c?.zero && q > 0 ? [-q, q] : [r[0], r[1]]
}
/** 色の対応表の番号（valueColor.ts の COLORMAP_INDEX の次） */
export const RAMP = 7
const SIZE = 256

/** 保存データの値の色。使えなければ undefined */
export function savedColors(v: unknown): ValueColors | undefined {
  if (!v || typeof v !== 'object') return undefined
  const o = v as { palette?: unknown; reverse?: unknown; zero?: unknown }
  const palette = savedPalette(o.palette)
  return palette === undefined ? undefined : { palette, ...(o.reverse === true ? { reverse: true } : {}), ...(o.zero === true ? { zero: true } : {}) }
}

const ramps = new Map<string, { data: Float32Array; tex: THREE.DataTexture }>()
function ramp(c: ValueColors) {
  const key = JSON.stringify([typeof c.palette === 'string' ? c.palette : c.palette.stops, !!c.reverse])
  let r = ramps.get(key)
  if (!r) {
    const list = specColors(c.palette, SIZE)
    if (c.reverse) list.reverse()
    const data = new Float32Array(4 * SIZE)
    list.forEach((rgb, k) => data.set([...rgb, 1], 4 * k))
    const tex = new THREE.DataTexture(data, SIZE, 1, THREE.RGBAFormat, THREE.FloatType)
    tex.minFilter = tex.magFilter = THREE.NearestFilter
    tex.generateMipmaps = false
    tex.needsUpdate = true
    r = { data, tex }
    // 色を動かしている間に増え続けないよう、古いものから捨てる（使っている材質は、次に見た目を入れるときに作り直す）
    if (ramps.size >= 64) {
      const old = ramps.keys().next().value!
      ramps.get(old)!.tex.dispose()
      ramps.delete(old)
    }
    ramps.set(key, r)
  }
  return r
}
/** 配色の表のテクスチャ */
export const rampTexture = (c: ValueColors) => ramp(c).tex
/** t（0〜1）の色（線形）。シェーダーと同じく、表の隣の 2 色をつなぐ */
export function rampColor(c: ValueColors, t: number, out: THREE.Color): THREE.Color {
  const { data } = ramp(c)
  const x = Math.min(1, Math.max(0, t)) * (SIZE - 1)
  const k = Math.min(SIZE - 2, Math.floor(x))
  const f = x - k
  const at = (i: number) => data[4 * k + i] + f * (data[4 * k + 4 + i] - data[4 * k + i])
  return out.setRGB(at(0), at(1), at(2))
}
/** 真ん中が両端より明るいか暗く、両端の明るさが近い（正負を分ける配色）。0 を真ん中に置くのが既定 */
export function isDiverging(c: ValueColors): boolean {
  const col = new THREE.Color()
  const y = (t: number) => { rampColor(c, t, col); return linearToSrgb(0.2126 * col.r + 0.7152 * col.g + 0.0722 * col.b) }
  const [a, m, b] = [y(0), y(0.5), y(1)]
  return Math.abs(a - b) < 0.25 && Math.min(Math.abs(m - a), Math.abs(m - b)) > 0.2
}
