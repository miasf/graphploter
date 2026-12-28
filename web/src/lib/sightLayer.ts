// 値の格子の図（Viewer.ts の volume）に、奥行きをまとめる見せ方（sightMaterial.ts）と、押した視線の途中の 3 枚の断面を付ける。
// Viewer.ts からは、材質を替える所・色の範囲を知らせる所・押した所を調べる所で呼ぶだけ
import * as THREE from 'three'
import { COLORMAP_INDEX, type ValueColormap } from './valueColor.ts'
import { RAMP } from './valueRamp.ts'
import { sortedValues, type VolumeUniforms } from './volumeMaterial.ts'
import { createSolidMaterial, placeSheets } from './solidMaterial.ts'
import { createSightMaterial, maskTexture, setMode, sightUniforms, type SightUniforms } from './sightMaterial.ts'
import { filmRanges, sightOf, type P3, type SightMode } from './sight.ts'
import type { MeshData, PlotStyle } from './types.ts'
import type { DrawnScale } from './valueScale.ts'

type Grid = NonNullable<MeshData['volume']>

const films = new WeakMap<VolumeUniforms, { u: SightUniforms; mode: SightMode; scale: DrawnScale; mask: object | null }>()
const ranges = new WeakMap<object, ReturnType<typeof filmRanges> & { whole: boolean; coarse: boolean }>()

/** 格子の点の値を読む口（不等式の領域の霧では、中で 1・外で 0） */
function reader(mesh: Grid, region: boolean): (i: number) => number {
  const { values } = mesh
  if (region) return (i) => (values[i] <= 0 ? 1 : 0)
  if (values instanceof Uint16Array) return (i) => THREE.DataUtils.fromHalfFloat(values[4 * i]) * (mesh.unit ?? 1)
  return (i) => values[i]
}

/** 表示範囲の形の縁までの距離（行ごと。App が頼んで渡す） */
export interface Mask { data: Float32Array; n: number }

/**
 * まとめる見せ方を選んだ行なら、材質の値を今の設定にして true。選んでいない・使えない（値が複素数の）行は false で、何も作らない。
 * lo・hi は表示範囲の箱。hold はスライダーを動かしている間: 色の範囲を広げるだけにする（コマごとに変えると、同じ値の色が飛び移ってちらつく）
 */
export function filmStyle(u: VolumeUniforms, mesh: Grid, style: PlotStyle, lo: THREE.Vector3, hi: THREE.Vector3, mask: Mask | null, hold = false): boolean {
  const mode = sightOf(style.view)
  // 4 次元以上の見方で写した格子は、画面の視線と格子の中の長さが合わないので使わない
  if (!mode || mesh.place || u.uComplex.value > 0.5) {
    dropFilm(u)
    return false
  }
  const region = u.uRegion.value > 0.5
  // 色の範囲（計算エンジンが、極でない山は頂上まで入れて決める）が格子の値を全部含むなら、極は無い
  const all = region ? null : sortedValues(mesh)
  const whole = !!all && all.length > 0 && u.uRange.value.x <= all[0] + 1e-6 * Math.abs(all[0]) && u.uRange.value.y >= all[all.length - 1] * (1 - 1e-6 * Math.sign(all[all.length - 1]))
  let got = ranges.get(mesh.values)
  if (!got || got.whole !== whole || (got.coarse && !hold)) ranges.set(mesh.values, (got = { ...filmRanges(reader(mesh, region), mesh.n, u.uBoxMin.value.toArray(), u.uBoxMax.value.toArray(), whole, hold), whole, coarse: hold }))
  const own = style.paintRange
  let range: [number, number] = mode === 'depth' ? [0, lo.distanceTo(hi)] : mode === 'max' && own && own[1] > own[0] ? [own[0], own[1]] : got[mode]
  const last = films.get(u)
  if (hold && last && last.mode === mode && !(mode === 'max' && own)) range = [Math.min(range[0], last.scale.range[0]), Math.max(range[1], last.scale.range[1])]
  const chosen = style.hidden?.mode === 'field' ? undefined : style.hidden?.colormap
  const map: ValueColormap = mode !== 'depth' && range[0] < 0 && range[1] > 0 ? 'signed' : (chosen ?? 'viridis')
  const film = last ?? { u: sightUniforms(u, lo.clone(), hi.clone()), mode, scale: { range, map }, mask: null }
  films.set(u, film)
  film.mode = mode
  film.scale = { range, map, ...(style.valueColors ? { colors: style.valueColors } : {}) }
  setMode(film.u, mode)
  film.u.uFilm.value.set(...range)
  film.u.uTop.value = Math.max(...got[mode === 'sum' ? 'sum' : 'max'].map(Math.abs))
  film.u.uFilmMap.value = style.valueColors ? RAMP : COLORMAP_INDEX[map]
  if (film.mask !== (mask?.data ?? null)) {
    film.u.uMask.value?.dispose()
    film.u.uMask.value = mask && maskTexture(mask.data, mask.n)
    film.u.uMasked.value = mask ? 1 : 0
    film.mask = mask?.data ?? null
  }
  return true
}
export const filmMaterial = (u: VolumeUniforms): THREE.ShaderMaterial => createSightMaterial(films.get(u)!.u)
/** まとめる見せ方の、色の範囲と色（式の下の色の帯）。選んでいなければ null */
export const filmScale = (u: VolumeUniforms): DrawnScale | null => films.get(u)?.scale ?? null
export function dropFilm(u: VolumeUniforms) {
  films.get(u)?.u.uMask.value?.dispose()
  films.delete(u)
}

