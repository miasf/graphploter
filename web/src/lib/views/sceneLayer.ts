// 分野ごとの見方の絵（文書 25 の Scene）を描く three.js の層。計算エンジンの部品（線・点・三角形・矢印・マス目・札・コマ）だけで描き、
// 機能ごとの特別な絵の道は作らない。Viewer.ts は作り直し・色・消す・大きさ・切り口・テーマのときに呼ぶだけ（SceneLayers）。
//
// - 座標は数の列のまま（基準点からの差）。層の group を基準点に置く（文書 3 の K0。深く拡大しても崩れない）。札・マスの範囲は元の座標なので、ここで基準点を引く
// - コマ k は、できてある並びへの書き込みだけ（計算エンジンに頼まない・物を作り直さない）
// - 2D はどれも深さを比べず、重なりの順（renderOrder）で描く。3D は深さを比べ、三角形は光の当たる面として描く
// - 色・太さ・点の大きさは sceneColors.ts（役目と色の番号から）
import * as THREE from 'three'
import { LineMaterial } from 'three/examples/jsm/lines/LineMaterial.js'
import { LineSegments2 } from 'three/examples/jsm/lines/LineSegments2.js'
import { LineSegmentsGeometry } from 'three/examples/jsm/lines/LineSegmentsGeometry.js'
import { DENSE_DOTS, dotScaleFor, makeFlatDots, pointDotPx } from '../flatDots'
import { RASTER_COLOR_GLSL, RASTER_MISSING, rasterMaterial, rasterTexture, setRasterOptions } from '../rasterMaterial'
import { RASTER_CLASS, RASTER_VALUE } from '../rasterColor'
import { DensityGlow } from './densityGlow'
import { GlyphText, type TextRun } from './glyphText'
import { ARROW_HEAD, COLORED_FILL, copyStyle, FILL_ALPHA, inkOn, LINE_SCALE, PALE, PALE_FILL, paleZero, paletteIndex, paletteTable, POINT_PX, rgbOf, ROLE_ORDER, roleColor, sameStyle, sheetAlpha, valueRange, type Rgb, type SceneStyle as Style } from './sceneColors'
import { cellAt, cellText, finiteAt, gridNormals, gridTriangles, insideTriangle, packSegments, pieceOf, segmentDistance, segmentsBefore, shortNumber, smoothNormals, trackOf, valueLists, weldGroups } from './sceneGeometry'
import { evenRuns } from './labelRuns'
import { frameCount, frameOf, part, type SceneCells, type SceneData, type SceneLayer, type SceneRole } from './scene'

type P3 = readonly [number, number, number]

export interface SceneEnv {
  flat: boolean
  clip: THREE.Plane[]
  /** 図の大きさ（CSS の画素） */
  size: [number, number]
  background: THREE.ColorRepresentation
  text: THREE.ColorRepresentation
  /** float のテクスチャを補間できるか */
  floatLinear: boolean
  /** 半精度の画像に足し合わせて描けるか（濃さの図。densityPart.ts） */
  floatTarget: boolean
}

/** Viewer が渡すもの */
export interface SceneHost {
  /** 図形の入れ物に、式の基準点（MeshData.origin）で置く */
  add: (id: number, obj: THREE.Object3D) => void
  remove: (obj: THREE.Object3D) => void
  /** 次に描いた後で捨てる材質（すぐ捨てると、次の結果でシェーダーを組み立て直す） */
  retire: (m: THREE.Material) => void
  /** 半透明の面を、描く順に依らない重ね方で描く材質にする（SurfaceTransparency） */
  blend: (m: THREE.Material) => void
  changed: () => void
  env: () => SceneEnv
}

/** たたいた所・カーソルの下の答え */
export interface SceneHit {
  id: number
  /** 札の文 */
  text: string
  /** 元の座標 */
  point: [number, number, number]
  /** 設定（item.view）への書き込み（たたいたかたまりの番号・たたいた所の座標） */
  set?: [string, number][]
}
type Found = Omit<SceneHit, 'id'>

/** マスの数を字で出すマスの数（これより多ければカーソルの札だけ。字の並びが大きくなりすぎるため） */
const NUMBERED_CELLS = 40000

const rgbHex = (c: THREE.ColorRepresentation): Rgb => {
  const h = new THREE.Color(c).getHex()
  return [((h >> 16) & 255) / 255, ((h >> 8) & 255) / 255, (h & 255) / 255]
}
const setRgb = (c: THREE.Color, v: Rgb) => c.setRGB(v[0], v[1], v[2], THREE.SRGBColorSpace)

/** コマの [始まり, 数] を、0〜n の範囲に直す */
function shownRange(d: ArrayLike<number>, n: number): [number, number] {
  const from = Math.max(0, Math.min(n, Math.round(d[0]) || 0))
  return [from, Math.max(0, Math.min(n - from, Math.round(d[1]) || 0))]
}

/**
 * 重なりの順（renderOrder）が同じ部品どうしを、行の番号の順にする（後の行が上）。順が同じだと three.js は作った順に描くので、
 * スライダーを動かす間、計算の届いた順で上下が入れ替わり、ちょうど重なった 2 行の線（2 つの積分の集合など）の色がチカチカした。
 * 足す数は、層の番号の差（1e-4）より小さく
 */
export function keepRowOrder(group: THREE.Object3D, id: number): void {
  group.traverse((o) => {
    if (o !== group) o.renderOrder += id * 1e-9
  })
}

/** 値の色の付け方（層 1 つ分） */
interface Ramp {
  table: Float32Array
  range: [number, number]
  palette: SceneLayer['palette']
}

/** 描く部品 1 つ */
interface Drawn {
  readonly obj: THREE.Mesh | THREE.Points
  style(s: Style, env: SceneEnv): void
  /** コマ k の数を読み込む（変わるものがあれば真） */
  frame(k: number): boolean
  resize?(w: number, h: number): void
  /** 形を捨てる（材質は SceneView が描いた後で捨てる） */
  dispose(): void
}

/** 線・点・三角形の層: 今の頂点（コマで書き換わる）と、見せる範囲 */
abstract class LayerPart implements Drawn {
  abstract readonly obj: THREE.Mesh | THREE.Points
  /** 今の座標 */
  points: Float32Array
  readonly n: number
  protected values: Float32Array | null
  protected from = 0
  protected count: number
  protected readonly ramp: Ramp | null

