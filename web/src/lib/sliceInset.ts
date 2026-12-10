// どこの断面かの小さな 3D の図（文書 10 の SL7・D7 の b）。2D で断面を見ているとき、画面の右下に、設定の箱・3 本の軸と名前・今の平面の半透明の面・
// 面の縁の線・式の粗い形を、斜め上から見た決まった視点で小さく描く。本体の scene とは別の小さな scene とカメラを持ち、
// Viewer が本体を描き終えた後に setViewport・setScissor で隅だけに描く（半透明の重ね方 SurfaceTransparency は 3D だけで、2D の描画の後ろに置くので割り込まない）。
//
// 座標は設定の（横, 奥, 縦）の座標（巡回させない。2D の平面 p は「設定の座標 p = c」の面）。箱は長い辺を 2 にそろえ、短い辺は長い辺の 1/4 より短くしない
// （z の範囲だけ狭い箱で、図が平たい板にならないように。0 章の計画との違い）。
// three.js を使わない部分（insetScale・toInset・planeCorners・insetSize）は sliceInset.test.ts で確かめる

import * as THREE from 'three'
import type { Domain, MeshData, PlotRequest } from './types'
import { PLOT_NO_REFINE } from './types.ts'
import { layerAt, SURFACE_LAYER_SIDE } from './surfaceShape.ts'

/** 図の大きさ（CSS px）。狭い画面では小さく（SL7 の 1） */
export const INSET_SIZE = 160
export const INSET_SIZE_NARROW = 110
/** 画面の右下の端からの間（CSS px） */
export const INSET_MARGIN = 8
/** 3D の最初の視点の向き（見る点からカメラへ。Viewer の resetCamera と同じ） */
export const HOME_VIEW_DIRECTION: readonly [number, number, number] = [1.1, -1.5, 0.9]
/** 箱の短い辺の、長い辺に対する最小の割合 */
export const INSET_MIN_RATIO = 0.25
/** 粗い形の不透明度（SL7 の 2） */
export const INSET_SHAPE_OPACITY = 0.5
/** 粗い形の細かさ（陽関数・陰関数。SL7 の 2） */
export const INSET_RESOLUTION = 40
export const INSET_IMPLICIT_RESOLUTION = 24
/** この時間（ms）を超えた式は、次から図に入れない（箱と面だけ。SL7 の 2） */
export const INSET_SHAPE_BUDGET_MS = 30
/** 軸の色（Viewer の 3D の軸と同じ） */
export const AXIS_COLORS: readonly [number, number, number] = [0xd9534f, 0x4caf50, 0x3f7fd9]

/** 座標面の曲面の色（SL13） */
export const SURFACE_COLOR = 0x7b5cc4

export type InsetPlane = 0 | 1 | 2
type V3 = [number, number, number]

/** 図の大きさ（CSS px） */
export function insetSize(narrow: boolean): number {
  return narrow ? INSET_SIZE_NARROW : INSET_SIZE
}

const sides = (d: Domain): [[number, number], [number, number], [number, number]] => [
  [d.xmin, d.xmax],
  [d.ymin, d.ymax],
  [d.zmin, d.zmax],
]

/**
 * 設定の座標 → 図の座標の倍率（座標ごと）。長い辺を 2 にし、短い辺は長い辺の INSET_MIN_RATIO 倍より短くしない。
 * 長さが 0・無限・NaN の辺は、長い辺と同じ扱い（図が潰れないように）
 */
export function insetScale(d: Domain): V3 {
  const len = sides(d).map(([a, b]) => b - a)
  const ok = len.map((l) => Number.isFinite(l) && l > 0)
  const longest = Math.max(...len.filter((_, k) => ok[k]), 0)
  if (!(longest > 0)) return [1, 1, 1]
  return len.map((l, k) => (ok[k] ? (2 * Math.max(l, longest * INSET_MIN_RATIO)) / longest / l : 2 / longest)) as V3
}

/** 設定の座標の点 p の、図の座標（箱の中心が原点） */
export function toInset(d: Domain, p: readonly number[]): V3 {
  const s = insetScale(d)
  return sides(d).map(([a, b], k) => (p[k] - (a + b) / 2) * s[k]) as V3
}

/** 図の箱の半分の大きさ（図の座標） */
export function insetHalf(d: Domain): V3 {
  const s = insetScale(d)
  return sides(d).map(([a, b], k) => (Number.isFinite(b - a) && b > a ? ((b - a) / 2) * s[k] : 1)) as V3
}

