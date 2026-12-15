// 線形写像の行（文書 14 `docs/plan-linear-maps.md` の LX1）の図の層: 部品（格子・単位正方形・単位円・基底）を、
// 鍵の行列 K(s) を掛けた位置で描く。移行 s を変えても計算エンジンに頼まない（update で頂点を作り直すだけ）。
// 色は D12: 格子と単位円は式の色（格子の 2 つ目の族は明るく）、単位正方形は式の色の薄い塗りと縁、基底は決まった色。
// カーソルの下の図形の判定（raycast）には入れない。表示範囲で切る（clippingPlanes）
import * as THREE from 'three'
import { LineMaterial } from 'three/examples/jsm/lines/LineMaterial.js'
import { LineSegments2 } from 'three/examples/jsm/lines/LineSegments2.js'
import { LineSegmentsGeometry } from 'three/examples/jsm/lines/LineSegmentsGeometry.js'
import type { LinearData } from './types'
import { applyKey, BASIS_COLORS, imageColor, KERNEL_COLOR, keyAt, ROLE, ROLE_COLORS, SHAPE, type Keys } from './linearKeys'
import { squareFillColor } from './linearText'

export interface LinearStyle {
  /** 式の色 */
  color: string
  /** 式の線の太さ（画素） */
  lineWidth: number
  /** 画面の背景の色（格子の 2 つ目の族を明るくする先） */
  background: THREE.ColorRepresentation
  visible: boolean
}

type Part = LinearData['parts'][number]

/** 行列で決まる部品の役（鍵だけを替えた間は出さない。setKeys） */
const LOOSE_ROLES = (1 << ROLE.eigen) | (1 << ROLE.singular) | (1 << ROLE.kernel) | (1 << ROLE.image)
type Item = { part: Part; obj: LineSegments2 | THREE.Mesh | THREE.Points; src: Float32Array; out: Float32Array }

/** 点（基底の先）の丸の画像（1 つだけ作って使い回す） */
let dotTexture: THREE.Texture | null = null
function roundDot(): THREE.Texture {
  if (dotTexture) return dotTexture
  const size = 64
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = size
  const ctx = canvas.getContext('2d')!
  ctx.fillStyle = '#ffffff'
  ctx.beginPath()
  ctx.arc(size / 2, size / 2, size / 2 - 1, 0, Math.PI * 2)
  ctx.fill()
  dotTexture = new THREE.CanvasTexture(canvas)
  return dotTexture
}

/** 折れ線（NaN で切る）を線分の 2 点ずつにする */
function stripToSegments(p: Float32Array): Float32Array {
  const out: number[] = []
  const ok = (k: number) => Number.isFinite(p[k]) && Number.isFinite(p[k + 1]) && Number.isFinite(p[k + 2])
  for (let k = 0; k + 5 < p.length; k += 3) {
    if (ok(k) && ok(k + 3)) for (let j = 0; j < 6; j++) out.push(p[k + j])
  }
  return new Float32Array(out)
}

/** 格子の間隔（格子の 1 つ目の族の、隣り合う 2 本の x の差。無ければ 1） */
function gridStep(data: LinearData): number {
  const g = data.parts.find((p) => p.role === ROLE.gridU && p.count >= 4)
  if (!g) return 1
  const d = Math.abs(data.points[3 * (g.start + 2)] - data.points[3 * g.start])
  return d > 0 && Number.isFinite(d) ? d : 1
}

export class LinearLayer {
  readonly group = new THREE.Group()
  private items: Item[] = []
  private hidden = 0
  private style: LinearStyle
  private s = Number.NaN
  /** 動かし方（LX9。⚙「動かし方」。無ければ自動） */
  private path: Keys['path']