  constructor(
    protected readonly scene: SceneData,
    readonly layer: SceneLayer,
    readonly kind: 'lines' | 'points' | 'fills',
    readonly index: number,
    /** 基準点の高さ（コマの part: raised は、元の座標の高さで届く） */
    private readonly base = 0,
  ) {
    this.n = Math.floor(layer.n / 3)
    this.count = this.n
    // コマで動く層だけ写しを持つ（数の列は初めのコマの絵のまま残す）
    const moving = trackOf(scene, kind, index, 'all') ?? trackOf(scene, kind, index, 'axis') ?? trackOf(scene, kind, index, 'raised')
    this.points = moving ? part(scene, layer).slice() : part(scene, layer)
    this.values = layer.values ? part(scene, layer.values) : null
    const { palette } = layer
    this.ramp = this.values
      ? { palette, table: paletteTable(palette, kind !== 'fills'), range: palette === 'class' ? [0, 1] : valueRange(layer.range, palette, valueLists(scene, kind, index, this.values)) }
      : null
  }

  frame(k: number): boolean {
    let moved = false
    let colored = false
    let shown = false
    for (const t of this.scene.frames?.tracks ?? []) {
      if (t.layer !== this.kind || t.index !== this.index) continue
      const data = frameOf(this.scene, t, k)
      if (t.part === 'all') {
        this.points.set(data)
        moved = true
      } else if (t.part === 'axis') {
        for (let v = 0; v < this.n; v++) this.points[3 * v + t.axis] = data[v]
        moved = true
      } else if (t.part === 'values') {
        this.values = data
        colored = true
      } else if (t.part === 'raised') {
        for (let v = 0; v < this.n; v++) this.points[3 * v + 2] = data[v] - this.base
        this.values = data
        moved = colored = true
      } else {
        ;[this.from, this.count] = shownRange(data, this.n)
        shown = true
      }
    }
    if (moved || colored || shown) this.write(moved, colored)
    return moved || colored || shown
  }

  /** 今見せている点（層の座標。切れ目の NaN は除く。多ければ間を飛ばす） */
  eachShown(visit: (x: number, y: number) => void): void {
    const every = Math.max(1, Math.floor(this.count / 20000))
    for (let v = this.from; v < this.from + this.count; v += every) if (finiteAt(this.points, v)) visit(this.points[3 * v], this.points[3 * v + 1])
  }

  /** 変わった数を GPU の並びに写す */
  protected abstract write(moved: boolean, colored: boolean): void
  abstract style(s: Style, env: SceneEnv): void

  dispose(): void {
    this.obj.geometry.dispose()
  }

  /** 頂点 v の値の色（線形）を out の at 番目に（値が無ければ灰色） */
  protected paint(out: Float32Array, at: number, v: number): void {
    const r = this.ramp!
    const k = paletteIndex(r.palette, r.table, r.range, this.values![v])
    for (let j = 0; j < 3; j++) out[at + j] = k < 0 ? 0.3 : r.table[k + j]
  }

  /** 見せている頂点か */
  shows(v: number): boolean {
    return v >= this.from && v < this.from + this.count
  }

  protected touch(...names: string[]): void {
    for (const name of names) this.obj.geometry.getAttribute(name).needsUpdate = true
  }
}

class LinePart extends LayerPart {
  readonly obj: LineSegments2
  private readonly mat: LineMaterial
  private readonly pos: Float32Array
  private readonly col: Float32Array | null
  private readonly colors: Float32Array | null
  /** 並び pos に、頂点の全部の線分が入っているか（そのときは、初めから何個かを見せるだけなら本数を変えるだけ） */
  private full = false
  private before: Uint32Array | null = null

  constructor(scene: SceneData, layer: SceneLayer, index: number, env: SceneEnv) {
    super(scene, layer, 'lines', index)
    const room = Math.max(1, this.n - 1)
    this.pos = new Float32Array(6 * room)
    this.col = this.ramp ? new Float32Array(6 * room) : null
    this.colors = this.ramp ? new Float32Array(3 * this.n) : null
    const geo = new LineSegmentsGeometry()
    geo.setPositions(this.pos)
    if (this.col) geo.setColors(this.col)
    this.mat = new LineMaterial({
      linewidth: 2, side: THREE.DoubleSide, clippingPlanes: env.clip, vertexColors: !!this.col,
      transparent: env.flat, depthTest: !env.flat, depthWrite: !env.flat,
    })
    this.mat.resolution.set(env.size[0], env.size[1])
    this.obj = new LineSegments2(geo, this.mat)
    this.obj.renderOrder = 1 + ROLE_ORDER[layer.role] * 0.1 + index * 1e-4
    this.write(true, true)
  }

  protected write(moved: boolean, colored: boolean): void {
    const geo = this.obj.geometry
    if (moved) this.before = null
    if (this.colors && colored) for (let v = 0; v < this.n; v++) this.paint(this.colors, 3 * v, v)
    const head = this.from === 0
    // 位置も色もそのままで、初めからの数だけが変わる（1 歩ずつ増やす）なら、詰め直さない
    if (moved || colored || !head || !this.full) {
      const s = packSegments(this.points, this.from, head ? this.n : this.count, this.pos, this.colors ?? undefined, this.col ?? undefined)
      this.full = head
      geo.instanceCount = s
      for (const name of this.col ? ['instanceStart', 'instanceColorStart'] : ['instanceStart']) {
        const { data } = geo.getAttribute(name) as THREE.InterleavedBufferAttribute
        data.clearUpdateRanges()
        data.addUpdateRange(0, 6 * s)
        data.needsUpdate = true
      }
    }
    if (head) geo.instanceCount = (this.before ??= segmentsBefore(this.points))[this.count]
    this.obj.visible = geo.instanceCount > 0
  }

  style(s: Style, env: SceneEnv): void {
    const { role, tone } = this.layer
    if (this.ramp) this.mat.color.set(0xffffff)
    else setRgb(this.mat.color, roleColor(role, tone, rgbOf(s.color), rgbHex(env.background)))
    this.mat.linewidth = Math.max(1, s.lineWidth * LINE_SCALE[role])
  }

  resize(w: number, h: number): void {
    this.mat.resolution.set(w, h)
  }
}