/**
 * 平面 plane（設定の座標 plane = pos の面）を設定の箱で切った長方形の 4 つの角（設定の座標。まわる順）。
 * 面の中の 2 つの座標は、plane の次の 2 つ（2.4 の巡回と同じ: 2 なら (x, y)、0 なら (y, z)、1 なら (z, x)）
 */
export function planeCorners(d: Domain, plane: InsetPlane, pos: number): [V3, V3, V3, V3] {
  const s = sides(d)
  const u = ((plane + 1) % 3) as InsetPlane
  const v = ((plane + 2) % 3) as InsetPlane
  const at = (a: number, b: number): V3 => {
    const p: V3 = [0, 0, 0]
    p[plane] = pos
    p[u] = a
    p[v] = b
    return p
  }
  const [u0, u1] = s[u]
  const [v0, v1] = s[v]
  return [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)]
}

/**
 * 粗い形の依頼の式の番号（計算担当が式ごとに覚える形を、2D の本体の依頼と取り違えないよう、別の番号にする。担当の Worker は同じ）
 */
export const INSET_ID_BASE = 2 ** 30

/**
 * 粗い形の依頼（SL7 の 2）: 2D の本体の依頼 base から、3D・設定の箱・巡回させない軸・粗い細かさ・細かくしない印にした依頼を作る。
 * 位置・画面の範囲・2D の矢印の格子・止める箱・3D の切り口は入れない（位置では頼み直さない）。perspective は 4 次元の遠近法の距離（設定の箱で決めたもの）
 */
export function insetRequest(base: PlotRequest, box: Domain, axes: readonly [number, number, number], perspective: number): PlotRequest {
  const { field: _f, strip: _s, poiOnly: _p, sliceArea: _a, flatPos: _c, home: _h, flow: _w, ...rest } = base
  return {
    ...rest,
    itemId: INSET_ID_BASE + (base.itemId % INSET_ID_BASE),
    domain: { ...box },
    resolution: INSET_RESOLUTION,
    implicitResolution: INSET_IMPLICIT_RESOLUTION,
    space: { ...base.space, axes: [axes[0], axes[1], axes[2]], perspective },
    arrows: base.arrows ? { ...base.arrows, view: undefined } : undefined,
    cut: null,
    flat: false,
    flatSlice: false,
    flags: PLOT_NO_REFINE,
    inset: true,
  }
}

/**
 * 粗い形の鍵（SL5 の 2 と同じ考え: 式・定義・パラメータ・設定の箱・表示する軸・隠れた座標の値・回転）。依頼の番号のほかは全部入れる
 * （insetRequest が位置・画面の範囲を抜いてあるので、断面を動かしても・画面を動かしても変わらない）
 */
export function insetKey(req: PlotRequest): string {
  const { requestId: _r, ...rest } = req
  return JSON.stringify(rest)
}

/** 縦・横の 4 隅から決まる、平面の向きと位置の行列（単位の正方形 [-0.5, 0.5]² を、図の座標の長方形へ） */
function planeMatrix(d: Domain, plane: InsetPlane, pos: number, out: THREE.Matrix4): THREE.Matrix4 {
  const [a, b, c, e] = planeCorners(d, plane, pos).map((p) => toInset(d, p))
  // 列: u の向き × 幅、v の向き × 高さ、法線（長さ 1）、中心（向かい合う角の中点）
  const n: V3 = [0, 0, 0]
  n[plane] = 1
  const col = (k: number) => [b[k] - a[k], e[k] - a[k], n[k], (a[k] + c[k]) / 2]
  const [r0, r1, r2] = [col(0), col(1), col(2)]
  return out.set(r0[0], r0[1], r0[2], r0[3], r1[0], r1[1], r1[2], r1[3], r2[0], r2[1], r2[2], r2[3], 0, 0, 0, 1)
}

