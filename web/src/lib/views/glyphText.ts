// 図の中の字（文書 25 の札・矢印の字・マスの数）。1 字ずつの絵をまとめた 1 枚の画像から、字ごとの四角形を 1 回の描画で並べる
// （札ごとにスプライトを作ると、数千個のマスの数で重くなる）。大きさは画面の画素で決める（拡大しても同じ）。マスの数だけは、
// マスの大きさに合わせて縮み、マスが小さいときは消える（シェーダーの中で決めるので、拡大・縮小で作り直さない）。
// WebGL の中で描くので、グラフの一覧の小さな絵にも入る
import * as THREE from 'three'
import type { Thin } from './labelRuns'
import type { Rgb } from './sceneColors'

export interface TextRun {
  text: string
  /** 置く点（図形の座標） */
  at: readonly [number, number, number]
  /** 点からのずれ（CSS の画素。右・上が正） */
  dx?: number
  dy?: number
  /** 横のそろえ: −1 は点から右へ、0 は真ん中、1 は点から左へ */
  align?: -1 | 0 | 1
  color: Rgb
  /** 縁取り（背景の色） */
  halo?: boolean
  /** 字の大きさ（CSS の画素） */
  px: number
  /** マスの大きさ（図形の座標）。あれば、字はマスに入る大きさまで（px は上限）。8 px より小さくなるマスでは出さない */
  cell?: readonly [number, number]
  /** 等間隔の並びの 1 つ（行・列の番号）。画面で隣と重なるときは、2 個・4 個…おきに間引く */
  thin?: Thin | null
}

const FONT_PX = 40
const CELL = 64
const SIZE = 1024
const FONT = `600 ${FONT_PX}px ui-sans-serif, system-ui, sans-serif`

/** 字の絵の 1 枚（赤 = 字、緑 = 縁取り）。全部の図で 1 つを使い回す */
class Atlas {
  private readonly canvas = document.createElement('canvas')
  private readonly ctx: CanvasRenderingContext2D
  private readonly glyphs = new Map<string, { u: number; v: number; w: number }>()
  private rows = SIZE / CELL
  readonly texture: THREE.CanvasTexture

  constructor() {
    this.canvas.width = this.canvas.height = SIZE
    this.ctx = this.canvas.getContext('2d', { willReadFrequently: false })!
    this.texture = this.fresh()
  }

  private fresh(): THREE.CanvasTexture {
    const t = new THREE.CanvasTexture(this.canvas)
    t.flipY = false
    t.colorSpace = THREE.NoColorSpace
    t.minFilter = THREE.LinearMipmapLinearFilter
    t.anisotropy = 4
    return t
  }

  /** 字の、画像の中の左上のマス（列・行）と、幅（字の大きさを 1 として） */
  get(ch: string): { u: number; v: number; w: number } {
    let g = this.glyphs.get(ch)
    if (g) return g
    // 入りきらなくなったら初めから使い直す（256 種類。前の字は、次に置くときに書き直される）
    if (this.glyphs.size >= this.rows * this.rows) {
      this.glyphs.clear()
      this.ctx.clearRect(0, 0, SIZE, SIZE)
      this.generation++
    }
    const k = this.glyphs.size
    const [u, v] = [k % this.rows, Math.floor(k / this.rows)]
    const c = this.ctx
    c.font = FONT
    c.textBaseline = 'middle'
    c.textAlign = 'center'
    c.lineJoin = 'round'
    c.lineWidth = 9
    const w = Math.min(c.measureText(ch).width / FONT_PX, (CELL - 4) / FONT_PX)
    c.save()
    c.beginPath()
    c.rect(u * CELL, v * CELL, CELL, CELL)
    c.clip()
    c.globalCompositeOperation = 'lighter'
    c.fillStyle = '#000'
    c.fillRect(u * CELL, v * CELL, CELL, CELL)
    c.strokeStyle = '#0f0'
    c.strokeText(ch, (u + 0.5) * CELL, (v + 0.53) * CELL)
    c.fillStyle = '#f00'
    c.fillText(ch, (u + 0.5) * CELL, (v + 0.53) * CELL)
    c.restore()
    g = { u, v, w }
    this.glyphs.set(ch, g)
    this.texture.needsUpdate = true
    return g
  }

  /** 画像を初めから書き直した回数（変わったら、前に置いた字は置き直す） */
  generation = 0
}

let shared: Atlas | null = null
const atlas = () => (shared ??= new Atlas())

