// 通過範囲の層: 断面の図に重ねて、隠れた座標を動かしたとき通る範囲（4 次元以上の見方では影）を薄く描く。
// 形は計算エンジンが正確に求めた境目（隠れた座標を消去した min F・−max F）。ここは依頼と材質だけ
import * as THREE from 'three'
import { SHADOW_ID_BASE, shadowRequest } from './shadowSection.ts'
import type { CapData, MeshData, PlotRequest } from './types.ts'

/** 並べ見（ShadowCard）の使っていない番号 */
const SLOT = 100

/**
 * 通過範囲の依頼。spans は消去する座標とその範囲。`nd` があれば、その見方（回転・遠近・視点）での影にする
 * （結果は画面の座標のまま置ける）
 */
export function shellRequest(base: PlotRequest, v: { spans: readonly Span[]; axes: readonly [number, number, number]; nd?: PlotRequest['space']['nd']; resolution?: number }): PlotRequest {
  const first = v.spans[0]
  const req = shadowRequest(base, { h: first.k, axes: v.axes, rotation: base.space.rotation, cut: null, placed: false, range: [-1, 1], slot: SLOT, resolution: v.resolution ?? base.implicitResolution })
  req.space.nd = v.nd
  req.space.ranges = req.space.ranges.map(() => null)
  for (const s of v.spans) req.space.slice[s.k] = 0
  req.ranges = spanRanges(base.ranges, v.spans)
  req.hidden = { mode: v.nd ? SHADE : STACK, count: 5 }
  return req
}

/** 隠れた座標を範囲で動かしている図の、今の値の切り口だけの依頼 */
export function nowCutRequest(base: PlotRequest, slice: readonly number[], resolution: number): PlotRequest {
  const { poiOnly: _p, sliceArea: _a, field: _f, strip: _s, ...rest } = base
  return {
    ...rest,
    itemId: SHADOW_ID_BASE + 128 * (base.itemId % 2 ** 21) + SLOT + 3,
    implicitResolution: resolution,
    hidden: { mode: SECTION, count: 5 },
    space: { ...base.space, slice: [...slice], ranges: base.space.ranges.map(() => null), nd: undefined },
    inset: true,
  }
}

/** パラメータを範囲で動かしたときに通る領域の依頼（今の値は使わないので、動かしても同じ依頼になる） */
export function sweptRequest(base: PlotRequest, swept: Record<string, [number, number]>): PlotRequest {
  const { poiOnly: _p, sliceArea: _a, ...rest } = base
  return {
    ...rest,
    itemId: SHADOW_ID_BASE + 128 * (base.itemId % 2 ** 21) + SLOT + 1,
    params: Object.fromEntries(Object.entries(base.params).filter(([n]) => !(n in swept))),
    written: base.written?.split('\n').filter((l) => !Object.keys(swept).some((n) => l.replace(/\s/g, '').startsWith(`${n}=`))).join('\n'),
    stacks: { ...base.stacks, ...swept },
    space: { ...base.space, nd: undefined },
    inset: true,
  }
}

/** 動かす座標: 番号・式の中の名前・範囲（端は ±∞ でもよい） */
export interface Span {
  k: number
  name: string
  range: readonly [number, number]
}
/** 計算エンジンの見せ方の番号（hidden_style）: 範囲で重ねる・4 次元以上の見方での影 */
const STACK = 4
const SECTION = 0
export const SHADE = 7
const endText = (v: number) => (v === Infinity ? '∞' : v === -Infinity ? '-∞' : String(v))
/** 行の範囲に、動かす座標の範囲を座標の名前で足す（式で書いた範囲はそのまま） */
export function spanRanges(ranges: PlotRequest['ranges'], spans: readonly Span[]): PlotRequest['ranges'] {
  return { ...ranges, ...Object.fromEntries(spans.map((s) => [s.name, [endText(s.range[0]), endText(s.range[1])] as [string, string]])) }
}

/** 同じ形になる依頼は同じ文字（消去する座標の断面の値では変わらない）。番号・細かさのほかに効くものだけを並べる */
export function shellKey(req: PlotRequest): string {
  return JSON.stringify({ ...req, itemId: 0, requestId: 0 }, (_, v) => (ArrayBuffer.isView(v) ? Array.from(v as unknown as number[]) : v))
}