/** 3D の点は、丸の中を球のように陰影を付ける（2D は平らな円） */
const SPHERE = `vec2 q = (gl_PointCoord - 0.5) * (vSize + 1.0) / max(r, 1.0);
    float lit = 0.62 + 0.38 * sqrt(max(0.0, 1.0 - dot(q, q)));
    vec3 c = mix(inner, vRing, t) * (vFilled > 0.5 ? lit : 1.0);`

class PointPart extends LayerPart {
  readonly obj: THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial>
  private readonly pos: Float32Array
  private readonly px: Float32Array
  private readonly col: Float32Array
  private readonly ring: Float32Array
  private dot = 8

  constructor(scene: SceneData, layer: SceneLayer, index: number, env: SceneEnv) {
    super(scene, layer, 'points', index)
    const n = this.n
    this.obj = makeFlatDots([], env.background, 1e5 + ROLE_ORDER[layer.role] + index * 1e-3)
    const m = this.obj.material
    m.clippingPlanes = env.clip
    if (!env.flat) {
      m.depthTest = true
      m.fragmentShader = m.fragmentShader.replace('vec3 c = mix(inner, vRing, t);', SPHERE)
    }
    this.pos = new Float32Array(3 * n)
    this.px = new Float32Array(n)
    this.col = new Float32Array(3 * n)
    this.ring = new Float32Array(3 * n)
    const geo = this.obj.geometry
    geo.setAttribute('position', new THREE.BufferAttribute(this.pos, 3))
    geo.setAttribute('aSize', new THREE.BufferAttribute(this.px, 1))
    geo.setAttribute('aFilled', new THREE.BufferAttribute(new Float32Array(n).fill(layer.role === 'open' ? 0 : 1), 1))
    geo.setAttribute('aColor', new THREE.BufferAttribute(this.col, 3))
    geo.setAttribute('aRing', new THREE.BufferAttribute(this.ring, 3))
    this.write(true, true)
  }

  protected write(moved: boolean, colored: boolean): void {
    if (moved) {
      // 値の無い点は大きさ 0（描かない）
      for (let v = 0; v < this.n; v++) {
        const ok = finiteAt(this.points, v)
        for (let j = 0; j < 3; j++) this.pos[3 * v + j] = ok ? this.points[3 * v + j] : 0
        this.px[v] = ok ? this.dot : 0
      }
      this.touch('position', 'aSize')
    }
    if (colored && this.ramp) {
      const c = new THREE.Color()
      for (let v = 0; v < this.n; v++) {
        this.paint(this.col, 3 * v, v)
        // 平らな円の色は sRGB の値で持つ
        c.fromArray(this.col, 3 * v).convertLinearToSRGB()
        c.toArray(this.col, 3 * v)
        c.toArray(this.ring, 3 * v)
      }
      this.touch('aColor', 'aRing')
    }
    this.obj.geometry.setDrawRange(this.from, this.count)
  }

  style(s: Style, env: SceneEnv): void {
    const { role, tone } = this.layer
    const scale = dotScaleFor(s.lineWidth)
    this.dot = this.n >= DENSE_DOTS && role !== 'result' ? pointDotPx(this.n, scale) : POINT_PX[role] * scale
    for (let v = 0; v < this.n; v++) this.px[v] = finiteAt(this.points, v) ? this.dot : 0
    if (!this.ramp) {
      const c = roleColor(role, tone, rgbOf(s.color), rgbHex(env.background))
      for (let v = 0; v < this.n; v++) {
        this.col.set(c, 3 * v)
        this.ring.set(c, 3 * v)
      }
    }
    this.obj.material.uniforms.uBg.value.set(env.background)
    this.touch('aSize', 'aColor', 'aRing')
  }
}

/** 点の集まりの濃さの図（分岐図など。2D だけ）: 画素に重なった点の数を、明るさと色にする。描き方は densityGlow.ts */
class DensityPart extends LayerPart {
  readonly obj: THREE.Mesh<THREE.BufferGeometry, THREE.ShaderMaterial>
  private readonly glow: DensityGlow

  constructor(scene: SceneData, layer: SceneLayer, index: number, env: SceneEnv) {
    super(scene, layer, 'points', index)
    const lines = scene.lines.find((l) => l.density && l.values)
    this.glow = new DensityGlow(this.points, layer.density!, env.clip, lines ? { points: part(scene, lines), light: part(scene, lines.values!) } : null)
    this.obj = this.glow.quad
    // 軸・ほかの曲線より下
    this.obj.renderOrder = 0.5 + index * 1e-4
  }

  protected write(moved: boolean): void {
    this.glow.show(this.from, this.count, moved)
  }

  style(s: Style, env: SceneEnv): void {
    this.glow.style(rgbOf(s.color), rgbHex(env.background), Math.min(1, Math.max(0, s.opacity)), dotScaleFor(s.lineWidth), env.size[1])
  }

  resize(_w: number, h: number): void {
    this.glow.height(h)
  }

  dispose(): void {
    this.glow.dispose()
  }
}

class FillPart extends LayerPart {
  readonly obj: THREE.Mesh<THREE.BufferGeometry, THREE.MeshBasicMaterial | THREE.MeshStandardMaterial>
  private readonly pos: Float32Array
  private readonly col: Float32Array | null
  /** 面の向き（3D だけ） */
  private readonly normal: Float32Array | null
  private readonly weld: ReturnType<typeof weldGroups> | null

  constructor(scene: SceneData, layer: SceneLayer, index: number, env: SceneEnv, host: SceneHost, base: number) {
    super(scene, layer, 'fills', index, base)
    const geo = new THREE.BufferGeometry()
    this.pos = new Float32Array(3 * this.n)
    this.col = this.ramp ? new Float32Array(3 * this.n) : null
    this.normal = env.flat ? null : new Float32Array(3 * this.n)
    this.weld = env.flat || layer.grid ? null : weldGroups(this.points)
    if (layer.grid) geo.setIndex(new THREE.BufferAttribute(gridTriangles(...layer.grid), 1))
    geo.setAttribute('position', new THREE.BufferAttribute(this.pos, 3))
    if (this.col) geo.setAttribute('color', new THREE.BufferAttribute(this.col, 3))
    if (this.normal) geo.setAttribute('normal', new THREE.BufferAttribute(this.normal, 3))
    const common = { side: THREE.DoubleSide, clippingPlanes: env.clip, vertexColors: !!this.col } as const
    const mat = env.flat
      ? new THREE.MeshBasicMaterial({ ...common, transparent: true, depthTest: false, depthWrite: false })
      : // 面の上の線（等高線・縁）が面に負けないように、面を少し奥へ
        new THREE.MeshStandardMaterial({ ...common, roughness: 0.55, metalness: 0.05, polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 1 })
    if (!env.flat) host.blend(mat)
    this.obj = new THREE.Mesh(geo, mat)
    this.obj.renderOrder = env.flat ? 0.1 + ROLE_ORDER[layer.role] * 0.1 + index * 1e-4 : 0
    this.write(true, true)
  }