/** 図の文字（軸の名前）。2 倍の細かさの canvas に描き、カメラに向けて描く */
function makeText(text: string, color: string, halo: string): { sprite: THREE.Sprite; w: number; h: number } | null {
  if (typeof document === 'undefined') return null
  const font = "italic 600 13px 'Times New Roman', serif"
  const dpr = 2
  const canvas = document.createElement('canvas')
  const ctx = canvas.getContext('2d')
  if (!ctx) return null
  ctx.font = font
  const w = Math.ceil(ctx.measureText(text).width) + 6
  const h = 18
  canvas.width = w * dpr
  canvas.height = h * dpr
  ctx.scale(dpr, dpr)
  ctx.font = font
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  ctx.strokeStyle = halo
  ctx.lineWidth = 3
  ctx.lineJoin = 'round'
  ctx.strokeText(text, w / 2, h / 2)
  ctx.fillStyle = color
  ctx.fillText(text, w / 2, h / 2)
  const tex = new THREE.CanvasTexture(canvas)
  tex.colorSpace = THREE.SRGBColorSpace
  const sprite = new THREE.Sprite(new THREE.SpriteMaterial({ map: tex, depthTest: false, depthWrite: false }))
  sprite.renderOrder = 10
  return { sprite, w, h }
}

export type InsetTheme = { background: number; box: number; text: string }

/**
 * 隅の小さな 3D の図。setBox で箱・軸・名前を作り、setPlane は面の行列だけを変える（毎コマ呼んでよい）。
 * render は Viewer が本体を描いた後に呼ぶ（描画の状態は元に戻す）
 */
export class SliceInset {
  readonly scene = new THREE.Scene()
  readonly camera = new THREE.PerspectiveCamera(28, 1, 0.1, 100)
  /** 箱・軸（setBox で作り直す） */
  private frame = new THREE.Group()
  /** 粗い形を置く入れ物（設定の座標 → 図の座標の倍率と位置を持つ） */
  private content = new THREE.Group()
  private shapes = new Map<number, THREE.Mesh>()
  /** 粗い形を箱で切る 6 枚の平面（図の座標。setBox で位置だけ変える） */
  private clip = Array.from({ length: 6 }, () => new THREE.Plane())
  readonly plane: THREE.Mesh
  readonly edge: THREE.LineLoop
  private planeMat: THREE.MeshBasicMaterial
  private edgeMat: THREE.LineBasicMaterial
  private labels: { sprite: THREE.Sprite; w: number; h: number; at: THREE.Vector3 }[] = []
  private box: Domain | null = null
  private names: [string, string, string] = ['x', 'y', 'z']
  private theme: InsetTheme = { background: 0xf7f7f4, box: 0x9a9aa2, text: '#1f1f24' }
  private planeIndex: InsetPlane = 2
  private pos = 0
  /** 斜めの断面（文書 10 の SL10）の面: 設定の箱を面で切った多角形（設定の座標）。null なら平面の長方形 */
  private poly: V3[] | null = null
  private quadGeo: THREE.BufferGeometry
  private loopGeo: THREE.BufferGeometry
  /** 多角形の面と縁（6 角まで。使わない頂点は描かない） */
  private polyGeo: THREE.BufferGeometry
  private polyLoopGeo: THREE.BufferGeometry
  private lastSize = 0
  private readonly tmp = { vp: new THREE.Vector4(), sc: new THREE.Vector4(), color: new THREE.Color() }
  /**
   * 座標系の座標面（文書 10 の SL13・D25）: 17 枚 × 33 × 33 点の面（設定の座標）と、その c の範囲。面と縁の線は、今の c の両隣の枚を
   * 補間して毎コマ頂点を書き換える（content の中。箱で切る）。null なら平面
   */
  private surf: { layers: Float32Array; lo: number; hi: number; mesh: THREE.Mesh; loop: THREE.LineLoop; buf: Float32Array } | null = null

