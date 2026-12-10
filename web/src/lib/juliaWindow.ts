/**
 * マンデルブロ集合の点 c のジュリア集合の小窓（文書 3 docs/plan-fractal-hyperbolic.md の F4）。
 *
 * マンデルブロ集合は、ジュリア集合の地図。マンデルブロ集合の形の脱出時間の行（初項が座標を使わず、規則が座標を使う）の 1 点 c ごとに、
 * 同じ規則で「c を決めて、初項 z₀ を画素ごとに変えた図」（ジュリア集合 J_c）がある。2D 表示の右下の小窓に J_c を描く。
 *
 * - GLSL は元の行の脱出時間の図（F2）と同じもので、材質だけ #define F_JULIA（fractalMaterial.ts）。c は uniform の uJulia だけで変わり、GLSL を作り直さない
 * - 回数の上限 N・脱出半径 R・次数・スライダー・色（周期・ずれ・内側の色）は、元の行の材質の uniform を描くたびに写す（元の行と同じ）
 * - Viewer が本体を描いた後に setViewport・setScissor で小窓の所だけに描く（SL7 の隅の図 sliceInset.ts と同じ形）
 * - 小窓の表示範囲は既定で [−2, 2] × [−1.5, 1.5]（縦は小窓の縦横の比）。小窓の中のホイールで拡大縮小・ダブルクリックで戻す（App が DOM の枠で受ける）
 *
 * three.js を使わない部分（juliaSize・zoomJuliaView・juliaRange）は juliaWindow.test.ts で確かめる
 */
import * as THREE from 'three'

import { fractalMaterial, type FractalInfo, type FractalUniforms } from './fractalMaterial.ts'

/** 小窓の大きさ（CSS px）。狭い画面では小さく */
export const JULIA_SIZE = { w: 240, h: 180 } as const
export const JULIA_SIZE_NARROW = { w: 160, h: 120 } as const
/** 画面の右下の端からの間（CSS px。SL7 の隅の図と同じ） */
export const JULIA_MARGIN = 8
/** 小窓の既定の表示範囲の横の幅の半分（[−2, 2]） */
export const JULIA_HALF = 2
/** 拡大縮小の範囲（横の幅の半分） */
export const JULIA_HALF_MIN = 1e-5
export const JULIA_HALF_MAX = 1e3
/** 追従を始める前の c（うさぎ。Douady の兎） */
export const JULIA_START_C: readonly [number, number] = [-0.123, 0.745]

/** 小窓の表示範囲: 中心と、横の幅の半分（縦は小窓の縦横の比） */
export interface JuliaView {
  cx: number
  cy: number
  half: number
}

export const JULIA_DEFAULT_VIEW: JuliaView = { cx: 0, cy: 0, half: JULIA_HALF }

/** 小窓の大きさ（CSS px） */
export function juliaSize(narrow: boolean): { w: number; h: number } {
  return narrow ? { ...JULIA_SIZE_NARROW } : { ...JULIA_SIZE }
}

/** 小窓の表示範囲 [x₀, x₁, y₀, y₁]（w × h の小窓） */
export function juliaRange(v: JuliaView, w: number, h: number): [number, number, number, number] {
  const hy = (v.half * h) / Math.max(w, 1)
  return [v.cx - v.half, v.cx + v.half, v.cy - hy, v.cy + hy]
}

/**
 * ホイールで拡大縮小した表示範囲。factor > 1 で広げる（縮小）。(fx, fy) はカーソルの位置の小窓の中の割合
 * （左下が (0, 0)、右上が (1, 1)）で、その点の座標は動かさない。幅の半分は JULIA_HALF_MIN〜JULIA_HALF_MAX
 */
export function zoomJuliaView(v: JuliaView, factor: number, fx: number, fy: number, w: number, h: number): JuliaView {
  const half = Math.min(JULIA_HALF_MAX, Math.max(JULIA_HALF_MIN, v.half * factor))
  const k = half / v.half
  const [x0, x1, y0, y1] = juliaRange(v, w, h)
  const px = x0 + fx * (x1 - x0)
  const py = y0 + fy * (y1 - y0)
  return { cx: px + (v.cx - px) * k, cy: py + (v.cy - py) * k, half }
}

/** 元の行の材質から小窓へ写す uniform（回数の上限・脱出半径・次数・スライダー・色） */
/** 元の行の材質から小窓へ写す uniform（名前は fractalMaterial の uniform と同じでないと、写すときに止まる。テストで確かめる） */
export const JULIA_COPIED = [
  'uMaxIter', 'uR', 'uDegree', 'uParam', 'uPeriod', 'uShift', 'uFade',
  // 色（文書 3 の F8）: 配色の表は元の行のテクスチャをそのまま使う
  'uPalTex', 'uOuter', 'uInner', 'uSpeed', 'uRegions', 'uMapBits', 'uLevels', 'uOutline', 'uRgb', 'uTrapShape', 'uTrapPoint', 'uBands', 'uStripe',
] as const