const VERTEX = /* glsl */ `
#include <clipping_planes_pars_vertex>
varying vec3 vN;
varying vec3 vV;
void main() {
  #include <begin_vertex>
  #include <project_vertex>
  #include <clipping_planes_vertex>
  vN = normalMatrix * normal;
  vV = projectionMatrix[2][3] == 0.0 ? vec3(0.0, 0.0, 1.0) : -mvPosition.xyz;
}
`
const FRAGMENT = /* glsl */ `
#include <clipping_planes_pars_fragment>
uniform vec3 uColor;
uniform float uStrength;
varying vec3 vN;
varying vec3 vV;
void main() {
  #include <clipping_planes_fragment>
  float len = length(vN);
  float facing = len > 0.0 ? abs(dot(vN / len, normalize(vV))) : 1.0;
  // 正面は薄く、輪郭に近い所は濃く（重なる順番によらず、形の縁が読める）
  float rim = pow(1.0 - facing, 3.0);
  // 向きの無い所（薄いふた）は、2 枚重なっても中の図が読める濃さに
  gl_FragColor = vec4(uColor, uStrength * (len > 0.0 ? 0.16 + 0.6 * rim : 0.07));
  #include <colorspace_fragment>
}
`

// 外形の縁取り: 面を画面の上で uWidth 画素だけ法線の向きに膨らませ、層そのものが写っている所を除いて塗る
const EDGE_VERTEX = /* glsl */ `
#include <clipping_planes_pars_vertex>
uniform vec2 uView;
uniform float uWidth;
void main() {
  #include <begin_vertex>
  #include <project_vertex>
  #include <clipping_planes_vertex>
  vec2 n = (projectionMatrix * vec4(normalMatrix * normal, 0.0)).xy * uView;
  float len = length(n);
  if (len > 0.0) gl_Position.xy += n / len * uWidth * 2.0 / uView * gl_Position.w;
}
`
const EDGE_FRAGMENT = /* glsl */ `
#include <clipping_planes_pars_fragment>
uniform vec3 uColor;
void main() {
  #include <clipping_planes_fragment>
  gl_FragColor = vec4(uColor, 0.85);
  #include <colorspace_fragment>
}
`
/** 縁取りの太さ（CSS の画素） */
const EDGE = 2

/**
 * 境目の面に、表示範囲の端のふた（箱に切られた所。箱いっぱいに広がる範囲なら 6 つの面だけ）を足す。どちらも無ければ null。
 * faint なら、ふたは向きを 0 にして、縁取り無しの薄い塗りにする（外側へ限りなく広がる範囲で、箱の面が中の図を隠さないように）
 */
export function closedShell(m: MeshData, cap: CapData | null = null, faint = false): MeshData | null {
  const parts = [{ positions: m.positions, normals: m.normals, indices: m.indices, origin: m.origin }, ...(cap ? [cap] : [])].filter((p) => p.indices.length > 0)
  if (parts.length === 0) return null
  const o = m.origin ?? [0, 0, 0]
  const size = parts.reduce((s, p) => s + p.positions.length, 0)
  const [positions, normals] = [new Float32Array(size), new Float32Array(size)]
  const indices = new Uint32Array(parts.reduce((s, p) => s + p.indices.length, 0))
  let [at, to] = [0, 0]
  for (const p of parts) {
    const d = (p.origin ?? [0, 0, 0]).map((v, k) => v - o[k])
    for (let i = 0; i < p.positions.length; i++) positions[at + i] = p.positions[i] + d[i % 3]
    if (!faint || p !== cap) normals.set(p.normals, at)
    for (let i = 0; i < p.indices.length; i++) indices[to + i] = p.indices[i] + at / 3
    at += p.positions.length
    to += p.indices.length
  }
  return { ...m, positions, normals, indices, gridCoords: new Float32Array(0), complexValues: new Float32Array(0) }
}