  constructor() {
    this.scene.add(new THREE.HemisphereLight(0xffffff, 0x8888aa, 1.6))
    const sun = new THREE.DirectionalLight(0xffffff, 1.6)
    sun.position.set(HOME_VIEW_DIRECTION[0], HOME_VIEW_DIRECTION[1], HOME_VIEW_DIRECTION[2] + 1)
    this.scene.add(sun, this.frame, this.content)
    const quad = new THREE.BufferGeometry()
    quad.setAttribute('position', new THREE.Float32BufferAttribute([-0.5, -0.5, 0, 0.5, -0.5, 0, 0.5, 0.5, 0, -0.5, 0.5, 0], 3))
    quad.setIndex([0, 1, 2, 0, 2, 3])
    this.quadGeo = quad
    this.polyGeo = new THREE.BufferGeometry()
    this.polyGeo.setAttribute('position', new THREE.Float32BufferAttribute(new Float32Array(18), 3))
    this.polyGeo.setIndex([0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 5])
    this.polyLoopGeo = new THREE.BufferGeometry()
    this.polyLoopGeo.setAttribute('position', new THREE.Float32BufferAttribute(new Float32Array(18), 3))
    this.planeMat = new THREE.MeshBasicMaterial({ color: AXIS_COLORS[2], transparent: true, opacity: 0.3, side: THREE.DoubleSide, depthWrite: false })
    this.plane = new THREE.Mesh(quad, this.planeMat)
    this.plane.matrixAutoUpdate = false
    this.plane.renderOrder = 2
    const loop = new THREE.BufferGeometry()
    loop.setAttribute('position', new THREE.Float32BufferAttribute([-0.5, -0.5, 0, 0.5, -0.5, 0, 0.5, 0.5, 0, -0.5, 0.5, 0], 3))
    this.loopGeo = loop
    this.edgeMat = new THREE.LineBasicMaterial({ color: AXIS_COLORS[2] })
    this.edge = new THREE.LineLoop(loop, this.edgeMat)
    this.edge.matrixAutoUpdate = false
    this.edge.renderOrder = 3
    this.scene.add(this.plane, this.edge)
    const [dx, dy, dz] = HOME_VIEW_DIRECTION
    this.camera.up.set(0, 0, 1)
    this.camera.position.set(dx, dy, dz)
    this.camera.lookAt(0, 0, 0)
  }

  /** 色（明るい・暗い背景）。文字は作り直す */
  setTheme(t: InsetTheme) {
    this.theme = { ...t }
    if (this.box) this.setBox(this.box, this.names)
  }

  /** 設定の箱と座標の名前（横, 奥, 縦）。変わったときだけ呼ぶ（枠・軸・名前を作り直す） */
  setBox(box: Domain, names: [string, string, string]) {
    this.box = { ...box }
    this.names = [...names]
    this.clearFrame()
    const d = this.box
    const h = insetHalf(d)
    const s = insetScale(d)
    this.content.scale.set(s[0], s[1], s[2])
    this.content.position.set(-((d.xmin + d.xmax) / 2) * s[0], -((d.ymin + d.ymax) / 2) * s[1], -((d.zmin + d.zmax) / 2) * s[2])
    // 粗い形は箱で切る（3D の表示と同じ）。少しだけ外に置く（ちょうど端にある平らな面が消えないように）
    const e = 1 + 1e-4
    for (let k = 0; k < 3; k++) {
      const n = new THREE.Vector3()
      n.setComponent(k, 1)
      this.clip[2 * k].set(n, h[k] * e)
      this.clip[2 * k + 1].set(n.clone().negate(), h[k] * e)
    }
    // 箱の 12 本の辺
    const pts: number[] = []
    const c = (i: number, j: number, k: number) => [(i ? 1 : -1) * h[0], (j ? 1 : -1) * h[1], (k ? 1 : -1) * h[2]]
    for (const [a, b] of [
      [0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7],
    ]) {
      pts.push(...c(a & 1, (a >> 1) & 1, (a >> 2) & 1), ...c(b & 1, (b >> 1) & 1, (b >> 2) & 1))
    }
    const boxGeo = new THREE.BufferGeometry()
    boxGeo.setAttribute('position', new THREE.Float32BufferAttribute(pts, 3))
    this.frame.add(new THREE.LineSegments(boxGeo, new THREE.LineBasicMaterial({ color: this.theme.box })))
    // 3 本の軸（原点を通る。原点が箱の外なら箱の端に寄せる。3D の表示と同じ）と名前
    const o = toInset(d, [
      Math.min(d.xmax, Math.max(d.xmin, 0)),
      Math.min(d.ymax, Math.max(d.ymin, 0)),
      Math.min(d.zmax, Math.max(d.zmin, 0)),
    ])
    const halo = `#${new THREE.Color(this.theme.background).getHexString()}`
    for (let k = 0; k < 3; k++) {
      const a = [...o]
      const b = [...o]
      a[k] = -h[k]
      b[k] = h[k]
      const g = new THREE.BufferGeometry()
      g.setAttribute('position', new THREE.Float32BufferAttribute([...a, ...b], 3))
      const line = new THREE.LineSegments(g, new THREE.LineBasicMaterial({ color: AXIS_COLORS[k] }))
      line.renderOrder = 1
      this.frame.add(line)
      const t = makeText(this.names[k], this.theme.text, halo)
      if (t) {
        const at = new THREE.Vector3(b[0], b[1], b[2])
        at.setComponent(k, h[k] + 0.22)
        t.sprite.position.copy(at)
        this.frame.add(t.sprite)
        this.labels.push({ ...t, at })
      }
    }
    this.lastSize = 0
    // 箱全体（名前の分の余白を足す）が収まる距離
    const r = Math.hypot(h[0] + 0.25, h[1] + 0.25, h[2] + 0.25)
    const dist = r / Math.sin(THREE.MathUtils.degToRad(this.camera.fov / 2)) * 0.98
    const dir = new THREE.Vector3(...HOME_VIEW_DIRECTION).normalize()
    this.camera.position.copy(dir.multiplyScalar(dist))
    this.camera.near = Math.max(0.01, dist - r * 2)
    this.camera.far = dist + r * 2
    this.camera.lookAt(0, 0, 0)
    this.camera.updateProjectionMatrix()
    this.setPlane(this.planeIndex, this.pos, true, this.poly)
  }

