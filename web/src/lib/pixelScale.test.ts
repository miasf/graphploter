import * as THREE from 'three'
import { gpu2dMesh } from './gpu2dMaterial.ts'
import { DeepGpu } from './deepGpu.ts'

const camera = new THREE.PerspectiveCamera(60, 2, 0.1, 10)
camera.position.set(1, 1, 1)
camera.zoom = 2e12
camera.updateProjectionMatrix()
camera.updateMatrixWorld()
const u = { uDx: { value: new THREE.Vector2() }, uDy: { value: new THREE.Vector2() },
  uC: { value: new THREE.Vector2() }, uQ0: { value: new THREE.Vector2() }, uRatio: { value: 1 } }
const mat = new THREE.ShaderMaterial({ uniforms: u })
const mesh = gpu2dMesh(mat, { xmin: 0, xmax: 2, ymin: 0, ymax: 2 })
const renderer = {
  getPixelRatio: () => 1,
  getCurrentViewport: (v: THREE.Vector4) => v.set(0, 0, 1920, 960),
  getRenderTarget: () => null, setRenderTarget() {}, render() {}, getContext: () => ({}),
} as unknown as THREE.WebGLRenderer
mesh.onBeforeRender(renderer, new THREE.Scene(), camera, mesh.geometry, mat, new THREE.Group())
const step = 2 * Math.tan(Math.PI / 6) / camera.zoom / 960
for (const delta of [u.uDx.value.x, u.uDy.value.y]) {
  const drift = Math.abs(delta / step - 1) * 960
  console.log('edge drift (px)', drift)
  if (!(drift < 1e-6)) throw Error('pixel scale drift')
}

// GPU の計算と読み戻しを省いて、画像の切り替えだけを検証する。
const gpu = new DeepGpu(renderer, async () => {})
Object.assign(gpu, { readProgress() {} })
gpu.setSource({ plain: true, glsl: '', values: [] }, { maxIter: 1, degree: 2, radius: 2 })
await Promise.resolve()
const view = { w: 1920, h: 960, q0: [0, 0], c: [960, 480], dx: [1, 0], dy: [0, 1] } as const
const move = (x: number, time: number, preview: boolean) =>
  gpu.step({ ...view, c: [...view.c], dx: [...view.dx], dy: [...view.dy], q0: [x, 0] }, time, preview)
move(0, 100, false)
move(0, 200, false)
move(60, 300, true)
const cached = gpu.now()
move(120, 400, true)
if (cached?.rect.w !== 1920 || cached.tex !== gpu.now()?.tex || gpu.previous()?.rect.w !== 480) throw Error('lost full resolution')
move(120, 500, false)
if (gpu.now()?.rect.x0 !== -840 || gpu.now()?.rect.w !== 1920) throw Error('stale viewport')
const zoom = (scale: number, time: number) =>
  gpu.step({ ...view, c: [...view.c], dx: [scale, 0], dy: [0, scale], q0: [120, 0] }, time, true)
zoom(0.5, 600)
if (gpu.now()?.rect.w !== 1920) throw Error('unnecessary preview')
zoom(0.05, 700)
if (gpu.now()?.rect.sx !== 0.2 || gpu.previous()?.rect.sx !== 1) throw Error('magnified stale pixels')
zoom(1, 800)
if (gpu.now()?.rect.sx !== 1) throw Error('lost saved image on zoom out')
// Zoom out faster than the 64 ms preview interval. The newly exposed border
// needs a frame immediately, then the extra coverage should absorb the next step.
zoom(2, 816)
const wide = gpu.previous()
if (!wide || wide.rect.sx * wide.rect.w < 1920 * 2.5) throw Error('missing preview margin')
const restarts = gpu.info().restarts
zoom(2.5, 900)
if (gpu.info().restarts !== restarts) throw Error('discarded usable preview')
gpu.step({ ...view, c: [...view.c], dx: [2.5, 0], dy: [0, 2.5], q0: [120, 0] }, 1000, false)
const merged = gpu.previous()?.rect
if (merged?.w !== 1920 || merged.x0 !== -2280 || merged.sx !== 2.5) throw Error('lost preview border on settle')
gpu.dispose()
