// 2D の点の印（平らな円。文書 15 の PI1・D4・D20・D21）。
// 注目する点・押した印・点の行・連立の点・極限の点・添えの点を、画面の上の大きさ（CSS の画素）が一定の円で描く。
// ● は中を塗り、○ は中を背景の色にする。どちらも縁は 2 px。拡大・縮小しても大きさは変わらない。
// 3D は今の球のまま（Viewer.ts が 2D のときだけこれを使う）
import * as THREE from 'three'

/** 点 1 つ。p は空間の位置、px は直径（CSS の画素）、color は中の色、ring は縁の色（0xRRGGBB の sRGB） */
export interface FlatDot {
  p: [number, number, number]
  px: number
  filled: boolean
  color: number
  ring: number
}

/**
 * 直径（CSS の画素。D20）: 注目する点・乗った点や押した点・押した印・白丸・点の行（太さの倍率 1）・点の集まり（太さの倍率 1）。
 * 点の集まり（点が DENSE_DOTS 個以上の行。軌道の点群など）は、8 px だと塗りつぶしたかたまりになるので、今の球の見た目に近い 3.5 px。
 * 数万個の点（FINE_DOTS 個以上。分岐図など）は、濃さの模様がつぶれないよう 1.5 px
 */
export const DOT_PX = { poi: 9, active: 12, pick: 12, hole: 11, point: 8, cloud: 3.5, fine: 1.5 } as const
/** この数より点が多い行は、点の集まり（小さく描く。3D の球も、この数から粗い球にしている） */
export const DENSE_DOTS = 1000
/** この数より点が多い行は、もっと小さく描く */
export const FINE_DOTS = 20000

/**
 * 線の太さ（既定 3）から点の印の倍率へ。線を太くした式でも点は 1.25 倍（2D で直径 10 px）まで
 * （前は太さ / 3 をそのままかけ、太さ 6〜9 の数列・累積関数の点が 16〜24 px になっていた。2026-12-18 に利用者と決めた）。
 * 細い線は 0.7 倍まで小さくする。動かせる点の取っ手（15 px）はこれと別
 */
export function dotScaleFor(lineWidth: number): number {
  return Math.min(1.25, Math.max(0.7, lineWidth / 3))
}

/** 点の行の直径（CSS の画素）: 点の数と線の太さの倍率から */
export function pointDotPx(count: number, scale: number): number {
  return (count >= FINE_DOTS ? DOT_PX.fine : count >= DENSE_DOTS ? DOT_PX.cloud : DOT_PX.point) * scale
}
/** 注目する点の色（灰色） */
export const POI_COLOR = 0x8a8f98
/** 縁の太さ（CSS の画素） */
export const RING_PX = 2

/** 0xRRGGBB を 0〜1 の 3 つの数（sRGB のまま）に */
function rgb(hex: number, out: Float32Array, at: number) {
  out[at] = ((hex >> 16) & 255) / 255
  out[at + 1] = ((hex >> 8) & 255) / 255
  out[at + 2] = (hex & 255) / 255
}

/** 点の並びを、描く形のデータの並びにする（three.js を使わない。テストする） */
export function dotAttributes(dots: FlatDot[]): { position: Float32Array; size: Float32Array; filled: Float32Array; color: Float32Array; ring: Float32Array } {
  const n = dots.length
  const position = new Float32Array(3 * n)
  const size = new Float32Array(n)
  const filled = new Float32Array(n)
  const color = new Float32Array(3 * n)
  const ring = new Float32Array(3 * n)
  dots.forEach((d, i) => {
    position.set(d.p, 3 * i)
    size[i] = d.px
    filled[i] = d.filled ? 1 : 0
    rgb(d.color, color, 3 * i)
    rgb(d.ring, ring, 3 * i)
  })
  return { position, size, filled, color, ring }
}

const vertexShader = `
  uniform float uPixelRatio;
  attribute float aSize;
  attribute float aFilled;
  attribute vec3 aColor;
  attribute vec3 aRing;
  varying float vSize;
  varying float vFilled;
  varying vec3 vColor;
  varying vec3 vRing;
  #include <clipping_planes_pars_vertex>
  void main() {
    vSize = aSize * uPixelRatio;
    if (aSize <= 0.0) {
      // 大きさ 0 は描かない（分野ごとの見方の絵の、値の無い点・まだ見せない点）
      gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
      return;
    }
    vFilled = aFilled;
    vColor = aColor;
    vRing = aRing;
    vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
    gl_Position = projectionMatrix * mvPosition;
    // 縁をなめらかにする分、1 画素だけ大きな四角に描く
    gl_PointSize = vSize + 1.0;
    // 2D では、同じ平面上の線よりも手前に描く（白丸と同じ）
    gl_Position.z -= 2e-3 * gl_Position.w;
    #include <clipping_planes_vertex>
  }`