  /**
   * 今の平面と位置（面の行列だけを変える。毎コマ呼んでよい）。変わったら true。
   * poly があれば（斜めの断面。SL10）、平面の長方形の代わりに、設定の箱を面で切った多角形（設定の座標）を描く
   */
  setPlane(plane: InsetPlane, pos: number, force = false, poly: V3[] | null = null): boolean {
    // 座標面（SL13）: 平面の代わりに曲面を、位置 c に合わせて補間する
    if (this.surf) {
      if (!force && pos === this.pos) return false
      this.pos = pos
      this.plane.visible = false
      this.edge.visible = false
      this.placeSurface()
      return true
    }
    const samePoly = poly === this.poly || (!!poly && !!this.poly && poly.length === this.poly.length && poly.every((p, k) => p.every((v, j) => v === this.poly![k][j])))
    if (!force && plane === this.planeIndex && pos === this.pos && samePoly) return false
    const colorChanged = plane !== this.planeIndex || force
    this.planeIndex = plane
    this.pos = pos
    this.poly = poly && poly.length >= 3 ? poly.map((p) => [...p] as V3) : null
    if (colorChanged) {
      this.planeMat.color.setHex(AXIS_COLORS[plane])
      this.edgeMat.color.setHex(AXIS_COLORS[plane])
    }
    // 傾けた面が箱に当たらない（SL10）: 面を出さない
    if (!this.box || !Number.isFinite(pos) || (poly !== null && poly.length < 3)) {
      this.plane.visible = false
      this.edge.visible = false
      return true
    }
    this.plane.visible = true
    this.edge.visible = true
    if (this.poly) {
      const box = this.box
      const at = this.poly.map((p) => toInset(box, p))
      const a = this.polyGeo.getAttribute('position') as THREE.BufferAttribute
      const b = this.polyLoopGeo.getAttribute('position') as THREE.BufferAttribute
      for (let k = 0; k < 6; k++) {
        const p = at[Math.min(k, at.length - 1)]
        a.setXYZ(k, p[0], p[1], p[2])
        b.setXYZ(k, p[0], p[1], p[2])
      }
      a.needsUpdate = true
      b.needsUpdate = true
      this.polyGeo.setDrawRange(0, 3 * (at.length - 2))
      this.polyLoopGeo.setDrawRange(0, at.length)
      this.plane.geometry = this.polyGeo
      this.edge.geometry = this.polyLoopGeo
      this.plane.matrix.identity()
      this.edge.matrix.identity()
      this.plane.matrixWorldNeedsUpdate = true
      this.edge.matrixWorldNeedsUpdate = true
      return true
    }
    this.plane.geometry = this.quadGeo
    this.edge.geometry = this.loopGeo
    planeMatrix(this.box, plane, pos, this.plane.matrix)
    this.edge.matrix.copy(this.plane.matrix)
    this.plane.matrixWorldNeedsUpdate = true
    this.edge.matrixWorldNeedsUpdate = true
    return true
  }

