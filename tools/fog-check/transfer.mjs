// node tools/fog-check/transfer.mjs （CHROMIUM でブラウザーを指定可）
// 同じ格子で値を6回差分する場合と、格子点の差分を補間する場合の描画結果と読み数を比較。
import { createRequire } from 'node:module'
import { fileURLToPath, pathToFileURL } from 'node:url'
const root = fileURLToPath(new URL('../../web/', import.meta.url))
const require = createRequire(new URL('../../web/package.json', import.meta.url))
const { chromium } = require('playwright-core')
const { createServer } = await import(pathToFileURL(require.resolve('vite')))
process.chdir(root)
const server = await createServer({ root, server: { host: '127.0.0.1', port: 5182 }, logLevel: 'error' })
await server.listen()
let browser
try {
  browser = await chromium.launch({ executablePath: process.env.CHROMIUM, args: ['--enable-unsafe-swiftshader'] })
  const page = await browser.newPage()
  page.on('console', msg => { if (msg.type() === 'error') console.error(msg.text().slice(0, 1200)) })
  await page.goto(server.resolvedUrls.local[0] + '@vite/client')
  const result = await page.evaluate(async () => {
    const T = await import('/node_modules/three/build/three.module.js')
    const { createVolumeMaterial, createVolumeUniforms, volumeTexture } = await import('/src/lib/volumeMaterial.ts')
    const { volumeGradient } = await import('/src/lib/volumeGradient.ts')
    const w = 96, h = 120, n = 64
    const renderer = new T.WebGLRenderer({ alpha: true })
    const target = new T.WebGLRenderTarget(w, h)
    renderer.setRenderTarget(target)
    const scene = new T.Scene()
    const camera = new T.PerspectiveCamera(55, w / h, 0.01, 100)
    const geo = new T.BoxGeometry(6, 6, 6)
    const results = []
    for (const style of ['zero', 'bands', 'flat', 'mean']) {
      const values = new Float32Array(n ** 3)
      const at = i => 6 * i / (n - 1) - 3
      for (let i = 0; i < values.length; i++) {
        const x = at(i % n), y = at(Math.floor(i / n) % n), z = at(Math.floor(i / n ** 2))
        const { sin, cos } = Math
        values[i] = style === 'zero' ? sin(x)*cos(y)+sin(y)*cos(z)+sin(z)*cos(x) : sin(x)*sin(y)*sin(z)
      }
      const packed = volumeGradient(values, n)
      if (!packed) throw Error('差分なし')
      for (const inside of [true, false]) {
        camera.position.set(...(inside ? [0.2, -0.4, 0.6] : [4, 5, 9]))
        camera.lookAt(0, 0, 0)
        function draw(data) {
          const u = createVolumeUniforms(volumeTexture(data, n))
          u.uN.value = n
          u.uSteps.value = 1.5 * n
          u.uBoxMin.value.setScalar(-3)
          u.uBoxMax.value.setScalar(3)
          u.uRayMin.value.setScalar(-3)
          u.uRayMax.value.setScalar(3)
          u.uRange.value.set(-1, 1)
          u.uShape.value = style === 'zero' ? 4 : style === 'bands' ? 3 : 0
          u.uWidth.value = 1.5
          u.uClamp.value = 1
          u.uBlend.value = style === 'mean' ? 3 : 0
          const mat = createVolumeMaterial(u)
          mat.side = inside ? T.BackSide : T.FrontSide
          mat.blending = T.NoBlending
          const box = new T.Mesh(geo, mat)
          scene.add(box)
          function read(probe) {
            u.uProbe.value = probe
            renderer.render(scene, camera)
            const pixels = new Uint8Array(w*h*4)
            renderer.readRenderTargetPixels(target, 0, 0, w, h, pixels)
            return pixels
          }
          const pixels = read(0), counts = read(1)
          let reads = 0, steps = 0
          for (let i = 0; i < counts.length; i+=4) {
            if (!counts[i+3]) continue
            reads += counts[i] + 256*counts[i+1]
            steps += counts[i+2] + 256*(counts[i+3]-1)
          }
          scene.remove(box)
          mat.dispose()
          u.uTex.value.dispose()
          return { pixels, reads, steps }
        }
        const a = draw(values), b = draw(packed)
        let over3 = 0, over6 = 0, max = 0, visible = 0, kept = 0
        for (let i = 0; i < a.pixels.length; i+=4) {
          let d = 0
          for (let j = i; j < i+4; j++) d = Math.max(d, Math.abs(a.pixels[j] - b.pixels[j]))
          if (a.pixels[i+3]) visible++
          if (b.pixels[i+3]) kept++
          if (d > 3) over3++
          if (d > 6) over6++
          max = Math.max(max, d)
        }
        results.push({ style, inside, reads: a.reads, after: b.reads, steps: a.steps, newSteps: b.steps, visible, kept, over3, over6, max })
      }
    }
    return results
  })
  console.table(result)
  if (result.some(r => !r.visible || !r.after || r.kept < 0.99*r.visible || r.over3 > r.visible*0.01 ||
    r.over6 > r.visible*0.001 || (r.style === 'zero' && r.after > r.reads/6))) process.exitCode = 1
} finally {
  await browser?.close()
  await server.close()
}