const segmenter = typeof Intl !== 'undefined' && 'Segmenter' in Intl ? new Intl.Segmenter() : null
/** 見た目の 1 字ずつ（x̄・f⁻¹ の重ねる記号を離さない） */
const letters = (text: string): string[] => (segmenter ? Array.from(segmenter.segment(text), (s) => s.segment) : [...text])

const vertexShader = /* glsl */ `
attribute vec3 aAt;
attribute vec4 aBox;  // 字の四角の左下（字の大きさ = 1）と、点からのずれ（CSS の画素）
attribute vec4 aFit;  // マスの大きさ・字の並びの幅（字の大きさ = 1）・字の大きさ（CSS の画素）
attribute vec4 aColor; // sRGB と、縁取りの濃さ
attribute vec2 aGlyph; // 画像の中のマス
attribute vec4 aThin;  // 並びの隣までの間隔（図形の座標。0, 0 なら並びでない）・並びの中の番号・いちばん長い字の幅（字の大きさ = 1）
uniform vec2 uView;
varying vec2 vUv;
varying vec4 vColor;
#include <clipping_planes_pars_vertex>
void main() {
  vUv = (aGlyph + vec2(position.x, 1.0 - position.y)) / ${(SIZE / CELL).toFixed(1)};
  vColor = aColor;
  vec4 mvPosition = modelViewMatrix * vec4(aAt, 1.0);
  vec4 c = projectionMatrix * mvPosition;
  float font = aFit.w;
  if (aFit.x > 0.0) {
    vec4 cx = projectionMatrix * modelViewMatrix * vec4(aAt + vec3(aFit.x, 0.0, 0.0), 1.0);
    vec4 cy = projectionMatrix * modelViewMatrix * vec4(aAt + vec3(0.0, aFit.y, 0.0), 1.0);
    float w = length((cx.xy / cx.w - c.xy / c.w) * 0.5 * uView);
    float h = length((cy.xy / cy.w - c.xy / c.w) * 0.5 * uView);
    font = min(font, min(0.62 * h, 0.84 * w / max(aFit.z, 0.7)));
    if (font < 8.0) font = 0.0;
  }
  if (aThin.x + aThin.y > 0.0) {
    vec4 n = projectionMatrix * modelViewMatrix * vec4(aAt + vec3(aThin.xy, 0.0), 1.0);
    vec2 gap = max(abs((n.xy / n.w - c.xy / c.w) * 0.5 * uView), vec2(1e-4));
    float every = min((aThin.w * font + 5.0) / gap.x, 1.1 * font / gap.y);
    if (every > 1.0 && mod(aThin.z + 0.5, exp2(ceil(log2(every)))) > 1.0) font = 0.0;
  }
  vec2 px = aBox.zw + (aBox.xy + position.xy * ${(CELL / FONT_PX).toFixed(4)}) * font;
  gl_Position = font > 0.0 && c.w > 0.0 ? c + vec4(2.0 * px / uView * c.w, 0.0, 0.0) : vec4(2.0, 2.0, 2.0, 1.0);
  #include <clipping_planes_vertex>
}`

const fragmentShader = /* glsl */ `
uniform sampler2D uAtlas;
uniform vec3 uHalo;
uniform bool uBack;
varying vec2 vUv;
varying vec4 vColor;
#include <clipping_planes_pars_fragment>
void main() {
  #include <clipping_planes_fragment>
  vec4 t = texture2D(uAtlas, vUv);
  float a = uBack ? t.g * vColor.a : t.r;
  if (a < 0.02) discard;
  vec3 c = uBack ? uHalo : sRGBTransferEOTF(vec4(vColor.rgb, 1.0)).rgb;
  gl_FragColor = vec4(c, a);
  #include <colorspace_fragment>
}`

/** 字の並びの 1 組（縁取り → 字の順に 2 回描く） */
export class GlyphText {
  readonly group = new THREE.Group()
  private readonly meshes: THREE.Mesh<THREE.InstancedBufferGeometry, THREE.ShaderMaterial>[]
  private readonly view = { value: new THREE.Vector2(1, 1) }
  private readonly halo = { value: new THREE.Color() }
  private geometry = new THREE.InstancedBufferGeometry()
  private room = 0
  private runs: TextRun[] = []
  private generation = 0