/**
 * 点 at を通る 3 枚の断面（本体の値の図に重ねる）。色は図と同じ値の色。合計・深さの図では、帯の色と混ざらないように、ほとんど透明な面に等値線だけを引く。
 * 一番大きい値の図では、その図と同じ範囲の色。
 * geometry・onBeforeRender は、値の図の箱のものを使う
 */
export function sheetMesh(u: VolumeUniforms, box: THREE.Mesh, at: P3): THREE.Mesh {
  const film = films.get(u)
  const plain = film?.mode === 'sum' || film?.mode === 'depth'
  const own: VolumeUniforms = {
    ...u,
    uOpenAt: { value: new THREE.Vector3() },
    uOpenSide: { value: new THREE.Vector3() },
    uPlanes: { value: 1 },
    uOpacity: { value: 1 },
    ...(plain ? { uRange: { value: new THREE.Vector2(0, 0) }, uColormap: { value: COLORMAP_INDEX.shade }, uBase: { value: new THREE.Color(0.9, 0.9, 0.9) }, uBandStep: { value: 0 } } : film ? { uRange: film.u.uFilm, uColormap: film.u.uFilmMap } : {}),
  }
  placeSheets(own, at)
  const mat = createSolidMaterial(own)
  if (plain) {
    // 面はほとんど透明、等値線（面より暗い所）だけを濃く: 後ろの、まとめた図の色が読める
    mat.fragmentShader = mat.fragmentShader.replace('vec4(c, cover * uOpacity)', 'vec4(c * 0.3, mix(0.08, 0.9, smoothstep(0.16, 0.42, 1.0 - c.r / colormap(0.5, uColormap, uBase).r)))')
    mat.transparent = true
    mat.depthWrite = false
  }
  const mesh = new THREE.Mesh(box.geometry, mat)
  mesh.raycast = () => {}
  mesh.renderOrder = 0
  mesh.onBeforeRender = box.onBeforeRender
  mesh.userData.mode = film?.mode
  mesh.userData.u = own
  return mesh
}
export function moveSheets(mesh: THREE.Mesh, at: P3) {
  if (placeSheets(mesh.userData.u as VolumeUniforms, at)) (mesh.material as THREE.ShaderMaterial).uniformsNeedUpdate = true
}
/** 色の付け方（値の色か、灰色と等値線か）が、今の見せ方と合っているか */
export const sheetFits = (mesh: THREE.Mesh, u: VolumeUniforms) => mesh.userData.mode === films.get(u)?.mode
