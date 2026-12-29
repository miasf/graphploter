// 奥行きをまとめる見せ方（web/src/lib/sightMaterial.ts）の、色が表す数の確かめと、描く時間の表。
//   node --no-warnings tools/sight-check/check.mjs [--time]        （CHROMIUM でブラウザーを指定可）
// 数の確かめ: 色の範囲を [v, v + ごく小さい幅] にして描くと、画素の数が v より大きいか小さいかが、色の端のどちらになるかで分かる。
// 手計算の数の 2 % 下では「大きい」、2 % 上では「小さい」になれば合格。GPU の無い所では、時間は参考（SwiftShader）
import { createRequire } from 'node:module'
import { fileURLToPath, pathToFileURL } from 'node:url'
const root = fileURLToPath(new URL('../../web/', import.meta.url))
const require = createRequire(new URL('../../web/package.json', import.meta.url))
const { chromium } = require('playwright-core')
const { createServer } = await import(pathToFileURL(require.resolve('vite')))
process.chdir(root)
const server = await createServer({ root, server: { host: '127.0.0.1', port: 5183 }, logLevel: 'error' })
await server.listen()
let browser
try {
  browser = await chromium.launch({ executablePath: process.env.CHROMIUM, args: ['--enable-unsafe-swiftshader'] })
  const page = await browser.newPage()
  page.on('console', (m) => m.type() === 'error' && console.error(m.text().slice(0, 1200)))
  await page.goto(server.resolvedUrls.local[0] + '@vite/client')
  const result = await page.evaluate(async (time) => {
    const T = await import('/node_modules/three/build/three.module.js')
    const { createVolumeMaterial, createVolumeUniforms, volumeTexture } = await import('/src/lib/volumeMaterial.ts')
    const { createSolidMaterial } = await import('/src/lib/solidMaterial.ts')
    const { createShellMaterial } = await import('/src/lib/shellMaterial.ts')
    const { createSightMaterial, maskTexture, setMode, sightUniforms } = await import('/src/lib/sightMaterial.ts')
    const n = 81
    const half = 3
    const R = half * Math.sqrt(3)
    const grid = (f) => {
      const at = (i) => (2 * half * i) / (n - 1) - half
      return Float32Array.from({ length: n ** 3 }, (_, i) => f(at(i % n), at(Math.floor(i / n) % n), at(Math.floor(i / n ** 2))))
    }
    const renderer = new T.WebGLRenderer({ alpha: true })
    const scene = new T.Scene()
    const geo = new T.BoxGeometry(2 * half, 2 * half, 2 * half)
    const uniforms = (values, region) => {
      const u = createVolumeUniforms(volumeTexture(values, n))
      u.uN.value = n
      u.uSteps.value = 1.5 * n
      for (const k of ['uBoxMin', 'uRayMin']) u[k].value.setScalar(-half)
      for (const k of ['uBoxMax', 'uRayMax']) u[k].value.setScalar(half)
      u.uRegion.value = region ? 1 : 0
      return u
    }
    const lo = new T.Vector3().setScalar(-half)
    const hi = new T.Vector3().setScalar(half)
    const small = new T.WebGLRenderTarget(1, 1)
    /** 視点 eye から target への視線 1 本の、まとめた数が v より大きいか（値が無くて描かないなら null） */
    function above(u, mode, eye, target, v) {
      setMode(u, mode)
      u.uFilm.value.set(v, v + 1e-6 * Math.max(1, Math.abs(v)))
      u.uFilmMap.value = 0
      u.uTop.value = 1e-9
      const camera = new T.PerspectiveCamera(0.0005, 1, 0.01, 1e5)
      camera.position.set(...eye)
      camera.lookAt(...target)
      const mat = createSightMaterial(u)
      mat.blending = T.NoBlending
      const box = new T.Mesh(geo, mat)
      scene.add(box)
      renderer.setRenderTarget(small)
      renderer.setClearColor(0, 0)
      renderer.clear()
      renderer.render(scene, camera)
      const p = new Uint8Array(4)
      renderer.readRenderTargetPixels(small, 0, 0, 1, 1, p)
      scene.remove(box)
      mat.dispose()
      // viridis の下の端は暗い紫、上の端は黄色
      return p[3] === 0 ? null : p[1] > 128
    }
    const { exp, sqrt, PI } = Math
    const hill = (x, y, z) => exp(-(x * x + y * y + z * z))
    const root = sqrt(PI)
    const balls = (x, y, z) => exp(-4 * (x * x + y * y + (z - 1.3) ** 2)) + exp(-4 * (x * x + y * y + (z + 1.3) ** 2))
    const far = 1e4 // 平行投影と同じくらい遠い視点
    const cases = [
      ['丸い山の合計 √π', hill, 'sum', [0, 0, 12], [0, 0, 0], root],
      ['斜めから見ても √π', hill, 'sum', [6, 7, 8], [0, 0, 0], root],
      ['1 ずれると e⁻¹√π', hill, 'sum', [1, 0, far], [1, 0, 0], root / Math.E],
      ['一番大きい値 e⁻¹', hill, 'max', [1, 0, far], [1, 0, 0], 1 / Math.E],
      ['山の深さは半径', hill, 'depth', [5, -6, 9], [0, 0, 0], R],
      ['遠い視点でも', hill, 'depth', [0, 0, far], [0, 0, 0], R],
      ['2 つの玉が並ぶ向き: 合計 √π', balls, 'sum', [0, 0, 12], [0, 0, 0], root],
      ['1 つだけの向き: 合計 √π/2', balls, 'sum', [far, 0, 1.3], [0, 0, 1.3], root / 2],
      ['並ぶ向きの最大 1', balls, 'max', [0, 0, 12], [0, 0, 0], 1],
      ['1 つだけの向きの最大も 1', balls, 'max', [far, 0, 1.3], [0, 0, 1.3], 1],
      ['同点なら手前の深さ', balls, 'depth', [0, 0, 12], [0, 0, 0], R - 1.3],
      ['負の値の合計', (x, y, z) => -hill(x, y, z), 'sum', [0, 0, 12], [0, 0, 0], -root],
      ['領域を通る長さ 4', (x, y, z) => sqrt(x * x + y * y + z * z) - 2, 'sum', [0, 0, 12], [0, 0, 0], 4, 'region'],
      ['ずれると 2√3', (x, y, z) => sqrt(x * x + y * y + z * z) - 2, 'sum', [1, 0, far], [1, 0, 0], 2 * sqrt(3), 'region'],
      ['領域に入る深さ', (x, y, z) => sqrt(x * x + y * y + z * z) - 2, 'depth', [0, 0, 12], [0, 0, 0], R - 2, 'region'],
      ['表示範囲の形: 半径 1 の中だけ', () => 1, 'sum', [3, 4, 9], [0, 0, 0], 2, 'mask'],
      ['値の無い所は足さない', (x, y, z) => (z > 0 ? 1 : NaN), 'sum', [0, 0, 12], [0, 0, 0], 3, 'part'],
    ]
    const numbers = cases.map(([name, f, mode, eye, target, want, kind]) => {
      const u = sightUniforms(uniforms(grid(f), kind === 'region'), lo, hi)
      if (kind === 'mask') {
        u.uMask.value = maskTexture(grid((x, y, z) => sqrt(x * x + y * y + z * z) - 1), n)
        u.uMasked.value = 1
      }
      // 半分だけ値のある格子は、縁が格子の 1 マスの中で決まらない
      const tol = Math.abs(want) * (kind === 'part' ? 0.03 : 0.02)
      const got = [above(u, mode, eye, target, want - tol), above(u, mode, eye, target, want + tol)]
      u.uTex.value.dispose()
      return { name, want: Number(want.toFixed(4)), ok: got[0] === true && got[1] === false }
    })
    if (!time) return { numbers, times: [] }

    // 1 コマの時間（読み戻しまで）。同じ格子・同じ視点・同じ大きさで、見せ方を替えながら順に回して、中央値
    const [w, h] = [800, 600]
    const target = new T.WebGLRenderTarget(w, h)
    const camera = new T.PerspectiveCamera(45, w / h, 0.1, 100)
    camera.position.set(6, 7, 6)
    camera.lookAt(0, 0, 0)
    const wave = grid((x, y, z) => Math.sin(x) * Math.sin(y) * Math.sin(z))
    const looks = ['透かし', '切り欠き', '霧', '合計', '一番大きい値', '深さ'].map((name, k) => {
      const base = uniforms(wave)
      base.uRange.value.set(-1, 1)
      base.uClamp.value = 1
      base.uShells.value.set([-0.75, -0.5, -0.25, 0, 0.25, 0.5, 0.75])
      base.uShellCount.value = 7
      if (k === 1) {
        base.uOpenAt.value.set(0, 0, 0)
        base.uOpenSide.value.set(1, 1, 1)
      }
      if (k < 3) return { name, mat: [createShellMaterial, createSolidMaterial, createVolumeMaterial][k](base), ms: [] }
      const u = sightUniforms(base, lo, hi)
      setMode(u, ['sum', 'max', 'depth'][k - 3])
      u.uFilm.value.set(...(k === 5 ? [0, 2 * R] : [-1, 1]))
      return { name, mat: createSightMaterial(u), ms: [] }
    })
    renderer.setRenderTarget(target)
    const pixel = new Uint8Array(4)
    for (let round = 0; round < 9; round++) for (const l of looks) {
      const box = new T.Mesh(geo, l.mat)
      scene.add(box)
      const t0 = performance.now()
      renderer.render(scene, camera)
      renderer.readRenderTargetPixels(target, 0, 0, 1, 1, pixel)
      // 1 回目はシェーダーの組み立てを含むので、別に覚える
      if (round > 0) l.ms.push(performance.now() - t0)
      else l.first = performance.now() - t0
      scene.remove(box)
    }
    const q = (xs, p) => [...xs].sort((a, b) => a - b)[Math.round(p * (xs.length - 1))]
    const gl = renderer.getContext()
    const info = gl.getExtension('WEBGL_debug_renderer_info')
    return { numbers, gpu: info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : '', times: looks.map((l) => ({ 見せ方: l.name, 中央値: Number(q(l.ms, 0.5).toFixed(1)), 最小: Number(q(l.ms, 0).toFixed(1)), 最大: Number(q(l.ms, 1).toFixed(1)), 初め: Number(l.first.toFixed(0)) })) }
  }, process.argv.includes('--time'))
  console.table(result.numbers)
  if (result.times.length) {
    console.log(result.gpu)
    console.table(result.times)
  }
  const bad = result.numbers.filter((r) => !r.ok)
  console.log(bad.length ? `合わない数 ${bad.length} 個` : '数は全部合った')
  if (bad.length) process.exitCode = 1
} finally {
  await browser?.close()
  await server.close()
}