  protected write(moved: boolean, colored: boolean): void {
    const { grid } = this.layer
    if (moved && grid) {
      this.pos.set(this.points)
      this.touch('position')
      if (this.normal) {
        gridNormals(this.pos, grid[0], grid[1], this.normal)
        this.touch('normal')
      }
    } else if (moved) {
      // 値の無い頂点のある三角形は、つぶして描かない
      for (let v = 0; v + 2 < this.n; v += 3) {
        const ok = finiteAt(this.points, v) && finiteAt(this.points, v + 1) && finiteAt(this.points, v + 2)
        for (let j = 0; j < 9; j++) this.pos[3 * v + j] = ok ? this.points[3 * v + j] : 0
      }
      this.touch('position')
      if (this.normal && this.weld) {
        smoothNormals(this.pos, this.weld, this.normal)
        this.touch('normal')
      }
    }
    if (this.col && colored) {
      for (let v = 0; v < this.n; v++) this.paint(this.col, 3 * v, v)
      this.touch('color')
    }
    if (!grid) this.obj.geometry.setDrawRange(this.from, this.count - (this.count % 3))
  }

  style(s: Style, env: SceneEnv): void {
    const { role, tone } = this.layer
    const mat = this.obj.material
    // 補助・前の段は、色でなく濃さで薄くする（重なった所が見えるように）
    if (this.ramp) mat.color.set(0xffffff)
    else setRgb(mat.color, roleColor(role === 'aux' || role === 'faint' ? 'main' : role, tone, rgbOf(s.color), rgbHex(env.background)))
    if (env.flat) {
      mat.opacity = this.ramp ? (role === 'faint' ? PALE_FILL : COLORED_FILL) : FILL_ALPHA[role]
      return
    }
    // 3D の面は、行の面の濃さ（⚙）
    const alpha = Math.min(1, Math.max(0, s.opacity)) * sheetAlpha(role === 'aux' ? 0.35 : role === 'faint' ? 0.18 : 1, this.layer.sheets ?? 1)
    mat.opacity = alpha
    if (mat.transparent !== alpha < 1) {
      mat.transparent = alpha < 1
      mat.depthWrite = !mat.transparent
      mat.needsUpdate = true
    }
  }
}

const ARROW_VERTEX = /* glsl */ `
attribute vec3 aFrom;
attribute vec3 aTo;
attribute vec4 aColor; // sRGB と太さの倍率
uniform vec2 uView;
uniform float uWidth;
varying vec3 vColor;
#include <clipping_planes_pars_vertex>
void main() {
  vColor = aColor.rgb;
  // position.x: 0 は始点・1 は矢じりの根元・2 は先、position.y: 横へのずれ（±1 は軸・±2 は矢じり）
  vec4 a = projectionMatrix * modelViewMatrix * vec4(aFrom, 1.0);
  vec4 b = projectionMatrix * modelViewMatrix * vec4(aTo, 1.0);
  vec2 d = (b.xy / b.w - a.xy / a.w) * 0.5 * uView;
  float len = length(d);
  float width = uWidth * aColor.a;
  // 短い矢印は、矢じりも縮める
  float head = min(${ARROW_HEAD.toFixed(1)} + 2.0 * width, 0.6 * len);
  vec2 dir = len > 0.0 ? d / len : vec2(1.0, 0.0);
  float s = position.x < 0.5 ? 0.0 : position.x < 1.5 ? 1.0 - head / max(len, 1e-3) : 1.0;
  float side = abs(position.y) > 1.5 ? 0.42 * head : 0.5 * min(width, 0.5 * head);
  vec2 off = vec2(-dir.y, dir.x) * sign(position.y) * side;
  vec4 c = mix(a / a.w, b / b.w, s);
  vec4 mvPosition = modelViewMatrix * vec4(mix(aFrom, aTo, s), 1.0);
  gl_Position = len > 0.5 && a.w > 0.0 && b.w > 0.0 ? vec4(c.xy + 2.0 * off / uView, c.z - 1e-4, 1.0) : vec4(2.0, 2.0, 2.0, 1.0);
  #include <clipping_planes_vertex>
}`
const ARROW_FRAGMENT = /* glsl */ `
varying vec3 vColor;
#include <clipping_planes_pars_fragment>
void main() {
  #include <clipping_planes_fragment>
  gl_FragColor = vec4(sRGBTransferEOTF(vec4(vColor, 1.0)).rgb, 1.0);
  #include <colorspace_fragment>
}`

/** 矢印の全部を 1 回で描く（太さ・矢じりは画面の画素で一定） */
class ArrowPart implements Drawn {
  readonly obj: THREE.Mesh<THREE.InstancedBufferGeometry, THREE.ShaderMaterial>
  private readonly n: number
  private from = 0
  private count: number
  private data: Float32Array
  private readonly at: { from: THREE.InstancedBufferAttribute; to: THREE.InstancedBufferAttribute; color: THREE.InstancedBufferAttribute }

