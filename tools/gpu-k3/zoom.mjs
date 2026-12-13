// node tools/gpu-k3/zoom.mjs [幅 高さ]。描画命令から読み戻しまでを測る（画面提示時間とは異なる）。
import { execFileSync } from 'node:child_process'
import { createRequire } from 'node:module'
import { FRACTAL_ESCAPE } from '../../web/src/lib/fractalMaterial.ts'
import { plainComputeSource } from '../../web/src/lib/deepGpu.ts'
import { launchBrowser } from '../gpu-g3/browser.cjs'

const [points, ...lines] = execFileSync('cargo', ['run', '-q', '--example', 'zoom_fixture'],
  { cwd: new URL('../../core/', import.meta.url), encoding: 'utf8' }).split('\n')
const rule = lines.join('\n')
if (!rule.includes('#define F_MANDELBROT')) throw Error('標準形が認識されていない')
const browser = process.env.CHROME_BIN
  ? await createRequire(new URL('../../web/package.json', import.meta.url))('playwright-core').chromium.launch({
      executablePath: process.env.CHROME_BIN, args: ['--enable-unsafe-swiftshader'] })
  : await launchBrowser()
try {
  const page = await browser.newPage()
  const result = await page.evaluate(run, {
    w: Number(process.argv[2] ?? 160), h: Number(process.argv[3] ?? 90),
    points: JSON.parse(points), escape: rule + '\n' + FRACTAL_ESCAPE,
    plain: plainComputeSource(rule), julia: plainComputeSource(rule, true),
  })
  console.log(JSON.stringify(result))
} finally {
  await browser.close()
}

