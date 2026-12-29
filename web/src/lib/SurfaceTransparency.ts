import * as THREE from 'three'

type DrawObject = THREE.Object3D & { material: THREE.Material }

/**
 * Weighted blended transparency (McGuire & Bavoil, 2013).
 * Keep the opaque depth buffer and accumulate translucent fragments in any order.
 */
export class SurfaceTransparency {
  private readonly materials = new WeakSet<THREE.Material>()
  /** 画面の一部（窓）に描くときの、図の写る所と実際に描く所（GPU の画素。左下から [x, y, 幅, 高さ]）。null なら画面の全体 */
  pane: { view: number[]; clip: number[] } | null = null
  private readonly pass = { value: false }
  private readonly depth = { value: null as THREE.DepthTexture | null }
  private readonly depthScale = { value: new THREE.Vector4() }
  private readonly size = new THREE.Vector2()
  private readonly markerProjection = new THREE.Vector3()
  private readonly clearColor = new THREE.Color()
  private buffers: { base: THREE.WebGLRenderTarget; layers: THREE.WebGLRenderTarget } | null = null
  private markerTarget: THREE.WebGLRenderTarget | null = null
  readonly markerDepth = {
    uOcclusionDepth: { value: null as THREE.DepthTexture | null },
    uOcclusionBias: { value: 0 },
  }
  private readonly screen = new THREE.Scene()
  private readonly camera = new THREE.Camera()
  private readonly quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2))
  private readonly composite = new THREE.ShaderMaterial({
    transparent: true,
    depthTest: false,
    depthWrite: false,
    uniforms: { uColors: { value: null }, uDensity: { value: null } },
    vertexShader: 'void main() { gl_Position = vec4(position.xy, 0.0, 1.0); }',
    fragmentShader: `
      uniform sampler2D uColors;
      uniform sampler2D uDensity;
      void main() {
        ivec2 pixel = ivec2(gl_FragCoord.xy);
        vec4 sum = texelFetch(uColors, pixel, 0);
        float density = texelFetch(uDensity, pixel, 0).r;
        gl_FragColor = vec4(sum.rgb / max(sum.a, 1e-5), 1.0 - exp(-density));
      }
    `,
  })
  private readonly present = new THREE.ShaderMaterial({
    depthTest: false,
    depthWrite: false,
    uniforms: { uBase: { value: null } },
    vertexShader: this.composite.vertexShader,
    fragmentShader: `
      uniform sampler2D uBase;
      void main() {
        gl_FragColor = texelFetch(uBase, ivec2(gl_FragCoord.xy), 0);
        #include <colorspace_fragment>
      }
    `,
  })

  constructor(private renderer: THREE.WebGLRenderer) {
    this.quad.frustumCulled = false
    this.screen.add(this.quad)
  }

  register(material: THREE.Material, raycast = false) {
    this.materials.add(material)
    material.blendSrc = THREE.OneFactor
    material.blendDst = THREE.OneFactor
    const compile = material.onBeforeCompile
    // The default key reads onBeforeCompile dynamically, so capture it before wrapping.
    const standardKey = material.customProgramCacheKey()
    const writesColor = material.colorWrite
    // 重ねる段の 2 つ目の出力（surfaceDensity）は、半透明の材質だけに付ける。不透明の材質は画面・途中の画像（どちらも色の出力 1 つ）にしか
    // 描かないので、出力が 2 つのシェーダーだと、Windows の Chrome（ANGLE の D3D11）が描くときに出力 1 つ用の画素シェーダーを
    // GPU のプロセスの中で作り直して待つ（不透明に変えた曲面で 0.5〜0.9 秒、画面全体が止まった）。半透明かどうかで別のシェーダーにする
    material.customProgramCacheKey = () => `${standardKey}:surface-transparency:${raycast}:${writesColor}:${material.transparent}`
    material.onBeforeCompile = (shader, renderer) => {
      compile.call(material, shader, renderer)
      Object.assign(shader.uniforms, { uCollectSurface: this.pass, uOpaqueDepth: this.depth, uSurfaceDepthScale: this.depthScale })
      if (!material.transparent) return
      shader.fragmentShader = shader.fragmentShader
        .replace('#include <common>', `#include <common>
          uniform bool uCollectSurface;
          uniform sampler2D uOpaqueDepth;
          uniform vec4 uSurfaceDepthScale;
          layout(location = 1) out vec4 surfaceDensity;
        `)
        .replace(/}\s*$/, `
          surfaceDensity = vec4(0.0);
          if (uCollectSurface && ${writesColor ? 'true' : 'false'}) {
            float depth = ${raycast ? 'gl_FragDepth' : 'gl_FragCoord.z'};
            if (depth > texelFetch(uOpaqueDepth, ivec2(gl_FragCoord.xy), 0).r) discard;
            float alpha = clamp(gl_FragColor.a, 0.0, 1.0);
            float viewDistance = uSurfaceDepthScale.x / (uSurfaceDepthScale.y - depth * uSurfaceDepthScale.z);
            float relativeDepth = viewDistance - uSurfaceDepthScale.w;
            // Normalize to the graph's size so orbiting and near-parallel projection use the same weights.
            float weight = exp2(-8.0 * clamp(relativeDepth, -0.5, 0.5));
            float contribution = alpha * alpha * weight;
            gl_FragColor = vec4(gl_FragColor.rgb * contribution, contribution);
            // Adding optical densities multiplies transmittance with the same blending mode as the colors.
            surfaceDensity.r = -log(max(1.0 - alpha, 1e-4));
          }
        }`)
    }
  }

  private resize() {
    const { x: width, y: height } = this.renderer.getDrawingBufferSize(this.size)
    if (!this.buffers) {
      const depth = new THREE.DepthTexture(width, height, THREE.UnsignedInt248Type)
      depth.format = THREE.DepthStencilFormat
      const base = new THREE.WebGLRenderTarget(width, height, {
        colorSpace: THREE.SRGBColorSpace,
        depthTexture: depth,
        stencilBuffer: true,
        samples: Math.min(4, this.renderer.capabilities.maxSamples),
        resolveStencilBuffer: false,
      })
      const layers = new THREE.WebGLRenderTarget(width, height, {
        type: THREE.HalfFloatType, count: 2, stencilBuffer: true,
      })
      if (this.renderer.extensions.has('EXT_color_buffer_float')) layers.textures[1].format = THREE.RedFormat
      this.composite.uniforms.uColors.value = layers.textures[0]
      this.composite.uniforms.uDensity.value = layers.textures[1]
      this.present.uniforms.uBase.value = base.texture
      this.buffers = { base, layers }
    }
    this.buffers.base.setSize(width, height)
    this.buffers.layers.setSize(width, height)
    for (const t of [this.buffers.base, this.buffers.layers]) {
      t.scissorTest = this.pane !== null
      if (this.pane) {
        t.viewport.fromArray(this.pane.view)
        t.scissor.fromArray(this.pane.clip)
      } else if (t.viewport.z !== width || t.viewport.w !== height || t.viewport.x !== 0 || t.viewport.y !== 0) t.viewport.set(0, 0, width, height)
    }
    return this.buffers
  }

  /** Record the nearest visible surface at each marker's center, including translucent faces. */
  private captureMarkerDepth(scene: THREE.Scene, camera: THREE.PerspectiveCamera, span: number,
    surfaces: DrawObject[], other: DrawObject[], markers: readonly THREE.Points[]) {
    if (!surfaces.length) return
    const renderer = this.renderer
    // 窓に描くときは、印の深さの画像を窓と同じ大きさにする（印のシェーダーは、画像の全体を窓の全体として読む）
    const { x: width, y: height } = this.pane ? this.size.set(this.pane.view[2], this.pane.view[3]) : renderer.getDrawingBufferSize(this.size)
    let left = width, bottom = height, right = 0, top = 0
    camera.updateMatrixWorld()
    for (const marker of markers) {
      const positions = marker.geometry.getAttribute('position')
      marker.updateWorldMatrix(true, false)
      for (let i = 0; i < positions.count; i++) {
        const p = this.markerProjection.fromBufferAttribute(positions, i).applyMatrix4(marker.matrixWorld).project(camera)
        const x = Math.floor((p.x + 1) * width / 2), y = Math.floor((p.y + 1) * height / 2)
        if (!(x >= 0 && x < width && y >= 0 && y < height && p.z >= -1 && p.z <= 1)) continue
        left = Math.min(left, x)
        bottom = Math.min(bottom, y)
        right = Math.max(right, x + 1)
        top = Math.max(top, y + 1)
      }
    }
    if (left >= right || bottom >= top) return
    if (!this.markerTarget) {
      const depth = new THREE.DepthTexture(width, height, THREE.UnsignedInt248Type)
      depth.format = THREE.DepthStencilFormat
      this.markerTarget = new THREE.WebGLRenderTarget(width, height, {
        colorSpace: THREE.SRGBColorSpace, depthTexture: depth, stencilBuffer: true,
      })
    }
    const target = this.markerTarget
    target.setSize(width, height)
    // Keep the main viewport and allow for CPU/GPU rounding at pixel edges.
    const x = Math.max(0, left - 1), y = Math.max(0, bottom - 1)
    target.scissor.set(x, y, Math.min(width, right + 1) - x, Math.min(height, top + 1) - y)
    target.scissorTest = true
    const materials = new Set(surfaces.map(({ material }) => material))
    const saved = Array.from(materials, (m) => ({
      m, depthWrite: m.depthWrite, forceSinglePass: m.forceSinglePass,
    }))
    const autoClear = renderer.autoClear
    const background = scene.background
    try {
      for (const object of other) object.visible = false
      for (const { m } of saved) {
        m.colorWrite = false
        m.depthWrite = true
        m.forceSinglePass = true
      }
      scene.background = null
      renderer.autoClear = true
      renderer.setRenderTarget(target)
      renderer.render(scene, camera)
      this.markerDepth.uOcclusionDepth.value = target.depthTexture
      // A rotated surface can use a coarser mesh while moving.
      this.markerDepth.uOcclusionBias.value = span * 4e-4
    } finally {
      renderer.setRenderTarget(null)
      renderer.autoClear = autoClear
      scene.background = background
      for (const object of other) object.visible = true
      for (const { m, depthWrite, forceSinglePass } of saved) {
        m.colorWrite = true
        m.depthWrite = depthWrite
        m.forceSinglePass = forceSinglePass
      }
    }
  }

  /** 重ね合わせ・画面へ写すシェーダーを組み立て終わったか（一度終われば変わらない） */
  private compositeDone = false

  /**
   * 重ねる段の最後に使う 2 つのシェーダー（重ね合わせは途中の画像 target へ、画面へ写すのは画面へ）の組み立てを始め（待たない）、
   * 両方とも組み立て終わったかを返す。初めて半透明の面を描くコマでこれを待たずに描くと、組み立て終わるまで画面のスレッドが止まる（1 秒ほど）
   */
  compositeReady(target: THREE.WebGLRenderTarget): boolean {
    if (this.compositeDone) return true
    const r = this.renderer
    const prev = r.getRenderTarget()
    const material = this.quad.material
    let ready = true
    for (const [m, to] of [[this.composite, target], [this.present, null]] as const) {
      this.quad.material = m
      r.setRenderTarget(to)
      r.compile(this.screen, this.camera)
      const program = (r.properties.get(m) as { currentProgram?: { isReady(): boolean } }).currentProgram
      if (program && !program.isReady()) ready = false
    }
    this.quad.material = material
    r.setRenderTarget(prev)
    this.compositeDone = ready
    return ready
  }

  /** シェーダーを組み立てるための、重ねる段と同じ 2 つの出力の小さな描画先 */
  private layered: THREE.WebGLRenderTarget | null = null

  /**
   * 材質のシェーダーを裏で組み立てるときの描画先。半透明の材質は重ねる段（出力 2 つ）にだけ描くので、同じ出力の数の描画先を返す（ほかは null）。
   * Windows の Chrome（ANGLE の D3D11）は、リンクしたときの描画先の出力の数で画素シェーダーを作り、違う描画先に初めて描くときに
   * GPU のプロセスの中で作り直して待つ（半透明の曲面を初めて重ねるコマで 0.9 秒、画面全体が止まった）
   */
  compileTargetFor(material: THREE.Material): THREE.WebGLRenderTarget | null {
    if (!material.transparent || !this.materials.has(material)) return null
    if (!this.layered) {
      this.layered = new THREE.WebGLRenderTarget(1, 1, { type: THREE.HalfFloatType, count: 2 })
      if (this.renderer.extensions.has('EXT_color_buffer_float')) this.layered.textures[1].format = THREE.RedFormat
    }
    return this.layered
  }

  /** 半透明の面を重ねる段で描く材質か（その段では 1 回描き（forceSinglePass）にするので、シェーダーを先に組み立てるときも同じにする） */
  blends(material: THREE.Material): boolean {
    return material.transparent && material.colorWrite && this.materials.has(material)
  }

  /**
   * 次の render が途中の画像（render target）に描くか（印を面の陰に隠す・半透明の面を重ねる）。
   * three.js は描画先が画像だと色空間・トーンマッピングの違う別のシェーダーを使うので、Viewer が重いシェーダーを先に裏で組み立てるのに使う
   */
  usesTargets(scene: THREE.Scene, markers: readonly THREE.Points[]): boolean {
    return markers.length > 0 || this.layersInUse(scene)
  }

  /**
   * 本体（不透明の物・半透明の面）を途中の画像に描くか（半透明の面を重ねるときだけ）。印だけのときは、印の深さを途中の画像に
   * 取るだけで本体は画面へ直接描くので false（シェーダーの色空間・トーンマッピングは画面向け）
   */
  layersInUse(scene: THREE.Scene): boolean {
    const blended = this.renderer.extensions.has('EXT_color_buffer_float') || this.renderer.extensions.has('EXT_color_buffer_half_float')
    if (!blended) return false
    let found = false
    scene.traverseVisible((object) => {
      const m = (object as DrawObject).material
      if (!found && m && m.transparent && m.colorWrite && this.materials.has(m)) found = true
    })
    return found
  }

  render(scene: THREE.Scene, camera: THREE.PerspectiveCamera, distance: number, span: number, markers: readonly THREE.Points[]) {
    const renderer = this.renderer
    const hasMarkers = markers.length > 0
    this.markerDepth.uOcclusionBias.value = 0
    const blended = renderer.extensions.has('EXT_color_buffer_float') || renderer.extensions.has('EXT_color_buffer_half_float')
    if (!blended && !hasMarkers) {
      renderer.render(scene, camera)
      return
    }
    const baseObjects: DrawObject[] = []
    const surfaceObjects: DrawObject[] = []
    const stencilObjects: DrawObject[] = []
    const overlays: DrawObject[] = []
    const occluders: DrawObject[] = []
    const outsideDepthPass: DrawObject[] = []
    scene.traverseVisible((object) => {
      const draw = object as DrawObject
      const m = draw.material
      if (!m) return
      if (hasMarkers) {
        if (this.materials.has(m)) {
          if (m.colorWrite) occluders.push(draw)
        } else outsideDepthPass.push(draw)
      }
      if (m.transparent && this.materials.has(m)) {
        if (m.colorWrite) surfaceObjects.push(draw)
        else stencilObjects.push(draw)
      } else if (m.transparent && (draw.renderOrder > 0 || !m.depthTest)) overlays.push(draw)
      else baseObjects.push(draw)
    })
    if (hasMarkers) this.captureMarkerDepth(scene, camera, span, occluders, outsideDepthPass, markers)
    if (!blended || !surfaceObjects.length) {
      renderer.render(scene, camera)
      return
    }

    const { base, layers } = this.resize()
    this.depthScale.value.set(camera.near * camera.far / span, camera.far, camera.far - camera.near, distance / span)
    const background = scene.background
    const autoClear = renderer.autoClear
    const autoReset = renderer.info.autoReset
    const sortObjects = renderer.sortObjects
    const setVisible = (objects: DrawObject[], visible: boolean) => {
      for (const object of objects) object.visible = visible
    }
    const surfacePass = [...surfaceObjects, ...stencilObjects]
    renderer.info.reset()
    renderer.info.autoReset = false
    try {
      // Draw the opaque scene first. Its depth hides translucent fragments that fall behind it.
      setVisible(surfacePass, false)
      setVisible(overlays, false)
      renderer.setRenderTarget(base)
      renderer.render(scene, camera)
      base.resolveDepthBuffer = false

      setVisible(baseObjects, false)
      setVisible(surfacePass, true)
      scene.background = null
      renderer.autoClear = false
      renderer.setRenderTarget(layers)
      renderer.getClearColor(this.clearColor)
      const clearAlpha = renderer.getClearAlpha()
      renderer.setClearColor(0, 0)
      renderer.clear()
      renderer.setClearColor(this.clearColor, clearAlpha)
      this.depth.value = base.depthTexture
      this.pass.value = true
      for (const { material } of surfaceObjects) {
        material.blending = THREE.CustomBlending
        material.forceSinglePass = true
      }
      // Only stencil caps depend on ordering. Skipping the sort also avoids recomputing the bounds of moving meshes.
      renderer.sortObjects = sortObjects && stencilObjects.length > 0
      renderer.render(scene, camera)
      renderer.sortObjects = sortObjects
      this.pass.value = false
      this.depth.value = null

      // Composite into the base target so labels and overlays still use the opaque depth buffer.
      renderer.setRenderTarget(base)
      this.quad.material = this.composite
      renderer.render(this.screen, this.camera)
      if (overlays.length) {
        setVisible(surfacePass, false)
        setVisible(overlays, true)
        renderer.render(scene, camera)
      }
      renderer.setRenderTarget(null)
      this.quad.material = this.present
      renderer.render(this.screen, this.camera)
    } finally {
      this.pass.value = false
      this.depth.value = null
      for (const { material } of surfaceObjects) {
        material.blending = THREE.NormalBlending
        material.forceSinglePass = false
      }
      setVisible(surfacePass, true)
      setVisible(baseObjects, true)
      setVisible(overlays, true)
      scene.background = background
      base.resolveDepthBuffer = true
      renderer.setRenderTarget(null)
      renderer.autoClear = autoClear
      renderer.info.autoReset = autoReset
      renderer.sortObjects = sortObjects
    }
  }

  dispose() {
    this.buffers?.base.dispose()
    this.buffers?.layers.dispose()
    this.markerTarget?.dispose()
    this.layered?.dispose()
    this.quad.geometry.dispose()
    this.composite.dispose()
    this.present.dispose()
  }
}