  constructor(private readonly scene: SceneData, env: SceneEnv) {
    this.n = this.count = scene.arrows.items.length
    this.data = part(scene, scene.arrows)
    const geo = new THREE.InstancedBufferGeometry()
    // 軸（四角）と矢じり（三角）
    geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array([0, -1, 0, 1, -1, 0, 1, 1, 0, 0, -1, 0, 1, 1, 0, 0, 1, 0, 1, -2, 0, 2, 0, 0, 1, 2, 0]), 3))
    const attr = (size: number) => new THREE.InstancedBufferAttribute(new Float32Array(size * this.n), size)
    this.at = { from: attr(3), to: attr(3), color: attr(4) }
    geo.setAttribute('aFrom', this.at.from)
    geo.setAttribute('aTo', this.at.to)
    geo.setAttribute('aColor', this.at.color)
    const mat = new THREE.ShaderMaterial({
      uniforms: { uView: { value: new THREE.Vector2(env.size[0], env.size[1]) }, uWidth: { value: 2 } },
      vertexShader: ARROW_VERTEX,
      fragmentShader: ARROW_FRAGMENT,
      side: THREE.DoubleSide,
      transparent: env.flat,
      depthTest: !env.flat,
      depthWrite: !env.flat,
      clipping: true,
      clippingPlanes: env.clip,
    })
    this.obj = new THREE.Mesh(geo, mat)
    this.obj.renderOrder = 2
    this.write()
  }

  frame(k: number): boolean {
    let any = false
    for (const t of this.scene.frames?.tracks ?? []) {
      if (t.layer !== 'arrows') continue
      const d = frameOf(this.scene, t, k)
      if (t.part === 'all') this.data = d
      else if (t.part === 'shown') [this.from, this.count] = shownRange(d, this.n)
      any = true
    }
    if (any) this.write()
    return any
  }

  private shows(k: number): boolean {
    return k >= this.from && k < this.from + this.count && finiteAt(this.data, 2 * k) && finiteAt(this.data, 2 * k + 1)
  }

  private write(): void {
    for (let k = 0; k < this.n; k++) {
      const ok = this.shows(k)
      for (let j = 0; j < 3; j++) {
        this.at.from.array[3 * k + j] = ok ? this.data[6 * k + j] : 0
        this.at.to.array[3 * k + j] = ok ? this.data[6 * k + 3 + j] : 0
      }
    }
    this.at.from.needsUpdate = true
    this.at.to.needsUpdate = true
  }

  style(s: Style, env: SceneEnv): void {
    const [row, bg] = [rgbOf(s.color), rgbHex(env.background)]
    this.scene.arrows.items.forEach((a, k) => {
      const c = roleColor(a.role, a.tone, row, bg)
      this.at.color.setXYZW(k, c[0], c[1], c[2], LINE_SCALE[a.role])
    })
    this.at.color.needsUpdate = true
    this.obj.material.uniforms.uWidth.value = Math.max(1.5, 0.9 * s.lineWidth)
  }

  resize(w: number, h: number): void {
    this.obj.material.uniforms.uView.value.set(w, h)
  }

  /** 矢印の先のそばの字（2D は矢印の先の向こう、3D は右上） */
  tags(s: Style, env: SceneEnv): TextRun[] {
    const [row, bg] = [rgbOf(s.color), rgbHex(env.background)]
    const d = this.data
    return this.scene.arrows.items.flatMap((a, k): TextRun[] => {
      if (!a.tag || !this.shows(k)) return []
      const [x, y] = [d[6 * k + 3] - d[6 * k], d[6 * k + 4] - d[6 * k + 1]]
      const l = Math.hypot(x, y)
      const [dx, dy] = env.flat && l > 0 ? [(12 * x) / l, (12 * y) / l] : [9, 9]
      return [{ text: a.tag, at: [d[6 * k + 3], d[6 * k + 4], d[6 * k + 5]], dx, dy, color: roleColor(a.role === 'aux' ? 'main' : a.role, a.tone, row, bg), halo: true, px: 13 }]
    })
  }

  dispose(): void {
    this.obj.geometry.dispose()
  }
}

const CELL_VERTEX = /* glsl */ `
varying vec2 vUv;
#include <clipping_planes_pars_vertex>
void main() {
  vUv = uv;
  vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
  gl_Position = projectionMatrix * mvPosition;
  #include <clipping_planes_vertex>
}`
const CELL_FRAGMENT = /* glsl */ `
uniform sampler2D uData;
uniform vec2 uCells;
uniform vec3 uEdge;
uniform float uEdges;
uniform float uPale;
uniform float uFade;
varying vec2 vUv;
#include <clipping_planes_pars_fragment>
${RASTER_COLOR_GLSL}
void main() {
  #include <clipping_planes_fragment>
  vec4 d = texture2D(uData, vUv);
  if (uPale > 0.5 && abs(d.r) < 0.5) d.r = -3.0;
  vec4 c = rasterColor(d.r, d.g);
  if (c.a <= 0.0) discard;
  // 値のマス目の 2 つ目のチャンネルは確かさ: 当てにできない所（端の影響）は地の色へ薄く
  if (uFade > 0.5) c.rgb = mix(uEdge, c.rgb, 0.35 + 0.65 * clamp(d.g, 0.0, 1.0));
  // マスの境の線（マスが 6 px より大きく見えるときだけ。大きいほど濃く）
  vec2 g = vUv * uCells;
  vec2 w = max(fwidth(g), vec2(1e-6));
  vec2 near = min(fract(g), 1.0 - fract(g)) / w;
  float line = (1.0 - smoothstep(0.35, 0.95, min(near.x, near.y))) * smoothstep(6.0, 16.0, min(1.0 / w.x, 1.0 / w.y));
  c.rgb = mix(c.rgb, uEdge, 0.45 * uEdges * line);
  gl_FragColor = c;
  #include <colorspace_fragment>
}`

/** マス目・塗り（1 枚の画像）。番号・数・字のあるマスは境をはっきり、値だけの細かい塗り（色の図）は隣と混ぜる */
class CellPart implements Drawn {
  readonly obj: THREE.Mesh<THREE.PlaneGeometry, THREE.ShaderMaterial>
  readonly cells: SceneCells
  private data: Float32Array
  /** 動かす前の値（▶ でまだ見せていない升の字を隠すため） */
  private readonly rest: Float32Array
  private readonly tex: THREE.DataTexture
  private readonly range: [number, number]