  /**
   * 座標面の曲面（SL13・D25）。layers は c ∈ [lo, hi] を 16 等分した 17 枚 × 33 × 33 点 × 3（設定の座標。計算担当の surface_layers_of）。
   * null で平面に戻す。座標系・並び・範囲・パラメータが変わったときだけ呼ぶ（位置は setPlane）
   */
  setSurfaceLayers(layers: Float32Array | null, lo: number, hi: number) {
    if (this.surf) {
      this.content.remove(this.surf.mesh, this.surf.loop)
      this.surf.mesh.geometry.dispose()
      ;(this.surf.mesh.material as THREE.Material).dispose()
      this.surf.loop.geometry.dispose()
      ;(this.surf.loop.material as THREE.Material).dispose()
      this.surf = null
    }
    const n = SURFACE_LAYER_SIDE
    if (!layers || layers.length < 2 * n * n * 3) {
      this.setPlane(this.planeIndex, this.pos, true, this.poly)
      return
    }
    const buf = new Float32Array(n * n * 3)
    const geo = new THREE.BufferGeometry()
    geo.setAttribute('position', new THREE.BufferAttribute(buf, 3))
    const idx: number[] = []
    for (let j = 0; j < n - 1; j++) {
      for (let i = 0; i < n - 1; i++) {
        const a = j * n + i
        idx.push(a, a + 1, a + n + 1, a, a + n + 1, a + n)
      }
    }
    geo.setIndex(idx)
    const mat = new THREE.MeshBasicMaterial({ color: SURFACE_COLOR, transparent: true, opacity: 0.3, side: THREE.DoubleSide, depthWrite: false, clippingPlanes: this.clip })
    const mesh = new THREE.Mesh(geo, mat)
    mesh.frustumCulled = false
    mesh.renderOrder = 2
    // 縁の線: 4 辺をまわる順（横の最小の奥 → 横の最大 → …）
    const ring: number[] = []
    for (let i = 0; i < n - 1; i++) ring.push(i)
    for (let j = 0; j < n - 1; j++) ring.push(j * n + n - 1)
    for (let i = n - 1; i > 0; i--) ring.push((n - 1) * n + i)
    for (let j = n - 1; j > 0; j--) ring.push(j * n)
    const loopGeo = new THREE.BufferGeometry()
    loopGeo.setAttribute('position', new THREE.BufferAttribute(buf, 3))
    loopGeo.setIndex(ring)
    const loop = new THREE.LineLoop(loopGeo, new THREE.LineBasicMaterial({ color: SURFACE_COLOR, clippingPlanes: this.clip }))
    loop.frustumCulled = false
    loop.renderOrder = 3
    this.content.add(mesh, loop)
    this.surf = { layers, lo, hi, mesh, loop, buf }
    this.plane.visible = false
    this.edge.visible = false
    this.placeSurface()
  }

  /** 座標面の曲面の頂点を、今の c で両隣の枚から補間して書き換える */
  private placeSurface() {
    const s = this.surf
    if (!s) return
    layerAt(s.layers, s.lo, s.hi, this.pos, s.buf)
    ;(s.mesh.geometry.getAttribute('position') as THREE.BufferAttribute).needsUpdate = true
    ;(s.loop.geometry.getAttribute('position') as THREE.BufferAttribute).needsUpdate = true
    const ok = Number.isFinite(this.pos)
    s.mesh.visible = ok
    s.loop.visible = ok
  }

  /** 今の曲面の頂点（設定の座標。確かめる用。曲面でなければ null） */
  surfacePoints(): Float32Array | null {
    return this.surf ? this.surf.buf.slice() : null
  }

  /** 今の面の 4 つの角（図の座標。確かめる用） */
  planeWorldCorners(): V3[] {
    this.plane.updateMatrixWorld(true)
    const pos = this.plane.geometry.getAttribute('position')
    const out: V3[] = []
    const count = this.poly ? this.poly.length : pos.count
    for (let i = 0; i < count; i++) {
      const v = new THREE.Vector3().fromBufferAttribute(pos, i).applyMatrix4(this.plane.matrixWorld)
      out.push([v.x, v.y, v.z])
    }
    return out
  }