  constructor(clip: THREE.Plane[], order: number) {
    this.meshes = [true, false].map((back, k) => {
      const mat = new THREE.ShaderMaterial({
        uniforms: { uAtlas: { value: atlas().texture }, uView: this.view, uHalo: this.halo, uBack: { value: back } },
        vertexShader,
        fragmentShader,
        transparent: true,
        depthTest: false,
        depthWrite: false,
        clipping: true,
        clippingPlanes: clip,
        side: THREE.DoubleSide,
      })
      const mesh = new THREE.Mesh(this.geometry, mat)
      mesh.frustumCulled = false
      mesh.raycast = () => {}
      mesh.renderOrder = order + k
      const size = new THREE.Vector2()
      mesh.onBeforeRender = (renderer) => {
        renderer.getSize(size)
        this.view.value.copy(size)
      }
      this.group.add(mesh)
      return mesh
    })
  }

  /** 並べる字を置き換える */
  set(runs: TextRun[], halo: THREE.ColorRepresentation): void {
    this.runs = runs
    this.halo.value.set(halo)
    const a = atlas()
    let glyphs: { run: TextRun; x: number; w: number; g: { u: number; v: number; w: number } }[] = []
    // 途中で画像を書き直したら、初めから置き直す（1 回だけ。256 種類を超える字は前の字が化けるが、止まらない）
    for (let pass = 0; pass < 2; pass++) {
      const before = a.generation
      glyphs = []
      for (const run of runs) {
        if (!run.at.every(Number.isFinite)) continue
        const gs = letters(run.text).map((ch) => a.get(ch))
        const w = gs.reduce((s, g) => s + g.w, 0)
        let x = -((run.align ?? 0) + 1) * 0.5 * w
        for (const g of gs) {
          if (g.w > 0) glyphs.push({ run, x: x + g.w / 2, w, g })
          x += g.w
        }
      }
      if (a.generation === before) break
    }
    this.generation = a.generation
    // 並びの字の幅は、上で置いた字の幅から（同じ字を何度も足さない）
    const widths = new Map(glyphs.map(({ run, w }) => [run.text, w]))
    const width = (text: string) => widths.get(text) ?? 0
    const n = glyphs.length
    if (n > this.room || this.room === 0) this.grow(Math.max(16, Math.ceil(n * 1.25)))
    const at = (name: string) => this.geometry.getAttribute(name) as THREE.InstancedBufferAttribute
    const half = CELL / FONT_PX / 2
    glyphs.forEach(({ run, x, w, g }, k) => {
      at('aAt').setXYZ(k, run.at[0], run.at[1], run.at[2])
      at('aBox').setXYZW(k, x - half, -half, run.dx ?? 0, run.dy ?? 0)
      at('aFit').setXYZW(k, run.cell?.[0] ?? 0, run.cell?.[1] ?? 0, w, run.px)
      at('aColor').setXYZW(k, run.color[0], run.color[1], run.color[2], run.halo ? 1 : 0)
      at('aGlyph').setXY(k, g.u, g.v)
      const t = run.thin
      at('aThin').setXYZW(k, t?.gap[0] ?? 0, t?.gap[1] ?? 0, t?.k ?? 0, t ? width(t.widest) : 0)
    })
    for (const name of ['aAt', 'aBox', 'aFit', 'aColor', 'aGlyph', 'aThin']) at(name).needsUpdate = true
    this.geometry.instanceCount = n
    this.group.visible = n > 0
  }

  /** ほかの図の字で画像が書き直されていたら、置き直す */
  refresh(): void {
    if (this.runs.length > 0 && this.generation !== atlas().generation) this.set(this.runs, this.halo.value.clone())
  }

  private grow(room: number): void {
    this.geometry.dispose()
    const g = new THREE.InstancedBufferGeometry()
    g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0]), 3))
    g.setIndex([0, 1, 2, 0, 2, 3])
    for (const [name, size] of [['aAt', 3], ['aBox', 4], ['aFit', 4], ['aColor', 4], ['aGlyph', 2], ['aThin', 4]] as const) {
      const attr = new THREE.InstancedBufferAttribute(new Float32Array(size * room), size)
      attr.setUsage(THREE.DynamicDrawUsage)
      g.setAttribute(name, attr)
    }
    this.geometry = g
    this.room = room
    for (const m of this.meshes) m.geometry = g
  }

  setClipping(planes: THREE.Plane[]): void {
    for (const m of this.meshes) m.material.clippingPlanes = planes
  }

  /** 形を捨てる（材質は呼ぶ側が描いた後で捨てる） */
  dispose(): THREE.Material[] {
    this.geometry.dispose()
    return this.meshes.map((m) => m.material)
  }
}