  constructor(private readonly scene: SceneData, private readonly origin: P3, env: SceneEnv) {
    const cells = scene.cells!
    this.cells = cells
    this.data = this.rest = part(scene, cells)
    const value = cells.kind === 'value'
    const smooth = value && !cells.numbers && !cells.index && cells.texts.length === 0
    this.range = value ? valueRange(cells.range ?? null, 'value', valueLists(scene, 'cells', 0, this.data)) : [0, 1]
    const { w, h, rect, channels, labels } = cells
    const info = { kind: value ? RASTER_VALUE : RASTER_CLASS, w, h, rect, channels, labels, data: this.data } as const
    this.tex = rasterTexture(info, env.floatLinear)
    if (!smooth) this.tex.magFilter = this.tex.minFilter = THREE.NearestFilter
    const mat = rasterMaterial(info, this.tex)
    mat.vertexShader = CELL_VERTEX
    mat.fragmentShader = CELL_FRAGMENT
    mat.clipping = true
    mat.clippingPlanes = env.clip
    Object.assign(mat.uniforms, { uCells: { value: new THREE.Vector2(w, h) }, uEdge: { value: new THREE.Color(env.background) }, uEdges: { value: smooth ? 0 : 1 }, uPale: { value: paleZero(cells) ? 1 : 0 }, uFade: { value: value && cells.channels > 1 ? 1 : 0 } })
    mat.depthTest = mat.depthWrite = !env.flat
    // 3D で、平面の上の線・点がマスの塗りに負けないように
    mat.polygonOffset = !env.flat
    mat.polygonOffsetFactor = mat.polygonOffsetUnits = 2
    setRasterOptions(mat, { valueStyle: 'smooth', channel: 0, range: this.range, range2: [0, 1], mono: false, shade: channels > 1 })
    const [x0, x1, y0, y1] = rect
    const geo = new THREE.PlaneGeometry(x1 - x0, y1 - y0)
    geo.translate((x0 + x1) / 2 - origin[0], (y0 + y1) / 2 - origin[1], -origin[2])
    this.obj = new THREE.Mesh(geo, mat)
    this.obj.renderOrder = -4
  }

  frame(k: number): boolean {
    const t = trackOf(this.scene, 'cells', 0, 'values')
    if (!t) return false
    this.data = frameOf(this.scene, t, k)
    const { w, h, channels } = this.cells
    const out = this.tex.image.data as unknown as Float32Array | Uint16Array
    const half = out instanceof Uint16Array
    for (let c = 0; c < w * h; c++) {
      for (let j = 0; j < Math.min(2, channels); j++) {
        const v = this.data[c * channels + j]
        const x = Number.isFinite(v) ? v : RASTER_MISSING
        out[2 * c + j] = half ? THREE.DataUtils.toHalfFloat(x) : x
      }
    }
    this.tex.needsUpdate = true
    return true
  }

  style(_: Style, env: SceneEnv): void {
    this.obj.material.uniforms.uEdge.value.set(env.background)
  }

  /** マスの大きさ（図形の座標）と、k 番目のマスの真ん中（元の座標） */
  private get size(): [number, number] {
    const { w, h, rect } = this.cells
    return [(rect[1] - rect[0]) / w, (rect[3] - rect[2]) / h]
  }
  private center(k: number): [number, number, number] {
    const { w, rect } = this.cells
    return [rect[0] + ((k % w) + 0.5) * this.size[0], rect[2] + (Math.floor(k / w) + 0.5) * this.size[1], 0]
  }

  /** マスの中の数・字 */
  texts(): TextRun[] {
    const { w, h, channels, numbers, texts, kind } = this.cells
    if ((!numbers && texts.length === 0) || w * h > NUMBERED_CELLS) return []
    const cell = this.size
    const runs: TextRun[] = []
    for (let k = 0; k < w * h; k++) {
      const v = this.data[k * channels]
      if (Number.isNaN(v) && !Number.isNaN(this.rest[k * channels])) continue
      const text = texts[k] || (numbers && Number.isFinite(v) ? shortNumber(v, 4) : '')
      if (!text) continue
      const c = this.center(k)
      runs.push({ text, color: inkOn(kind, v === 0 && paleZero(this.cells) ? PALE : v, this.range), px: 20, cell, at: [c[0] - this.origin[0], c[1] - this.origin[1], -this.origin[2]] })
    }
    return runs
  }

  /** 平面の点（元の座標）のマスの札。札はマスの真ん中に出す（マスの中で動かしても揺れない） */
  find(plane: readonly [number, number]): Found | null {
    const k = cellAt(this.cells, plane[0], plane[1])
    const text = k < 0 ? null : cellText(this.cells, k, this.data[k * this.cells.channels])
    if (text === null) return null
    const { pick } = this.cells
    return { text, point: this.center(k), ...(pick ? { set: [[pick[0], plane[0]], [pick[1], plane[1]]] as [string, number][] } : {}) }
  }

  dispose(): void {
    this.obj.geometry.dispose()
    this.tex.dispose()
  }
}

/** 1 つの行の絵 */
class SceneView {
  readonly group = new THREE.Group()
  private readonly layers: LayerPart[] = []
  private readonly arrows: ArrowPart | null = null
  private readonly cells: CellPart | null = null
  private readonly all: Drawn[]
  private readonly text: GlyphText
  /** コマで動く字があるか（矢印の先の字・マスの数） */
  private readonly movingText: boolean
  private s: Style
  /** 今見せているコマ */
  k = -1
  /** 今の所の縦線（cursor が作る） */
  private now: LineSegments2 | null = null

  constructor(
    readonly scene: SceneData,
    private readonly origin: P3,
    private readonly host: SceneHost,
    style: Style,
  ) {
    const env = host.env()
    this.s = style
    if (scene.cells) this.cells = new CellPart(scene, origin, env)
    scene.fills.forEach((l, k) => l.n > 0 && this.layers.push(new FillPart(scene, l, k, env, host, origin[2])))
    // 濃さの図に足す線は、DensityPart が描く
    scene.lines.forEach((l, k) => l.n > 0 && !l.density && this.layers.push(new LinePart(scene, l, k, env)))
    scene.points.forEach((l, k) => l.n > 0 && this.layers.push(l.density && env.flat && env.floatTarget ? new DensityPart(scene, l, k, env) : new PointPart(scene, l, k, env)))
    if (scene.arrows.items.length > 0) this.arrows = new ArrowPart(scene, env)
    this.all = [...(this.cells ? [this.cells] : []), ...this.layers, ...(this.arrows ? [this.arrows] : [])]
    for (const { obj } of this.all) {
      obj.frustumCulled = false
      obj.raycast = () => {}
      this.group.add(obj)
    }
    this.text = new GlyphText(env.clip, 2e5)
    this.group.add(this.text.group)
    this.movingText = (scene.frames?.tracks ?? []).some(
      (t) => (t.layer === 'arrows' && scene.arrows.items.some((a) => a.tag !== '')) || (t.layer === 'cells' && scene.cells?.numbers === true),
    )
    this.style(style)
  }

