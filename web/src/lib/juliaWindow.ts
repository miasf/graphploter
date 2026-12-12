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
 * - 回数 N が多い（PLAIN_PROGRESSIVE_ITER 以上）ときは、本体の図（文書 8 の区切り）と同じく DeepGpu で少しずつ描き、計算した ν の画像を塗る
 *   （1 コマで回し切ると GPU の時間切れで WebGL の文脈が失われる）。描き終わるまでは前の絵を下に敷く
 *
 * three.js を使わない部分（juliaSize・zoomJuliaView・juliaRange・juliaKey）は juliaWindow.test.ts で確かめる
 */
import * as THREE from 'three'

import { DeepGpu, PLAIN_PROGRESSIVE_ITER } from './deepGpu.ts'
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

/**
 * 少しずつ描く小窓の計算を初めからやり直す目印（c・回数の上限・脱出半径・次数・スライダーの値）。
 * 表示範囲・小窓の大きさが変わったときは、DeepGpu が画素の写し方の違いで描き直す
 */
export function juliaKey(c: readonly [number, number], maxIter: number, radius: number, degree: number, values: readonly number[]): string {
  return JSON.stringify([c[0], c[1], maxIter, radius, degree, values])
}

/** 少しずつ描くか（回数 N が多く、浮動小数点のテクスチャに描けるとき） */
export function juliaProgressive(maxIter: number, floatTargets: boolean): boolean {
  return floatTargets && maxIter >= PLAIN_PROGRESSIVE_ITER
}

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
  /** 少しずつ描く道（回数 N が多いとき）: 計算・今の絵と前の絵を塗る材質（ν の画像を塗る F_TEXTURE）・計算をやり直す目印 */
  private deep: DeepGpu | null = null
  private texNow: THREE.Mesh | null = null
  private texOld: THREE.Mesh | null = null
  private deepKey = ''
  private compile: ((obj: THREE.Object3D, camera: THREE.Camera, scene: THREE.Scene) => Promise<unknown>) | null = null

  constructor() {
    this.camera.position.z = 1
  }

  /**
   * 元の行の図の GLSL で材質を用意する。同じ GLSL なら何もしない（false）。作ったら true（作り直しの回数に数える）。
   * compile は組み立てを裏で始める関数（終わったら ready）
   */
  setSource(info: FractalInfo, compile: (obj: THREE.Object3D, camera: THREE.Camera, scene: THREE.Scene) => Promise<unknown>, paint = false): boolean {
    this.compile = compile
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
  render(renderer: THREE.WebGLRenderer, x: number, y: number, w: number, h: number, view: JuliaView, c: [number, number], from: FractalUniforms, samples: number, preview = false) {
    if (!this.mat || !this.ready) return
    const float = renderer.capabilities.isWebGL2 && renderer.extensions.has('EXT_color_buffer_float')
    if (juliaProgressive(from.uMaxIter.value, float) && this.renderSlow(renderer, x, y, w, h, view, c, from, preview)) return
    this.dropDeep()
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

  /** 少しずつ描いている途中か（Viewer が次のコマも描く） */
  busy(): boolean {
    return !!this.deep?.busy()
  }

  /** 少しずつ描いているときの進み具合（確かめる用）。今までの描き方なら null */
  deepInfo() {
    return this.deep?.info() ?? null
  }

  /**
   * 回数 N が多いとき: DeepGpu で 1 コマぶん進めてから、計算した ν の画像（まだの画素は前の絵）を小窓に塗る。
   * 計算の描き方の組み立てがまだなら false（今までの描き方で描かない。何も描かずに待つ）
   */
  private renderSlow(renderer: THREE.WebGLRenderer, x: number, y: number, w: number, h: number, view: JuliaView, c: [number, number], from: FractalUniforms, preview: boolean): boolean {
    if (!this.compile) return false
    const info: FractalInfo = { glsl: this.glsl, maxIter: from.uMaxIter.value, radius: from.uR.value, degree: from.uDegree.value, params: [], values: from.uParam.value, progressive: true }
    if (!this.deep) {
      this.deep = new DeepGpu(renderer, this.compile)
      this.texOld = this.texMesh(info)
      this.texNow = this.texMesh(info)
    }
    const key = juliaKey(c, info.maxIter, info.radius, info.degree, info.values)
    if (key !== this.deepKey) {
      this.deepKey = key
      this.deep.setSource({ plain: true, glsl: this.glsl, values: info.values, julia: [c[0], c[1]] }, { maxIter: info.maxIter, radius: info.radius, degree: info.degree })
    }
    // 小窓の画素（描画の画素）→ 小窓の座標。計算の描画先は小窓と同じ画素の数で、中心の画素が表示範囲の中心
    const pr = renderer.getPixelRatio()
    const pw = Math.max(1, Math.round(w * pr))
    const ph = Math.max(1, Math.round(h * pr))
    const s = (2 * view.half) / pw
    this.view = view
    this.c = c
    this.deep.keepFinal = from.uInner.value === 1 || from.uInner.value === 2
    this.deep.step({ q0: [view.cx, view.cy], c: [pw / 2, ph / 2], dx: [s, 0], dy: [0, s], w: pw, h: ph }, undefined, preview)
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
      // まだの画素の下に前の絵（無ければ背景の色で消す）、その上に今の絵
      renderer.setClearColor(renderer.getClearColor(new THREE.Color()), 1)
      renderer.clear(true, false, false)
      for (const [mesh, img] of [[this.texOld!, this.deep.previous()], [this.texNow!, this.deep.now()]] as const) {
        if (!img) continue
        const u = (mesh.material as THREE.ShaderMaterial).uniforms as FractalUniforms
        for (const k of JULIA_COPIED) (u[k] as THREE.IUniform).value = from[k].value
        u.uInside.value.copy(from.uInside.value)
        u.uSamples.value = 1
        u.uNuTex.value = img.tex
        u.uTexRect.value.set(0, 0, img.rect.w * img.rect.sx, img.rect.h * img.rect.sy)
        u.uTexSize.value.set(img.rect.w, img.rect.h)
        // 画像の左下を引いた座標で塗る（fractalMaterial の uQShift と同じ）
        u.uQ0.value.set(view.cx - img.rect.x0, view.cy - img.rect.y0)
        u.uC.value.set(Math.round(x * pr) + pw / 2, Math.round(y * pr) + ph / 2)
        u.uDx.value.set(s, 0)
        u.uDy.value.set(0, s)
        const scene = new THREE.Scene()
        scene.add(mesh)
        renderer.render(scene, this.camera)
        scene.remove(mesh)
      }
    } finally {
      renderer.autoClear = autoClear
      renderer.info.autoReset = autoReset
      renderer.setScissorTest(scissorTest)
      renderer.setScissor(t.sc)
      renderer.setViewport(t.vp)
    }
    return true
  }

  /** ν の画像を塗る材質の全面の四角形 */
  private texMesh(info: FractalInfo): THREE.Mesh {
    const mat = fractalMaterial(info, false, this.paint)
    // 配色の表は元の行のものを写す（自分で作った表は捨てる）
    const u = mat.uniforms as FractalUniforms
    u.uPalTex.value?.dispose()
    u.uPalTex.value = null
    const mesh = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), mat)
    mesh.frustumCulled = false
    void this.compile?.(mesh, this.camera, new THREE.Scene().add(mesh))
    return mesh
  }

  private dropDeep() {
    if (!this.deep) return
    this.deep.dispose()
    this.deep = null
    this.deepKey = ''
    for (const m of [this.texNow, this.texOld]) {
      if (!m) continue
      const u = (m.material as THREE.ShaderMaterial).uniforms as FractalUniforms
      // ν の画像は DeepGpu のもの・配色の表は元の行のもの（捨てない）
      u.uNuTex.value = null
      u.uPalTex.value = null
      m.geometry.dispose()
      ;(m.material as THREE.Material).dispose()
    }
    this.texNow = this.texOld = null
  }

  private disposeMesh() {
    this.dropDeep()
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
