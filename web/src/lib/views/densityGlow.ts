// 点の集まりの濃さの図（分岐図など。文書 33 の TI10）。1 画素に重なった点の数を GPU で足し合わせ、対数の明るさと色にする。
// 描くのは画面いっぱいの四角形 1 枚で、その直前に、点を半精度の画像へ足し合わせておく（点・視点が前と同じなら、その画像を使い回す）。
//
// - 点は等間隔の列の上にある。列の向きには列の間隔まで広げた三角形の重みで置くので、拡大して列が離れても縦縞にならない
//   （重みの和はどの画素でも同じ）。もう 1 つの向きは 1 画素ぶんだけ
// - 計算エンジンが渡す線（周期の枝・帯の中の濃い筋。頂点ごとの明るさつき）も、同じ画像に足す。拡大しても点々にならない
// - 色は行の色から作る: 薄い所は色相をずらした淡い色、濃い所は明るい背景なら深い色・暗い背景なら白に近い色。まわりに薄い光
import * as THREE from 'three'
import type { Rgb } from './sceneColors'

/** 明るさの曲線: 平らにならした濃さ（1 画面の高さに散らばったとき 1）から 0〜1 へ */
export function densityTone(relative: number, peak: number): number {
  return Math.min(1, Math.log1p(2 * Math.max(0, relative)) / Math.log1p(2 * Math.max(1, peak))) ** 0.62
}

const hsl = (c: Rgb) => new THREE.Color(...c).getHSL({ h: 0, s: 0, l: 0 }, THREE.LinearSRGBColorSpace)

/** 行の色と背景から、淡い所・中ほど・濃い所の色（sRGB の 0〜1） */
export function densityColors(row: Rgb, background: Rgb): [Rgb, Rgb, Rgb] {
  const { h, s } = hsl(row)
  const dark = 0.2126 * background[0] + 0.7152 * background[1] + 0.0722 * background[2] < 0.4
  // 灰色の行は色相が無いので、ずらさない
  const vivid = s < 0.08 ? 0 : Math.max(0.55, s)
  const at = (shift: number, sat: number, l: number): Rgb => {
    const c = new THREE.Color().setHSL((h + shift + 1) % 1, Math.min(1, sat), l, THREE.LinearSRGBColorSpace)
    return [c.r, c.g, c.b]
  }
  return dark ? [at(0.06, vivid, 0.34), at(-0.02, vivid * 1.15, 0.6), at(-0.12, vivid, 0.94)] : [at(-0.09, vivid, 0.62), at(0, vivid * 1.1, 0.46), at(0.12, vivid, 0.17)]
}

const splatVertex = `
  uniform vec2 uView;
  uniform vec2 uGap;
  uniform float uDot;
  varying vec2 vHalf;
  varying float vSize;
  varying float vWeight;
  #include <clipping_planes_pars_vertex>
  void main() {
    vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
    gl_Position = projectionMatrix * mvPosition;
    // 列の間隔（画素）。列の向きは、その間隔まで広げた三角形の重み
    vec2 gap = 0.5 / gl_Position.w * uView * vec2(length((projectionMatrix * modelViewMatrix * vec4(uGap.x, 0.0, 0.0, 0.0)).xy), length((projectionMatrix * modelViewMatrix * vec4(0.0, uGap.y, 0.0, 0.0)).xy));
    vHalf = clamp(gap, vec2(uDot), vec2(24.0));
    vWeight = (gap.x > 0.0 ? gap.x / vHalf.x : 1.0 / vHalf.x) * (gap.y > 0.0 ? gap.y / vHalf.y : 1.0 / vHalf.y);
    vSize = 2.0 * max(vHalf.x, vHalf.y) + 1.0;
    gl_PointSize = vSize;
    #include <clipping_planes_vertex>
  }`