  style(style: Style): void {
    const s = (this.s = copyStyle(style))
    const env = this.host.env()
    this.group.visible = s.visible !== false
    for (const p of this.all) p.style(s, env)
    this.writeText()
  }

  sameStyle(s: Style): boolean {
    return sameStyle(s, this.s)
  }

  frame(k: number): void {
    this.k = k
    for (const p of this.all) p.frame(k)
    if (this.movingText) this.writeText()
  }

  /** 札・矢印の字・マスの数を置き直す */
  private writeText(): void {
    const env = this.host.env()
    const o = this.origin
    const [row, bg, ink] = [rgbOf(this.s.color), rgbHex(env.background), rgbHex(env.text)]
    const color = (role: SceneRole): Rgb => (role === 'result' || role === 'warn' ? roleColor(role, 0, row, bg) : ink)
    // 表・格子の見出しの番号は、画面で重なるときに間引く
    const thin = this.cells ? evenRuns(this.scene.labels) : []
    // 群の図（文書 42 の ST5）の札は箱・升の真ん中、推移の格子の図（core/src/views/chain/hidden.rs）の札は丸とそろえて、4 つの展開の表（truth_forms.rs）の数はマスの真ん中に置く
    const middle = this.scene.feature === 'groups' || this.scene.feature === 'chain' || this.scene.feature === 'truth_forms'
    // 番号ごとの項の図（opened）: 番号・表の名前は置いた所の真ん中、棒の文は棒の高さで右へ
    const level = this.scene.feature === 'opened'
    this.text.set(
      [
        ...(this.cells?.texts() ?? []),
        ...this.scene.labels.map((l, k): TextRun => ({
          text: l.text, at: [l.at[0] - o[0], l.at[1] - o[1], l.at[2] - o[2]], ...(middle || (level && l.role === 'aux') ? { dx: 0, dy: 0, align: 0 as const } : { dx: 8, dy: level ? 0 : 11, align: -1 as const }), color: color(l.role), halo: true,
          px: l.role === 'aux' || l.role === 'faint' ? 11 : 13, thin: thin[k],
        })),
        ...(this.arrows?.tags(this.s, env) ?? []),
      ],
      env.background,
    )
  }

  refreshText(): void {
    this.text.refresh()
  }

  /** 見せている点を順に渡す（図の座標）。画面いっぱいに引く補助の線・点は、ほかの層があれば除く */
  eachPoint(visit: (x: number, y: number) => void): void {
    const quiet = (p: LayerPart) => p.layer.role === 'aux' || p.layer.role === 'faint'
    const own = this.layers.filter((p) => !quiet(p))
    for (const p of own.length ? own : this.layers) p.eachShown((x, y) => visit(x + this.origin[0], y + this.origin[1]))
  }

  clip(planes: THREE.Plane[]): void {
    for (const { obj } of this.all) (obj.material as THREE.Material).clippingPlanes = planes
    this.text.setClipping(planes)
    if (this.now) this.now.material.clippingPlanes = planes
  }

  resize(w: number, h: number): void {
    for (const p of this.all) p.resize?.(w, h)
    this.now?.material.resolution.set(w, h)
  }

  /** 色の図の上の、今の所の縦線（音の鳴っている所。横の座標 x、null なら消す）。変わったら真 */
  cursor(x: number | null): boolean {
    if (!this.cells) return false
    const [x0, x1, y0, y1] = this.cells.cells.rect
    const on = x !== null && x >= x0 && x <= x1
    if (!on && !this.now?.visible) return false
    if (!this.now) {
      const env = this.host.env()
      const mat = new LineMaterial({ linewidth: 3, color: 0xffffff, clippingPlanes: env.clip, transparent: true, depthTest: false, depthWrite: false })
      mat.resolution.set(env.size[0], env.size[1])
      this.now = new LineSegments2(new LineSegmentsGeometry(), mat)
      this.now.geometry.setPositions([0, y0 - this.origin[1], -this.origin[2], 0, y1 - this.origin[1], -this.origin[2]])
      this.now.frustumCulled = false
      this.now.raycast = () => {}
      this.now.renderOrder = 3
      this.group.add(this.now)
    }
    this.now.visible = on
    if (on) this.now.position.x = x - this.origin[0]
    return true
  }

  /** 画面の点 (sx, sy)（CSS の画素）にある、札の付いたかたまり（kinds の順に探す） */
  hit(sx: number, sy: number, view: THREE.Matrix4, size: [number, number], kinds: readonly LayerPart['kind'][]): Found | null {
    if (!this.group.visible) return null
    this.group.updateWorldMatrix(true, false)
    const m = view.clone().multiply(this.group.matrixWorld)
    for (const kind of kinds) {
      let best: { p: LayerPart; vertex: number; d: number; z: number; w: number[] } | null = null
      for (const p of this.layers) {
        if (p.kind !== kind || p.layer.pieces.length === 0 || (p.layer.tags.length === 0 && !p.layer.pick)) continue
        const f = nearest(p, sx, sy, m, size)
        // 同じ近さなら手前（2D は後に描いたもの）
        if (f && (!best || f.d < best.d - 1e-6 || (f.d <= best.d + 1e-6 && f.z <= best.z))) best = { p, ...f }
      }
      if (!best) continue
      const { p, vertex, w } = best
      const piece = pieceOf(p.layer.pieces, vertex)
      if (piece < 0) continue
      const point = [0, 1, 2].map((j) => this.origin[j] + w.reduce((s, x, q) => s + x * p.points[3 * (vertex + q) + j], 0)) as [number, number, number]
      return { text: p.layer.tags[piece] ?? '', point, ...(p.layer.pick ? { set: [[p.layer.pick, piece]] as [string, number][] } : {}) }
    }
    return null
  }

  cellHit(plane: readonly [number, number]): Found | null {
    return this.group.visible && this.cells ? this.cells.find(plane) : null
  }

  dispose(): void {
    for (const p of this.all) {
      this.host.retire(p.obj.material as THREE.Material)
      p.dispose()
    }
    if (this.now) {
      this.host.retire(this.now.material)
      this.now.geometry.dispose()
    }
    for (const m of this.text.dispose()) this.host.retire(m)
  }
}