  constructor(
    private data: LinearData,
    style: LinearStyle,
    clip: THREE.Plane[],
    resolution: [number, number],
  ) {
    this.style = style
    this.group.raycast = () => {}
    for (const part of data.parts) {
      const src = data.points.subarray(3 * part.start, 3 * (part.start + part.count))
      const out = new Float32Array(src.length)
      let obj: Item['obj']
      if (part.shape === SHAPE.fill) {
        const geo = new THREE.BufferGeometry()
        geo.setAttribute('position', new THREE.BufferAttribute(out, 3))
        const mat = new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.2, depthWrite: false, side: THREE.DoubleSide, clippingPlanes: clip })
        obj = new THREE.Mesh(geo, mat)
        obj.renderOrder = -1 // 線より奥
      } else if (part.shape === SHAPE.tips) {
        const geo = new THREE.BufferGeometry()
        geo.setAttribute('position', new THREE.BufferAttribute(out, 3))
        const mat = new THREE.PointsMaterial({ size: 8, sizeAttenuation: false, map: roundDot(), alphaTest: 0.5, transparent: false, clippingPlanes: clip })
        obj = new THREE.Points(geo, mat)
        obj.renderOrder = 2
      } else {
        const mat = new LineMaterial({ linewidth: 2, clippingPlanes: clip, side: THREE.DoubleSide })
        mat.resolution.set(resolution[0], resolution[1])
        obj = new LineSegments2(new LineSegmentsGeometry(), mat)
        obj.renderOrder = 1
      }
      // 核（LX4）は灰色の破線。破線の長さは格子の間隔に合わせる（表示範囲が変わっても見え方がそろう）
      if (part.role === ROLE.kernel && obj instanceof LineSegments2) {
        const step = gridStep(data)
        obj.material.dashed = true
        obj.material.dashSize = 0.18 * step
        obj.material.gapSize = 0.12 * step
      }
      obj.frustumCulled = false
      obj.raycast = () => {}
      this.group.add(obj)
      this.items.push({ part, obj, src, out })
    }
    this.applyStyle()
  }

  /** 式の色・太さ・表示を変える */
  setStyle(style: LinearStyle) {
    this.style = style
    this.applyStyle()
  }

  /** 出さない役のビット（1 << 役）を変える（計算し直さない） */
  setHidden(bits: number) {
    this.hidden = bits
    this.applyStyle()
  }

  setClipping(planes: THREE.Plane[]) {
    for (const { obj } of this.items) (obj.material as THREE.Material).clippingPlanes = planes
  }

  setResolution(w: number, h: number) {
    for (const { obj } of this.items) if (obj instanceof LineSegments2) obj.material.resolution.set(w, h)
  }

  /**
   * 鍵だけを替える（文書 18 の PP8: 小窓の点を動かしている間、行列の成分のスライダーで計算エンジンに頼まない）。部品は前の行列のときのままなので、
   * 行列で決まる部品（固有ベクトル・特異値の軸・核と像）は、次に計算エンジンの返事で層を作り直すまで出さない（前の行列の線が残らないように）
   */
  setKeys(keys: Keys) {
    this.data = { ...this.data, keys: { ...keys, size: keys.size ?? this.data.keys.size } }
    this.loose = true
    this.applyStyle()
    if (!Number.isNaN(this.s)) this.update(this.s)
  }
  /** 鍵だけを替えた後か（setKeys。行列で決まる部品を出さない） */
  private loose = false

  private applyStyle() {
    const st = this.style
    const base = new THREE.Color(st.color)
    const light = base.clone().lerp(new THREE.Color(st.background), 0.45)
    const w = Math.max(0.5, st.lineWidth)
    // 核と像（LX4）: 核は灰色の破線（原点を通る線は太く、平行な線の族は格子と同じ細さ）、像は黒（暗い画面では白）の太線
    const bg = new THREE.Color(st.background)
    const rankColor = (role: number) => new THREE.Color(role === ROLE.kernel ? KERNEL_COLOR : imageColor(0.2126 * bg.r + 0.7152 * bg.g + 0.0722 * bg.b))
    const kernelMain = this.items.find((it) => it.part.role === ROLE.kernel)?.part
    // 像が平面（3D。LX6）のときは、先の部品（多角形の縁）だけ太く、中の線は細く
    const imageMain = this.items.find((it) => it.part.role === ROLE.image)?.part
    for (const { part, obj } of this.items) {
      obj.visible = st.visible && (this.hidden & (1 << part.role)) === 0 && !(this.loose && LOOSE_ROLES & (1 << part.role))
      const basis = part.role >= ROLE.basis1 && part.role <= ROLE.basis3
      const fixed = ROLE_COLORS[part.role] // 固有ベクトル・特異値の軸の決まった色（LX3）
      const rank = part.role === ROLE.kernel || part.role === ROLE.image
      // 3D の座標平面の格子（LX6）は格子の 2 つ目の族と同じ明るい色
      const color = basis ? new THREE.Color(BASIS_COLORS[part.role - ROLE.basis1]) : rank ? rankColor(part.role) : fixed ? new THREE.Color(fixed) : part.role === ROLE.gridV || part.role === ROLE.planes ? light : base
      if (obj instanceof LineSegments2) {
        obj.material.color.copy(color)
        // 格子は細く（線が多いので）、基底は少し太く
        const grid = part.role === ROLE.gridU || part.role === ROLE.gridV || part.role === ROLE.planes
        const thin = grid || (part.role === ROLE.kernel && part !== kernelMain) || (part.role === ROLE.image && part !== imageMain)
        obj.material.linewidth = thin ? Math.max(1, w * 0.5) : basis || part.role === ROLE.image ? w + 1 : w
      } else if (obj instanceof THREE.Points) {
        const m = obj.material as THREE.PointsMaterial
        m.color.copy(color)
        m.size = Math.max(7, 2.6 * w)
      } else (obj.material as THREE.MeshBasicMaterial).color.copy(color)
    }
    this.applyFlip()
  }

  /**
   * 裏返っている間（det K(s) < 0）、単位正方形の塗りを式の色の補色にする（D4。LX2）。
   * 3D（LX6）は塗りが無いので、単位立方体の辺を補色にする
   */
  private applyFlip() {
    const fill = Number.isNaN(this.s) ? this.style.color : squareFillColor(this.style.color, this.pathKeys(), this.s)
    for (const { part, obj } of this.items) {
      if (part.role === ROLE.square && obj instanceof THREE.Mesh) (obj.material as THREE.MeshBasicMaterial).color.set(fill)
      if (part.role === ROLE.cube && obj instanceof LineSegments2) obj.material.color.set(fill)
    }
  }

  /** 動かし方を入れた鍵 */
  private pathKeys(): Keys {
    return this.path ? { ...this.data.keys, path: this.path } : this.data.keys
  }

  /** 動かし方（自動・まっすぐ・回転として。LX9）を変え、今の s の位置に置き直す（計算し直さない） */
  setPath(path: Keys['path']) {
    if (path === this.path) return
    this.path = path
    if (!Number.isNaN(this.s)) this.update(this.s)
  }

  /** 移行 s（0〜段の数）の位置に置き直す（K(s) を部品の頂点に掛けるだけ。動かさない部品はそのまま） */
  update(s: number) {
    this.s = s
    const K = keyAt(this.path ? { ...this.data.keys, path: this.path } : this.data.keys, s)
    for (const it of this.items) {
      const pts = it.part.fixed ? it.src : applyKey(it.src, K, it.out)
      if (it.obj instanceof LineSegments2) {
        const seg = it.part.shape === SHAPE.strip ? stripToSegments(pts) : pts
        const geo = it.obj.geometry as LineSegmentsGeometry
        const start = geo.attributes.instanceStart as THREE.InterleavedBufferAttribute | undefined
        // 線分の数が同じなら、今のバッファに書き込む（▶ の 1 コマごとに作り直さない）
        if (start && start.data.array.length === seg.length) {
          ;(start.data.array as Float32Array).set(seg)
          start.data.needsUpdate = true
        } else geo.setPositions(seg)
        // 破線（核）は、動かした後の長さで破線を引き直す
        if (it.obj.material.dashed) it.obj.computeLineDistances()
      } else {
        const attr = it.obj.geometry.getAttribute('position') as THREE.BufferAttribute
        if (attr.array !== pts) (attr.array as Float32Array).set(pts)
        attr.needsUpdate = true
      }
    }
    // 裏返りの色（LX2）
    this.applyFlip()
  }

  /** 今の移行 s（まだ置いていなければ NaN） */
  get morph(): number {
    return this.s
  }

  dispose() {
    for (const { obj } of this.items) {
      obj.geometry.dispose()
      ;(obj.material as THREE.Material).dispose()
    }
    this.items = []
    this.group.clear()
  }
}