const fragmentShader = `
  uniform float uPixelRatio;
  uniform vec3 uBg;
  varying float vSize;
  varying float vFilled;
  varying vec3 vColor;
  varying vec3 vRing;
  #include <clipping_planes_pars_fragment>
  void main() {
    #include <clipping_planes_fragment>
    // 中心からの距離（描く画素）。四角は vSize + 1 なので、gl_PointCoord を描く画素に直す
    float d = length(gl_PointCoord - 0.5) * (vSize + 1.0);
    float r = 0.5 * vSize;
    float alpha = 1.0 - smoothstep(r - 0.5, r + 0.5, d);
    if (alpha <= 0.0) discard;
    float edge = ${RING_PX.toFixed(1)} * uPixelRatio;
    float t = smoothstep(r - edge - 0.5, r - edge + 0.5, d);
    vec3 inner = mix(uBg, vColor, vFilled);
    vec3 c = mix(inner, vRing, t);
    // 色は sRGB の値で持っているので、線形の値に直してから画面の色空間に直す（線・面の材質と同じ色に見えるように）
    gl_FragColor = vec4(sRGBTransferEOTF(vec4(c, 1.0)).rgb, alpha);
    #include <colorspace_fragment>
  }`

/**
 * 平らな円の点を作る。bg は ○ の中の色（背景）。深さの比べをせず、曲線・領域・GPU の層・画像の層の後に描く。
 * 描く画素の密度（動かしている間に下げる）が変わっても、CSS の画素で同じ大きさになるよう、描く直前に読む
 */
export function makeFlatDots(dots: FlatDot[], bg: THREE.ColorRepresentation, renderOrder = 1e5): THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial> {
  const a = dotAttributes(dots)
  const geo = new THREE.BufferGeometry()
  geo.setAttribute('position', new THREE.BufferAttribute(a.position, 3))
  geo.setAttribute('aSize', new THREE.BufferAttribute(a.size, 1))
  geo.setAttribute('aFilled', new THREE.BufferAttribute(a.filled, 1))
  geo.setAttribute('aColor', new THREE.BufferAttribute(a.color, 3))
  geo.setAttribute('aRing', new THREE.BufferAttribute(a.ring, 3))
  const mat = new THREE.ShaderMaterial({
    uniforms: {
      uPixelRatio: { value: 1 },
      uBg: { value: new THREE.Color(bg) },
    },
    vertexShader,
    fragmentShader,
    transparent: true,
    depthTest: false,
    depthWrite: false,
    clipping: true,
  })
  const pts = new THREE.Points(geo, mat)
  pts.frustumCulled = false
  pts.renderOrder = renderOrder
  pts.raycast = () => {}
  pts.userData.flatDots = true
  pts.onBeforeRender = (renderer) => {
    mat.uniforms.uPixelRatio.value = renderer.getPixelRatio()
  }
  return pts
}

/** index 番目の点の直径（CSS の画素）を変える（乗った・押した点を大きく） */
export function setDotSize(points: THREE.Points, index: number, px: number): void {
  const a = points.geometry.getAttribute('aSize') as THREE.BufferAttribute
  if (index < 0 || index >= a.count) return
  a.setX(index, px)
  a.needsUpdate = true
}

/** すべての点の直径を変える（線の太さの倍率が変わったとき） */
export function setAllDotSizes(points: THREE.Points, px: number): void {
  const a = points.geometry.getAttribute('aSize') as THREE.BufferAttribute
  ;(a.array as Float32Array).fill(px)
  a.needsUpdate = true
}

/** すべての点の中と縁の色を変える（式の色が変わったとき）。色は CSS の色・THREE.Color（sRGB の 0xRRGGBB に直す） */
export function setAllDotColors(points: THREE.Points, color: THREE.ColorRepresentation, ring: THREE.ColorRepresentation = color): void {
  const hex = new THREE.Color(color).getHex()
  const ringHex = new THREE.Color(ring).getHex()
  for (const [name, h] of [['aColor', hex], ['aRing', ringHex]] as const) {
    const a = points.geometry.getAttribute(name) as THREE.BufferAttribute
    const arr = a.array as Float32Array
    for (let i = 0; i < a.count; i++) rgb(h, arr, 3 * i)
    a.needsUpdate = true
  }
}

/** 点の様子（確かめる用。`?framestats` の window.__flatDots）: 点の数・直径（CSS の画素）・● の数 */
export function flatDotsInfo(points: THREE.Points): { n: number; px: number[]; filled: number } {
  const size = points.geometry.getAttribute('aSize') as THREE.BufferAttribute
  const filled = points.geometry.getAttribute('aFilled') as THREE.BufferAttribute
  let nFilled = 0
  for (let i = 0; i < filled.count; i++) if (filled.getX(i) > 0.5) nFilled++
  return { n: size.count, px: [...new Set(Array.from(size.array as Float32Array))].sort((a, b) => a - b), filled: nFilled }
}