const splatFragment = `
  varying vec2 vHalf;
  varying float vSize;
  varying float vWeight;
  #include <clipping_planes_pars_fragment>
  void main() {
    #include <clipping_planes_fragment>
    vec2 d = abs((gl_PointCoord - 0.5) * vSize);
    vec2 w = max(vec2(0.0), 1.0 - d / vHalf);
    if (w.x * w.y <= 0.0) discard;
    gl_FragColor = vec4(w.x * w.y * vWeight, 0.0, 0.0, 1.0);
  }`

/** 線 1 本 = 四角形 1 枚（端の 2 点と、その明るさ）。断面は点と同じ三角形の重み */
const strokeVertex = `
  attribute vec3 start;
  attribute vec3 to;
  attribute vec2 light;
  uniform vec2 uView;
  uniform float uDot;
  uniform float uEach;
  varying float vSide;
  varying float vLight;
  #include <clipping_planes_pars_vertex>
  void main() {
    mat4 m = projectionMatrix * modelViewMatrix;
    vec4 a = m * vec4(start, 1.0);
    vec4 b = m * vec4(to, 1.0);
    vec2 along = (b.xy / b.w - a.xy / a.w) * uView;
    float len = length(along);
    vec2 n = len > 0.0 ? vec2(-along.y, along.x) / len : vec2(0.0, 1.0);
    vec4 mvPosition = modelViewMatrix * vec4(position.x < 0.5 ? start : to, 1.0);
    gl_Position = projectionMatrix * mvPosition;
    gl_Position.xy += 2.0 * n * position.y * uDot / uView * gl_Position.w;
    vSide = position.y;
    vLight = (position.x < 0.5 ? light.x : light.y) * uEach / uDot;
    #include <clipping_planes_vertex>
  }`

const strokeFragment = `
  varying float vSide;
  varying float vLight;
  #include <clipping_planes_pars_fragment>
  void main() {
    #include <clipping_planes_fragment>
    gl_FragColor = vec4(vLight * (1.0 - abs(vSide)), 0.0, 0.0, 1.0);
  }`

/** 折れ線（切れ目は NaN）を、線分ごとの [始点, 終点, 明るさ 2 つ] に */
export function strokeSegments(points: ArrayLike<number>, light: ArrayLike<number>): Float32Array {
  const n = Math.floor(points.length / 3)
  const joined = (k: number) => Number.isFinite(points[3 * k]) && Number.isFinite(points[3 * k + 3])
  let count = 0
  for (let k = 0; k + 1 < n; k++) if (joined(k)) count++
  const out = new Float32Array(8 * count)
  let at = 0
  for (let k = 0; k + 1 < n; k++) {
    if (!joined(k)) continue
    for (let j = 0; j < 6; j++) out[at + j] = points[3 * k + j]
    out[at + 6] = light[k]
    out[at + 7] = light[k + 1]
    at += 8
  }
  return out
}

/** まばらに散った点だけを抜き出す（同じ所を何度も通る線・縁と、そのすぐ隣は 0）。これをならした霧を、くっきりした線の下に敷く */
const loneFragment = `
  uniform sampler2D uSum;
  uniform float uSingle;
  uniform float uHalf;
  void main() {
    ivec2 at = ivec2(gl_FragCoord.xy);
    ivec2 last = textureSize(uSum, 0) - 1;
    int reach = int(ceil(uHalf));
    float top = 0.0;
    for (int i = -reach; i <= reach; i++)
      for (int j = -reach; j <= reach; j++) top = max(top, texelFetch(uSum, clamp(at + ivec2(i, j), ivec2(0), last), 0).r);
    float line = smoothstep(1.6 * uSingle + 0.6, 1.6 * uSingle + 2.4, top * uHalf);
    gl_FragColor = vec4(texelFetch(uSum, at, 0).r * (1.0 - line), 0.0, 0.0, 1.0);
  }`