/** 画面の点にいちばん近い、層の点（10 px 以内）・線分（8 px 以内）・三角形（中）。w は頂点の重み、z は奥行き */
function nearest(p: LayerPart, sx: number, sy: number, m: THREE.Matrix4, size: [number, number]): { vertex: number; d: number; z: number; w: number[] } | null {
  const v = new THREE.Vector4()
  const c = p.points
  /** 頂点の画面の位置と奥行き（カメラの後ろ・見せていない・値の無い頂点は null） */
  const at = (k: number): [number, number, number] | null => {
    if (!p.shows(k) || !finiteAt(c, k)) return null
    v.set(c[3 * k], c[3 * k + 1], c[3 * k + 2], 1).applyMatrix4(m)
    return v.w > 0 ? [((v.x / v.w + 1) / 2) * size[0], ((1 - v.y / v.w) / 2) * size[1], v.z / v.w] : null
  }
  let best: { vertex: number; d: number; z: number; w: number[] } | null = null
  const take = (vertex: number, d: number, z: number, w: number[]) => {
    if (!best || d < best.d - 1e-6 || (d <= best.d + 1e-6 && z <= best.z)) best = { vertex, d, z, w }
  }
  if (p.kind === 'points') {
    for (let k = 0; k < p.n; k++) {
      const a = at(k)
      const d = a ? Math.hypot(a[0] - sx, a[1] - sy) : Infinity
      if (a && d <= 10) take(k, d, a[2], [1])
    }
  } else if (p.kind === 'lines') {
    let a = at(0)
    for (let k = 0; k + 1 < p.n; k++) {
      const b = at(k + 1)
      if (a && b) {
        const { d, t } = segmentDistance(sx, sy, a[0], a[1], b[0], b[1])
        if (d <= 8) take(k, d, a[2] + t * (b[2] - a[2]), [1 - t, t])
      }
      a = b
    }
  } else {
    for (let k = 0; k + 2 < p.n; k += 3) {
      const [a, b, q] = [at(k), at(k + 1), at(k + 2)]
      const w = a && b && q ? insideTriangle(sx, sy, a, b, q) : null
      if (a && b && q && w) take(k, 0, w[0] * a[2] + w[1] * b[2] + w[2] * q[2], w)
    }
  }
  return best
}

/** 図 1 つの、行ごとの絵 */
export class SceneLayers {
  private readonly views = new Map<number, SceneView>()
  /** ▶ の棒で選んだコマ（式の id → コマ）。無ければ絵の初めのコマ。計算し直しても残す */
  private readonly chosen = new Map<number, number>()

  constructor(private readonly host: SceneHost) {}

  /** 絵を置き換える（無ければ消す） */
  set(id: number, scene: SceneData | null | undefined, origin: P3 | undefined, style: Style): void {
    this.remove(id)
    if (!scene) return
    const v = new SceneView(scene, origin ?? [0, 0, 0], this.host, style)
    keepRowOrder(v.group, id)
    this.views.set(id, v)
    this.host.add(id, v.group)
    // 初めのコマでも読み込む: 見せる範囲（part: shown）は、層の座標には入っていない
    if (scene.frames) v.frame(Math.min(this.chosen.get(id) ?? scene.frames.start, frameCount(scene) - 1))
    this.host.changed()
  }

  /** 絵を消す（種類が変わって図形を作り直すときも呼ばれるので、選んだコマは覚えておく） */
  remove(id: number): void {
    const v = this.views.get(id)
    if (!v) return
    this.host.remove(v.group)
    v.dispose()
    this.views.delete(id)
    this.host.changed()
  }

  /** 行のふつうの塗りの代わりに出す色の図があるか（SceneCells.over。2D の戻した図など） */
  covers(id: number): boolean {
    return this.views.get(id)?.scene.cells?.over === true
  }

  /** 見えている絵の点を順に渡す（図の座標） */
  eachPoint(visit: (x: number, y: number) => void): void {
    for (const v of this.views.values()) if (v.group.visible) v.eachPoint(visit)
  }

  /** 色・太さ・濃さ・隠すを変える（同じなら何もしない。計算のたびに Viewer の setStyle から呼ばれる） */
  style(id: number, style: Style): void {
    const v = this.views.get(id)
    if (v && !v.sameStyle(style)) v.style(style)
  }

  /** コマ k を見せる（null は絵の初めのコマ）。計算エンジンには頼まない */
  frame(id: number, k: number | null): void {
    if (k === null) this.chosen.delete(id)
    else this.chosen.set(id, k)
    const v = this.views.get(id)
    if (!v?.scene.frames) return
    const now = Math.max(0, Math.min(frameCount(v.scene) - 1, k ?? v.scene.frames.start))
    if (now === v.k) return
    v.frame(now)
    this.host.changed()
  }

  /** 色の図の上に、今の所の縦線を出す（音の鳴っている所。null は消す） */
  cursor(id: number, x: number | null): void {
    if (this.views.get(id)?.cursor(x)) this.host.changed()
  }

  resize(w: number, h: number): void {
    for (const v of this.views.values()) v.resize(w, h)
  }

  clip(planes: THREE.Plane[]): void {
    for (const v of this.views.values()) v.clip(planes)
  }

  /** 明暗を切り替えた（薄い色・字の色は背景で決まる） */
  theme(styleOf: (id: number) => Style | undefined): void {
    for (const [id, v] of this.views) {
      const s = styleOf(id)
      if (s) v.style(s)
    }
  }

  /** 描く前: 字の画像が、ほかの字で書き直されていたら置き直す */
  beforeRender(): void {
    for (const v of this.views.values()) v.refreshText()
  }

  /** 画面の点（図の左上からの CSS の画素）にある札。後から足した行が先 */
  hit(sx: number, sy: number, camera: THREE.Camera, size: [number, number], kinds: readonly ('points' | 'lines' | 'fills')[]): SceneHit | null {
    if (this.views.size === 0) return null
    camera.updateMatrixWorld()
    const view = new THREE.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)
    for (const [id, v] of [...this.views].reverse()) {
      const r = v.hit(sx, sy, view, size, kinds)
      if (r) return { id, ...r }
    }
    return null
  }

  /** 2D の平面の点（元の座標）にあるマスの札（たたいたとき・カーソルを乗せたとき） */
  hover(plane: readonly [number, number]): SceneHit | null {
    for (const [id, v] of [...this.views].reverse()) {
      const r = v.cellHit(plane)
      if (r) return { id, ...r }
    }
    return null
  }
}