/** 小窓の描き方（材質と、全面の四角形・正射影のカメラ） */
export class JuliaWindow {
  private scene = new THREE.Scene()
  private camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 2)
  private mesh: THREE.Mesh | null = null
  private mat: THREE.ShaderMaterial | null = null
  /** 今の材質の GLSL（元の行の GLSL が変わったときだけ作り直す） */
  glsl = ''
  /** 広げた塗り方の材質か（文書 3 の F8。元の行と同じ） */
  paint = false
  /** シェーダーを組み立て終えたか（終わるまで描かない） */
  ready = false
  private readonly vp = new THREE.Vector4()
  private readonly tmp = { vp: new THREE.Vector4(), sc: new THREE.Vector4() }
  /** 小窓の表示範囲と c（render のたびに uniform にする） */
  private view: JuliaView = { ...JULIA_DEFAULT_VIEW }
  private c: [number, number] = [...JULIA_START_C]

  constructor() {
    this.camera.position.z = 1
  }

  /**
   * 元の行の図の GLSL で材質を用意する。同じ GLSL なら何もしない（false）。作ったら true（作り直しの回数に数える）。
   * compile は組み立てを裏で始める関数（終わったら ready）
   */
  setSource(info: FractalInfo, compile: (obj: THREE.Object3D, camera: THREE.Camera, scene: THREE.Scene) => Promise<unknown>, paint = false): boolean {
    if (this.mat && this.glsl === info.glsl && this.paint === paint) return false
    this.disposeMesh()
    const mat = fractalMaterial(info, true, paint)
    const mesh = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), mat)
    mesh.frustumCulled = false
    mesh.onBeforeRender = (renderer) => {
      // 画素 → 小窓の座標: 小窓の中心の画素（gl_FragCoord）が表示範囲の中心。画素の大きさは横の幅 / 画素の数（縦も同じ）
      renderer.getCurrentViewport(this.vp)
      const u = mat.uniforms as FractalUniforms
      const s = (2 * this.view.half) / Math.max(this.vp.z, 1)
      u.uQ0.value.set(this.view.cx, this.view.cy)
      u.uC.value.set(this.vp.x + this.vp.z / 2, this.vp.y + this.vp.w / 2)
      u.uDx.value.set(s, 0)
      u.uDy.value.set(0, s)
      u.uJulia.value.set(this.c[0], this.c[1])
    }
    this.mat = mat
    this.mesh = mesh
    this.glsl = info.glsl
    this.paint = paint
    this.ready = false
    this.scene.add(mesh)
    const done = () => {
      if (this.mesh === mesh) this.ready = true
    }
    compile(mesh, this.camera, this.scene).then(done, done)
    return true
  }

  /**
   * 画面の (x, y)（左下が原点の CSS px）から w × h の小窓に、点 c の J_c を描く。from は元の行の材質の uniform（N・R・スライダー・色を写す）。
   * 描画の状態（範囲・切り抜き・自動で消すか・描いた数の記録）は元に戻す
   */
  render(renderer: THREE.WebGLRenderer, x: number, y: number, w: number, h: number, view: JuliaView, c: [number, number], from: FractalUniforms, samples: number) {
    if (!this.mat || !this.ready) return
    const u = this.mat.uniforms as FractalUniforms
    for (const k of JULIA_COPIED) (u[k] as THREE.IUniform).value = from[k].value
    u.uInside.value.copy(from.uInside.value)
    u.uSamples.value = samples
    this.view = view
    this.c = c
    const t = this.tmp
    renderer.getViewport(t.vp)
    renderer.getScissor(t.sc)
    const scissorTest = renderer.getScissorTest()
    const autoClear = renderer.autoClear
    const autoReset = renderer.info.autoReset
    try {
      renderer.info.autoReset = false
      renderer.setRenderTarget(null)
      renderer.setViewport(x, y, w, h)
      renderer.setScissor(x, y, w, h)
      renderer.setScissorTest(true)
      renderer.autoClear = false
      renderer.render(this.scene, this.camera)
    } finally {
      renderer.autoClear = autoClear
      renderer.info.autoReset = autoReset
      renderer.setScissorTest(scissorTest)
      renderer.setScissor(t.sc)
      renderer.setViewport(t.vp)
    }
  }

  private disposeMesh() {
    if (this.mesh) {
      this.scene.remove(this.mesh)
      this.mesh.geometry.dispose()
    }
    this.mat?.dispose()
    this.mesh = null
    this.mat = null
    this.glsl = ''
    this.ready = false
  }

  dispose() {
    this.disposeMesh()
  }
}