const showFragment = `
  uniform sampler2D uSum;
  uniform sampler2D uLone;
  uniform vec4 uPort;
  uniform float uScale;
  uniform float uPeak;
  uniform float uOpacity;
  uniform float uDark;
  uniform float uFog;
  uniform float uLevel;
  uniform vec3 uLow;
  uniform vec3 uMid;
  uniform vec3 uHigh;
  float tone(float d) {
    return pow(min(1.0, log(1.0 + 2.0 * d) / log(1.0 + 2.0 * uPeak)), 0.62);
  }
  // 縮めた画像を、隣の画素と重ねてなめらかに読む（1 点だけ読むと、光が四角く見える）
  float soft(sampler2D map, vec2 uv, float level) {
    vec2 px = exp2(level) / uPort.zw;
    float s = 0.0;
    for (int i = -2; i <= 2; i++)
      for (int j = -2; j <= 2; j++)
        s += exp(-0.55 * float(i * i + j * j)) * textureLod(map, uv + px * vec2(float(i), float(j)) * 0.9, level).r;
    return s / 5.65;
  }
  void main() {
    vec2 uv = (gl_FragCoord.xy - uPort.xy) / uPort.zw;
    // まばらに散った点は、周りとならして霧にする（拡大したとき粒にならないように）
    float sharp = texture2D(uSum, uv).r;
    if (uFog > 0.0) sharp += uFog * (soft(uLone, uv, uLevel) - texture2D(uLone, uv).r);
    float wide = soft(uSum, uv, 3.0);
    float t = tone(max(0.0, sharp) * uScale);
    // 何度も通る枝は濃く、一様に散った所は淡く
    t = mix(0.78 * t, t, smoothstep(0.35, 0.75, t));
    // まわりの薄い光（ぼかした濃さ）
    float halo = tone((soft(uSum, uv, 1.5) + wide) * 0.5 * uScale);
    vec3 c = t < 0.5 ? mix(uLow, uMid, 2.0 * t) : mix(uMid, uHigh, 2.0 * t - 1.0);
    float a = smoothstep(0.0, 0.55, t);
    float g = (uDark > 0.5 ? 0.3 : 0.16) * halo;
    float alpha = a + (1.0 - a) * g;
    if (alpha <= 0.002) discard;
    c = mix(mix(uLow, uMid, halo), c, a / alpha);
    gl_FragColor = vec4(sRGBTransferEOTF(vec4(c, 1.0)).rgb, alpha * uOpacity);
    #include <colorspace_fragment>
  }`

const sumTarget = () =>
  new THREE.WebGLRenderTarget(1, 1, {
    type: THREE.HalfFloatType, format: THREE.RedFormat, depthBuffer: false, generateMipmaps: true,
    minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter,
  })

export class DensityGlow {
  /** 画面いっぱいの四角形（図の絵に入れるのはこれだけ） */
  readonly quad: THREE.Mesh<THREE.BufferGeometry, THREE.ShaderMaterial>
  private readonly points: THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial>
  private readonly scene = new THREE.Scene()
  private readonly sum = sumTarget()
  private readonly lone = sumTarget()
  private readonly pick = new THREE.Mesh(
    new THREE.PlaneGeometry(2, 2),
    new THREE.ShaderMaterial({
      uniforms: { uSum: { value: this.sum.texture }, uSingle: { value: 1 }, uHalf: { value: 1 } },
      vertexShader: 'void main() { gl_Position = vec4(position.xy, 0.0, 1.0); }',
      fragmentShader: loneFragment, depthTest: false, depthWrite: false,
    }),
  )
  /** 画像を作ったときの点と視点（同じなら作り直さない） */
  private made = ''
  private turn = 0
  private from = 0
  private count: number
  private scale = 1
  private tall = 1

  private readonly columns: number
  private readonly total: number
  private readonly strokes: THREE.Mesh<THREE.InstancedBufferGeometry, THREE.ShaderMaterial> | null = null

