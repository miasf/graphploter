// 2D の画素ごとの描き方を変えた前後で、サンプルの絵が変わらないかを比べる（ブラウザの WebGL2 で、同じ GLSL を 2 つの材質で描く）。
//
//   figure_check --one 行.tsv --glsl > 行.jsonl      （core/scripts/figures/README.md）
//   git show <前の版>:web/src/lib/gpu2dMaterial.ts > web/src/lib/zzOld.ts
//   node --experimental-strip-types --no-warnings tools/gpu-g4/compare.mjs 行.jsonl [web/src/lib/zzOld.ts] [前の GLSL の 行.jsonl]
//
// 1 行ずつ、濃さが 0.3 より大きく違う画素の数（増えた・減った）と、2 回目からの 1 コマの時間（前・後。ms）を出す
import path from 'path'
import { readFileSync } from 'fs'
import { fileURLToPath, pathToFileURL } from 'url'
import { createRequire } from 'module'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../..')
const { launchBrowser } = createRequire(import.meta.url)('../gpu-g3/browser.cjs')
const load = (p) => import(pathToFileURL(path.resolve(root, p)).href)
const now = await load('web/src/lib/gpu2dMaterial.ts')
const was = await load(process.argv[3] ?? 'web/src/lib/zzOld.ts')
const read = (p) => readFileSync(p, 'utf8').split('\n').filter((l) => l.startsWith('{')).map((l) => JSON.parse(l.replace(/\\u\{([0-9a-f]+)\}/g, (_, h) => JSON.stringify(String.fromCodePoint(parseInt(h, 16))).slice(1, -1)))).filter((c) => c.glsl && !c.glsl.includes('#define G_VALUE'))
const rows = read(process.argv[2])
const before = new Map(read(process.argv[4] ?? process.argv[2]).map((r) => [r.src, r]))

function render({ glsl, frag, view, affine, values }) {
  const n = 360
  const c = (globalThis.__c ??= document.createElement('canvas'))
  c.width = n
  c.height = n
  const gl = (globalThis.__gl ??= c.getContext('webgl2', { premultipliedAlpha: false, antialias: false }))
  const sh = (type, src) => {
    const s = gl.createShader(type)
    gl.shaderSource(s, src)
    gl.compileShader(s)
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s))
    return s
  }
  const prog = gl.createProgram()
  const t0 = performance.now()
  try {
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, '#version 300 es\nin vec2 aPos;\nvoid main() { gl_Position = vec4(aPos, 0.0, 1.0); }'))
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, `#version 300 es\nprecision highp float; precision highp int;\nlayout(location = 0) out highp vec4 pc_fragColor;\n#define gl_FragColor pc_fragColor\n${glsl}\n${frag.replace('#include <colorspace_fragment>', '')}`))
  } catch (e) {
    return { error: String(e.message || e) }
  }
  gl.linkProgram(prog)
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return { error: gl.getProgramInfoLog(prog) }
  gl.useProgram(prog)
  const u = (name) => gl.getUniformLocation(prog, name)
  const [x0, x1, y0, y1] = view
  gl.uniform2f(u('uQ0'), (x0 + x1) / 2, (y0 + y1) / 2)
  gl.uniform2f(u('uC'), n / 2, n / 2)
  gl.uniform2f(u('uDx'), (x1 - x0) / n, 0)
  gl.uniform2f(u('uDy'), 0, (y1 - y0) / n)
  gl.uniform1i(u('uIters'), 700)
  if (affine.length) {
    const k = [...Array(affine.length / 4).keys()]
    gl.uniform3fv(u('uPA'), k.flatMap((i) => affine.slice(4 * i, 4 * i + 3)))
    gl.uniform1fv(u('uPb'), k.map((i) => affine[4 * i + 3]))
  }
  if (values.length) gl.uniform1fv(u('uParam'), values)
  gl.uniform3f(u('uColor'), 1, 1, 1)
  gl.uniform1f(u('uWidth'), 3)
  gl.uniform1f(u('uRatio'), 1)
  gl.uniform1f(u('uFill'), 0.5)
  gl.uniform1f(u('uGridWidth'), 1)
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const loc = gl.getAttribLocation(prog, 'aPos')
  gl.enableVertexAttribArray(loc)
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0)
  gl.viewport(0, 0, n, n)
  const px = new Uint8Array(n * n * 4)
  const draw = () => {
    gl.clearColor(0, 0, 0, 0)
    gl.clear(gl.COLOR_BUFFER_BIT)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
    gl.readPixels(0, 0, n, n, gl.RGBA, gl.UNSIGNED_BYTE, px)
  }
  draw()
  const first = performance.now() - t0
  let frame = Infinity
  for (let i = 0; i < 4; i++) {
    const t = performance.now()
    draw()
    frame = Math.min(frame, performance.now() - t)
  }
  gl.deleteProgram(prog)
  return { alpha: Array.from({ length: n * n }, (_, i) => px[4 * i + 3]), first, frame }
}

const browser = await launchBrowser()
const sum = [0, 0, 0, 0]
let next = 0
let changed = 0
await Promise.all([0, 1, 2].map(async () => {
  const page = await browser.newPage()
  while (next < rows.length) {
    const c = rows[next++]
    const old = before.get(c.src) ?? c
    const a = await page.evaluate(render, { ...old, glsl: (was.rimDefine?.(old.glsl) ?? '') + old.glsl, frag: was.GPU2D_FRAGMENT })
    const b = await page.evaluate(render, { ...c, glsl: (now.rimDefine?.(c.glsl) ?? '') + c.glsl, frag: now.GPU2D_FRAGMENT })
    if (a.error || b.error) {
      console.log(`✗ ${c.src}\t${(a.error ?? b.error).split('\n')[0]}`)
      continue
    }
    let more = 0
    let less = 0
    a.alpha.forEach((v, i) => {
      if (b.alpha[i] - v > 76) more++
      if (v - b.alpha[i] > 76) less++
    })
    ;[a.first, b.first, a.frame, b.frame].forEach((v, i) => (sum[i] += v))
    if (more + less > 0) changed++
    if (more + less > 0 || b.frame > 1.3 * a.frame + 1) console.log(`${c.src}\t増 ${more}・減 ${less}\t${a.frame.toFixed(1)} → ${b.frame.toFixed(1)} ms（初め ${a.first.toFixed(0)} → ${b.first.toFixed(0)}）`)
  }
}))
await browser.close()
console.log(`${rows.length} 行のうち、絵の変わった行 ${changed}。初めの 1 コマの合計 ${sum[0].toFixed(0)} → ${sum[1].toFixed(0)} ms、2 コマ目から ${sum[2].toFixed(0)} → ${sum[3].toFixed(0)} ms`)