  /** 式 id の粗い形（設定の座標のメッシュ。null で消す）。色は式の色、不透明度 0.5 */
  setShape(id: number, mesh: MeshData | null, color: string) {
    const old = this.shapes.get(id)
    if (old) {
      this.content.remove(old)
      old.geometry.dispose()
      ;(old.material as THREE.Material).dispose()
      this.shapes.delete(id)
    }
    if (!mesh || mesh.curve || mesh.indices.length === 0) return
    const geo = new THREE.BufferGeometry()
    geo.setAttribute('position', new THREE.BufferAttribute(mesh.positions, 3))
    if (mesh.normals.length === mesh.positions.length) geo.setAttribute('normal', new THREE.BufferAttribute(mesh.normals, 3))
    else geo.computeVertexNormals()
    geo.setIndex(new THREE.BufferAttribute(mesh.indices, 1))
    const mat = new THREE.MeshLambertMaterial({
      color: new THREE.Color(color),
      transparent: true,
      opacity: INSET_SHAPE_OPACITY,
      side: THREE.DoubleSide,
      depthWrite: false,
      clippingPlanes: this.clip,
    })
    const m = new THREE.Mesh(geo, mat)
    const t = mesh.transform
    if (t && t.length === 12) {
      m.matrixAutoUpdate = false
      m.matrix.set(t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8], t[9], t[10], t[11], 0, 0, 0, 1)
    } else if (mesh.origin) {
      // 頂点は基準点からの差（文書 3 の K0。回す前の形（transform）は基準点 0 で作るので、こちらだけ）
      m.position.set(mesh.origin[0], mesh.origin[1], mesh.origin[2])
    }
    this.content.add(m)
    this.shapes.set(id, m)
  }

  /** 粗い形の色だけを変える */
  setShapeColor(id: number, color: string) {
    const m = this.shapes.get(id)
    if (m) (m.material as THREE.MeshLambertMaterial).color.set(color)
  }

  /** 粗い形を持っている式の番号 */
  shapeIds(): number[] {
    return [...this.shapes.keys()]
  }

  /**
   * 画面の (x, y)（左下が原点の CSS px）から size × size の隅に描く。深さ・色を消してから描き、描画の状態（範囲・切り抜き・消す色・自動で消すか・
   * 描いた数の記録）は元に戻す
   */
  render(renderer: THREE.WebGLRenderer, x: number, y: number, size: number) {
    if (size !== this.lastSize) this.placeLabels(size)
    const t = this.tmp
    renderer.getViewport(t.vp)
    renderer.getScissor(t.sc)
    const scissorTest = renderer.getScissorTest()
    const autoClear = renderer.autoClear
    const autoReset = renderer.info.autoReset
    renderer.getClearColor(t.color)
    const alpha = renderer.getClearAlpha()
    try {
      renderer.info.autoReset = false // 本体の三角形の数（frameStats）を、図の分で消さない
      renderer.setRenderTarget(null)
      renderer.setViewport(x, y, size, size)
      renderer.setScissor(x, y, size, size)
      renderer.setScissorTest(true)
      renderer.setClearColor(this.theme.background, 1)
      renderer.clear(true, true, true)
      renderer.autoClear = false
      renderer.render(this.scene, this.camera)
    } finally {
      renderer.autoClear = autoClear
      renderer.info.autoReset = autoReset
      renderer.setClearColor(t.color, alpha)
      renderer.setScissorTest(scissorTest)
      renderer.setScissor(t.sc)
      renderer.setViewport(t.vp)
    }
  }

  /** 名前の文字の大きさ（図の大きさ size px のとき、文字の高さが画素で一定になるように） */
  private placeLabels(size: number) {
    this.lastSize = size
    const dist = this.camera.position.length()
    const unitPx = size / (2 * dist * Math.tan(THREE.MathUtils.degToRad(this.camera.fov / 2)))
    // 小さな図では文字も少し小さく
    const k = size < INSET_SIZE ? 0.85 : 1
    for (const l of this.labels) l.sprite.scale.set((l.w / unitPx) * k, (l.h / unitPx) * k, 1)
  }

  private clearFrame() {
    this.frame.traverse((o) => {
      if (o instanceof THREE.LineSegments) {
        o.geometry.dispose()
        ;(o.material as THREE.Material).dispose()
      } else if (o instanceof THREE.Sprite) {
        o.material.map?.dispose()
        o.material.dispose()
      }
    })
    this.frame.clear()
    this.labels = []
  }

  dispose() {
    this.setSurfaceLayers(null, 0, 1)
    this.clearFrame()
    for (const id of [...this.shapes.keys()]) this.setShape(id, null, '#000')
    this.plane.geometry.dispose()
    this.planeMat.dispose()
    this.edge.geometry.dispose()
    this.edgeMat.dispose()
  }
}