  /** gap は [横の列の間隔, 縦の列の間隔, 列の数]（SceneLayer.density） */
  constructor(points: Float32Array, gap: readonly [number, number, number], clip: THREE.Plane[], lines: { points: ArrayLike<number>; light: ArrayLike<number> } | null = null) {
    this.columns = Math.max(1, gap[2])
    this.count = this.total = points.length / 3
    const geo = new THREE.BufferGeometry()
    geo.setAttribute('position', new THREE.BufferAttribute(points, 3))
    const splat = new THREE.ShaderMaterial({
      uniforms: { uView: { value: new THREE.Vector2() }, uGap: { value: new THREE.Vector2(gap[0], gap[1]) }, uDot: { value: 1 } },
      vertexShader: splatVertex, fragmentShader: splatFragment,
      blending: THREE.CustomBlending, blendEquation: THREE.AddEquation, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor,
      transparent: true, depthTest: false, depthWrite: false, clipping: true, clippingPlanes: clip,
    })
    this.points = new THREE.Points(geo, splat)
    this.points.frustumCulled = this.pick.frustumCulled = false
    this.points.matrixAutoUpdate = this.points.matrixWorldAutoUpdate = false
    this.scene.matrixWorldAutoUpdate = false
    this.scene.add(this.points)
    if (lines) {
      const cells = new THREE.InstancedInterleavedBuffer(strokeSegments(lines.points, lines.light), 8)
      const quad = new THREE.InstancedBufferGeometry()
      quad.setAttribute('position', new THREE.BufferAttribute(new Float32Array([0, -1, 0, 1, -1, 0, 1, 1, 0, 0, 1, 0]), 3))
      quad.setIndex([0, 1, 2, 0, 2, 3])
      quad.setAttribute('start', new THREE.InterleavedBufferAttribute(cells, 3, 0))
      quad.setAttribute('to', new THREE.InterleavedBufferAttribute(cells, 3, 3))
      quad.setAttribute('light', new THREE.InterleavedBufferAttribute(cells, 2, 6))
      quad.instanceCount = cells.count
      this.strokes = new THREE.Mesh(quad, new THREE.ShaderMaterial({
        uniforms: { uView: { value: new THREE.Vector2() }, uDot: { value: 1 }, uEach: { value: 1 } },
        vertexShader: strokeVertex, fragmentShader: strokeFragment, side: THREE.DoubleSide,
        blending: THREE.CustomBlending, blendEquation: THREE.AddEquation, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor,
        transparent: true, depthTest: false, depthWrite: false, clipping: true, clippingPlanes: clip,
      }))
      this.strokes.frustumCulled = this.strokes.matrixAutoUpdate = this.strokes.matrixWorldAutoUpdate = false
      this.scene.add(this.strokes)
    }
    const show = new THREE.ShaderMaterial({
      uniforms: {
        uSum: { value: this.sum.texture }, uPort: { value: new THREE.Vector4() }, uScale: { value: 1 }, uPeak: { value: 1 }, uOpacity: { value: 1 }, uDark: { value: 0 },
        uLone: { value: this.lone.texture }, uFog: { value: 0 }, uLevel: { value: 1 },
        uLow: { value: new THREE.Vector3() }, uMid: { value: new THREE.Vector3() }, uHigh: { value: new THREE.Vector3() },
      },
      vertexShader: 'void main() { gl_Position = vec4(position.xy, 0.0, 1.0); }',
      fragmentShader: showFragment,
      transparent: true, depthTest: false, depthWrite: false,
    })
    this.quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2) as THREE.BufferGeometry, show)
    this.quad.onBeforeRender = (renderer, _scene, camera) => this.gather(renderer, camera)
  }

  /** from 番目から count 個の点を見せる（番号のスライダー）。moved は座標も変わった */
  show(from: number, count: number, moved: boolean): void {
    this.from = from
    this.count = count
    this.points.geometry.setDrawRange(from, count)
    // 線は、番号を終わりまで見せているときだけ（途中の番号では、点がまだそこまで来ていない）
    if (this.strokes) this.strokes.visible = from === 0 && count >= this.total
    if (moved) this.points.geometry.getAttribute('position').needsUpdate = true
    this.turn++
  }

  height(h: number): void {
    this.tall = Math.max(1, h)
  }

  style(row: Rgb, background: Rgb, opacity: number, dot: number, h: number): void {
    const u = this.quad.material.uniforms
    const [low, mid, high] = densityColors(row, background)
    u.uLow.value.set(...low)
    u.uMid.value.set(...mid)
    u.uHigh.value.set(...high)
    u.uDark.value = 0.2126 * background[0] + 0.7152 * background[1] + 0.0722 * background[2] < 0.4 ? 1 : 0
    u.uOpacity.value = opacity
    this.scale = dot
    this.height(h)
    this.turn++
  }

  /** 四角形を描く直前: 点を足し合わせた画像を、今の視点・大きさで作る */
  private gather(renderer: THREE.WebGLRenderer, camera: THREE.Camera): void {
    const u = this.quad.material.uniforms
    const port = renderer.getCurrentViewport(u.uPort.value as THREE.Vector4)
    const [w, h] = [Math.max(1, Math.round(port.z)), Math.max(1, Math.round(port.w))]
    // 1 列に見えている点の数の平均で割って、項の数・拡大によらない明るさにする
    const each = Math.max(1, this.count / this.columns)
    u.uScale.value = h / each
    u.uPeak.value = h
    const key = [this.turn, w, h, ...camera.projectionMatrix.elements, ...camera.matrixWorldInverse.elements, ...this.quad.matrixWorld.elements].join()
    if (key === this.made) return
    this.made = key
    if (this.sum.width !== w || this.sum.height !== h) {
      this.sum.setSize(w, h)
      this.lone.setSize(w, h)
    }
    const p = this.points
    p.matrixWorld.copy(this.quad.matrixWorld)
    p.material.uniforms.uView.value.set(w, h)
    const dot = Math.max(1, (h / this.tall) * 1.4 * this.scale)
    p.material.uniforms.uDot.value = dot
    if (this.strokes) {
      this.strokes.matrixWorld.copy(this.quad.matrixWorld)
      this.strokes.material.uniforms.uView.value.set(w, h)
      this.strokes.material.uniforms.uDot.value = dot
      this.strokes.material.uniforms.uEach.value = each
    }
    // 点 1 個が自分の列に占める重み（splatVertex の vWeight と同じ）と、霧にするか（1 列の点が少ない図は、線がぼけるのでしない）
    const [zero, one] = [new THREE.Vector3(), new THREE.Vector3(...(p.material.uniforms.uGap.value as THREE.Vector2).toArray(), 0)]
    for (const v of [zero, one]) v.applyMatrix4(p.matrixWorld).project(camera)
    const gap = Math.max((Math.abs(one.x - zero.x) * w) / 2, (Math.abs(one.y - zero.y) * h) / 2)
    this.pick.material.uniforms.uSingle.value = Math.min(1, gap / dot)
    this.pick.material.uniforms.uHalf.value = Math.min(4, dot)
    u.uFog.value = THREE.MathUtils.smoothstep(each, 8, 24)
    // ならす広さ: 30 個ほどの点が入るくらい（まばらなほど広く）
    u.uLevel.value = Math.min(4, Math.max(0, 0.5 * Math.log2((5 * h * Math.max(gap, 1e-6)) / each)))
    const [target, auto, alpha] = [renderer.getRenderTarget(), renderer.autoClear, renderer.getClearAlpha()]
    const color = renderer.getClearColor(new THREE.Color())
    const face = renderer.getActiveCubeFace()
    const level = renderer.getActiveMipmapLevel()
    renderer.setRenderTarget(this.sum)
    renderer.setClearColor(0x000000, 0)
    renderer.autoClear = true
    renderer.render(this.scene, camera)
    if (u.uFog.value > 0) {
      renderer.setRenderTarget(this.lone)
      renderer.render(this.pick, camera)
    }
    renderer.autoClear = auto
    renderer.setClearColor(color, alpha)
    renderer.setRenderTarget(target, face, level)
  }

  dispose(): void {
    this.points.geometry.dispose()
    this.points.material.dispose()
    this.strokes?.geometry.dispose()
    this.strokes?.material.dispose()
    this.quad.geometry.dispose()
    this.sum.dispose()
    this.lone.dispose()
    this.pick.geometry.dispose()
    this.pick.material.dispose()
  }
}