export class RangeShell {
  private static count = 0
  readonly mesh: THREE.Mesh<THREE.BufferGeometry, THREE.ShaderMaterial>
  /** 縁取り: 層の写る所に印を付ける・印の外の縁を塗る・印を消す */
  private readonly edge: THREE.Mesh<THREE.BufferGeometry, THREE.ShaderMaterial | THREE.MeshBasicMaterial>[]
  constructor(clip: THREE.Plane[]) {
    const mat = new THREE.ShaderMaterial({
      vertexShader: VERTEX,
      fragmentShader: FRAGMENT,
      uniforms: { uColor: { value: new THREE.Color() }, uStrength: { value: 1 } },
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
      clipping: true,
      clippingPlanes: clip,
    })
    this.mesh = new THREE.Mesh(new THREE.BufferGeometry(), mat)
    this.mesh.frustumCulled = false
    // 断面の図の後に描く。押した点を拾う相手にはしない
    this.mesh.renderOrder = 4
    this.mesh.raycast = () => {}
    const stamp = (ref: number) =>
      new THREE.MeshBasicMaterial({ colorWrite: false, depthWrite: false, depthTest: false, transparent: true, side: THREE.DoubleSide, clippingPlanes: clip, stencilWrite: true, stencilRef: ref, stencilFunc: THREE.AlwaysStencilFunc, stencilFail: THREE.ReplaceStencilOp, stencilZFail: THREE.ReplaceStencilOp, stencilZPass: THREE.ReplaceStencilOp })
    const line = new THREE.ShaderMaterial({
      vertexShader: EDGE_VERTEX,
      fragmentShader: EDGE_FRAGMENT,
      uniforms: { uColor: mat.uniforms.uColor, uView: { value: new THREE.Vector2(1, 1) }, uWidth: { value: EDGE } },
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
      clipping: true,
      clippingPlanes: clip,
      // 縁は 1 回だけ塗る（重なった三角形で濃くならない）
      stencilWrite: true,
      stencilRef: 1,
      stencilFunc: THREE.NotEqualStencilFunc,
      stencilZPass: THREE.ReplaceStencilOp,
    })
    // 印は、縁取りの分だけ外まで消す
    const wipe = line.clone()
    Object.assign(wipe, { colorWrite: false, depthTest: false, stencilRef: 0, stencilFunc: THREE.AlwaysStencilFunc, stencilFail: THREE.ReplaceStencilOp, stencilZFail: THREE.ReplaceStencilOp })
    wipe.uniforms = line.uniforms
    const order = 4 + (RangeShell.count++ % 1000) * 4e-4
    this.edge = [stamp(1), line, wipe, stamp(0)].map((m, k) => {
      const e = new THREE.Mesh<THREE.BufferGeometry, THREE.ShaderMaterial | THREE.MeshBasicMaterial>(this.mesh.geometry, m)
      e.frustumCulled = false
      e.renderOrder = order + (k + 1) * 1e-4
      e.raycast = () => {}
      this.mesh.add(e)
      return e
    })
    this.edge[1].onBeforeRender = this.edge[2].onBeforeRender = (r) => {
      const t = r.getRenderTarget()
      const v: THREE.Vector2 = line.uniforms.uView.value
      if (t) v.set(t.width, t.height)
      else r.getDrawingBufferSize(v)
      line.uniforms.uWidth.value = EDGE * r.getPixelRatio()
    }
  }
  setData(m: MeshData) {
    const g = new THREE.BufferGeometry()
    g.setAttribute('position', new THREE.BufferAttribute(m.positions, 3))
    g.setAttribute('normal', new THREE.BufferAttribute(m.normals, 3))
    g.setIndex(new THREE.BufferAttribute(m.indices, 1))
    this.mesh.geometry.dispose()
    this.mesh.geometry = g
    for (const e of this.edge) e.geometry = g
    this.mesh.position.set(...(m.origin ?? [0, 0, 0]))
  }
  style(color: string, visible: boolean) {
    this.mesh.material.uniforms.uColor.value.set(color)
    this.mesh.visible = visible
  }
  clip(planes: THREE.Plane[]) {
    this.mesh.material.clippingPlanes = planes
    for (const e of this.edge) e.material.clippingPlanes = planes
  }
  dispose() {
    this.mesh.geometry.dispose()
    this.mesh.material.dispose()
    for (const e of this.edge) e.material.dispose()
  }
}
