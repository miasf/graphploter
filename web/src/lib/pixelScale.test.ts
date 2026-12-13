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
if (gpu.previous()?.tex.format !== THREE.RedFormat) throw Error('unnecessary palette cache cost')
gpu.keepFinal = true
if (gpu.previous()) throw Error('old cache has no final z')
move(0, 1100, false)
if (gpu.previous()?.tex.format !== THREE.RGBAFormat) throw Error('lost final z while moving')
gpu.dispose()

// 自動再生中に軌道が再送されても、同じ範囲の反復を途中から続ける。
const player = new DeepGpu(renderer, async () => {})
Object.assign(player, { readProgress() {} })
const source = (n: number, first = 0) => {
  const orbit = new Float32Array((n + 1) * 12)
  orbit[0] = first
  player.setSource({ glsl: '', orbit, len: n + 1, escaped: false, scale: [1, 0], coefs: new Float32Array(), nBeta: 0, nSigma: 0 },
    { maxIter: n, radius: 2, degree: 2 })
}
const advance = (time: number, playing = true) =>
  player.step({ w: 800, h: 400, q0: [0, 0], c: [400, 200], dx: [1, 0], dy: [0, 1] }, time, playing, playing)
source(1000)
await Promise.resolve()
advance(100)
if (player.playbackSpeed(350) !== 0) throw Error('playback outran pending calculation')
source(1000)
advance(120)
source(1200)
advance(140)
if (player.info().frames !== 3) throw Error('lost compatible orbit')
source(1200, 1)
advance(160)
if (player.info().frames !== 1) throw Error('reused incompatible orbit')
for (let t = 180; t <= 400; t += 20) advance(t)
if (!player.info().done || player.playbackSpeed(350) <= 0) throw Error('playback did not resume')
advance(500, false)
if (player.playbackSpeed(1) !== 1 || player.now()?.rect.w !== 800) throw Error('manual controls throttled')
player.dispose()

// 内部判定だけで描き終えた画素は、最後の点の配色や別の初項に流用できない。
const mandel = new DeepGpu(renderer, async () => {})
Object.assign(mandel, { readProgress() {} })
const setStart = (start: number) => mandel.setSource(
  { plain: true, glsl: '#define F_MANDELBROT 1', values: [start] },
  { maxIter: 2000, degree: 2, radius: 2 })
setStart(0)
await Promise.resolve()
const render = (t: number) => mandel.step({ ...view, c: [...view.c], dx: [...view.dx], dy: [...view.dy], q0: [0, 0] }, t)
render(100)
if (!mandel.now()) throw Error('no initial frame')
mandel.keepFinal = true
if (mandel.now() || mandel.previous() || !mandel.busy()) throw Error('missing final z treated as valid')
render(200)
if (!mandel.now()) throw Error('missing recomputed frame')
setStart(0.5)
if (mandel.now() || mandel.previous()) throw Error('reused previous initial value')
mandel.dispose()