function run({ w, h, points, escape, plain, julia }) {
  const gl = document.createElement('canvas').getContext('webgl2')
  if (!gl?.getExtension('EXT_color_buffer_float')) throw Error('RGBA32F unavailable')
  const dbg = gl.getExtension('WEBGL_debug_renderer_info')
  const renderer = gl.getParameter(dbg?.UNMASKED_RENDERER_WEBGL ?? gl.RENDERER)
  function program(fragment) {
    const p = gl.createProgram()
    function attach(type, src) {
      const s = gl.createShader(type)
      gl.shaderSource(s, '#version 300 es\n' + src)
      gl.compileShader(s)
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(s))
      gl.attachShader(p, s)
    }
    attach(gl.VERTEX_SHADER, 'void main(){gl_Position=vec4(gl_VertexID==1?3.:-1.,gl_VertexID==2?3.:-1.,0.,1.);}')
    attach(gl.FRAGMENT_SHADER, fragment)
    gl.linkProgram(p)
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(p))
    return p
  }
  const direct = (enabled, probe = false) => program(`precision highp float;
precision highp int;
${enabled ? '' : '#define F_NO_INTERIOR 1'}
${escape}
uniform vec2 uQ0, uDx, uDy, uC;
layout(location = 0) out vec4 value;
void main(){
  vec2 d = gl_FragCoord.xy - uC;
  vec2 q = uQ0 + d.x * uDx + d.y * uDy;
  float skip = 0.;
#if defined(F_TEST_INTERIOR) && ${probe ? 1 : 0}
  skip = fInterior(q, fStart(q), uR) ? 1. : 0.;
#endif
  value = vec4(fEscape(q), skip, 1.);
}`)
  const before = direct(false), after = direct(true), probe = direct(true, true), split = program(plain), small = program(julia)
  const buffers = [gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]
  gl.bindFramebuffer(gl.FRAMEBUFFER, gl.createFramebuffer())
  const textures = buffers.map(attachment => {
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture())
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, w, h)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, attachment, gl.TEXTURE_2D, gl.getParameter(gl.TEXTURE_BINDING_2D), 0)
    return gl.getParameter(gl.TEXTURE_BINDING_2D)
  })
  gl.bindTexture(gl.TEXTURE_2D, null)
  if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) throw Error('incomplete framebuffer')
  function draw(p, x, y, width, { radius = 2, start = 0, skip = true, chunk = 1, resume = false, single = false, timing = false } = {}) {
    const progressive = p === split || p === small
    gl.viewport(0, 0, single ? 1 : w, single ? 1 : h)
    gl.drawBuffers(progressive ? buffers : [buffers[0]])
    gl.readBuffer(buffers[Number(progressive)])
    gl.useProgram(p)
    const u = name => gl.getUniformLocation(p, name)
    gl.uniform1i(u('uFirst'), resume ? 0 : 1)
    if (resume) {
      // 前のバッチの状態を読み、別の 2 枚に続きの結果を書く。
      textures.forEach((tex, i) => {
        gl.activeTexture(gl.TEXTURE0 + i)
        gl.bindTexture(gl.TEXTURE_2D, gl.createTexture())
        gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, w, h)
        gl.framebufferTexture2D(gl.FRAMEBUFFER, buffers[i], gl.TEXTURE_2D, gl.getParameter(gl.TEXTURE_BINDING_2D), 0)
        gl.bindTexture(gl.TEXTURE_2D, tex)
        gl.uniform1i(u(i ? 'uStateB' : 'uStateA'), i)
      })
    }
    gl.uniform1i(u('uSkipInterior'), Number(skip))
    gl.uniform1i(u('uChunk'), chunk)
    gl.uniform1i(u('uMaxIter'), 2000)
    gl.uniform1f(u('uDegree'), 0) // 整数の脱出回数で比較
    gl.uniform1f(u('uParam[0]'), start)
    gl.uniform1f(u('uR'), radius)
    gl.uniform2f(u('uQ0'), x, y)
    gl.uniform2f(u('uC'), w / 2, h / 2)
    gl.uniform2f(u('uDx'), width / w, 0)
    gl.uniform2f(u('uDy'), 0, width / w)
    const full = !single && !timing
    const data = new Float32Array(full ? w * h * 4 : 4)
    const t = performance.now()
    gl.drawArrays(gl.TRIANGLES, 0, 3)
    gl.readPixels(0, 0, full ? w : 1, full ? h : 1, gl.RGBA, gl.FLOAT, data)
    const ms = performance.now() - t
    if (gl.getError()) throw Error('WebGL draw failed')
    return { data, ms }
  }
  let skipped = 0
  for (const [x, y, n] of points) {
    const d = draw(probe, x, y, 0, { single: true }).data
    const b = draw(split, x, y, 0, { single: true }).data
    if ((b[0] === -1) !== !!d[2]) throw Error('経路間の内部判定が異なる')
    if (d[2]) {
      if (n !== -1 || d[0] !== -1) throw Error(`誤省略 ${x},${y}`)
      skipped++
    }
  }
  if (!skipped) throw Error('省略なし')
  for (const [x, y] of [[0.25, 0], [-1.25, 0], [-1, 0.25], [-0.75, 0]]) {
    if (draw(probe, x, y, 0, { single: true }).data[2]) throw Error('境界で省略')
  }
  for (const options of [{ radius: 1.5 }, { start: 0.1 }, { skip: false }]) {
    if (draw(split, -1, 0, 0, { ...options, single: true }).data[0] !== -2) throw Error('分割の適用条件')
    if (options.skip !== false && draw(probe, -1, 0, 0, { ...options, single: true }).data[2]) throw Error('一括の適用条件')
  }
  if (draw(small, -1, 0, 0, { single: true }).data[0] !== -2) throw Error('ジュリア集合で省略')
  const baseline = draw(before, -0.75, 0, 3.5).data
  const optimized = draw(after, -0.75, 0, 3.5).data
  draw(split, -0.75, 0, 3.5, { chunk: 37 })
  const progressive = draw(split, -0.75, 0, 3.5, { chunk: 1964, resume: true }).data
  for (let i = 0; i < baseline.length; i += 4) {
    if (baseline[i] !== optimized[i] || baseline[i] !== progressive[i]) throw Error(`回数の差 ${i / 4} ${baseline[i]} ${optimized[i]} ${progressive[i]}`)
  }
  const samples = [[], []]
  for (let round = 0; round < 5; round++) {
    for (const x of [-0.9, -0.75, -0.6, -0.75]) {
      for (const i of round % 2 ? [1, 0] : [0, 1]) {
        samples[i].push(draw([before, after][i], x, 0, 3.5, { timing: true }).ms)
      }
    }
  }
  const p95 = samples.map(a => [...a].sort((a, b) => a - b)[Math.ceil(a.length * 0.95) - 1])
  return { renderer, w, h, maxIter: 2000, skipped, checked: points.length, p95, samples }
}
