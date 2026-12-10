// 文書 3 の F1: 命令列から作った複素数の GLSL（Program::to_glsl_complex）を WebGL2 で計算し、Rust の値と比べる。
//
//   cd web && npm run test:gpu                       （= check.cjs の後に node ../tools/gpu-g3/complex.cjs）
//   node tools/gpu-g3/complex.cjs [fixture.json]     （fixture を省くと cargo run --profile fasttest --example glsl_complex_fixture で作る）
//   ブラウザの選び方（手元の Chrome と本物の GPU・SwiftShader）は browser.cjs（CHROME_CHANNEL・GPU_ANGLE）
//
// 確かめること（式ごと）:
// - 乱数の点（1000 個。|z| ≤ 4）: Rust の値が有限な点で、相対誤差 |GLSL − Rust| / max(1, |Rust|)（複素数の絶対値）が 1e-4 以下
// - 主値の切れ目のすぐ上・下（虚部 ±1e-6。虚軸の切れ目は実部 ±1e-6）: 同じく 1e-4 以下で、Rust と同じ側（誤差 1e-2 未満。
//   反対側の値とは π や 2√|x| ほど離れる）
// - 切れ目のちょうど上（+0・−0）: Rust と同じ値（Rust は引数の虚部の −0 を +0 にそろえる）
// 「精度の確かめに使う」式（strict）で、外れが 1 つでもあると失敗にする。CI では回さない（GPU・ブラウザが要る）。
const { execFileSync } = require('child_process')
const fs = require('fs')
const os = require('os')
const path = require('path')
const { launchBrowser } = require('./browser.cjs')

const root = path.resolve(__dirname, '../..')
let fixture = process.argv[2]
if (!fixture) {
  fixture = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'glslc-')), 'fixture.json')
  execFileSync('cargo', ['run', '--profile', 'fasttest', '-q', '--example', 'glsl_complex_fixture', '--', fixture], { cwd: path.join(root, 'core'), stdio: 'inherit' })
}
const cases = JSON.parse(fs.readFileSync(fixture, 'utf8'))

/** ページの中で 1 式を計算する。入力は 1 点 1 テクセル（RGBA に変数を 4 つまで）、出力は RG に実部・虚部 */
function runCase(c) {
  const n = c.points.length
  const canvas = document.createElement('canvas')
  canvas.width = n
  canvas.height = 1
  const gl = canvas.getContext('webgl2')
  if (!gl) return { error: 'WebGL2 が使えない' }
  if (!gl.getExtension('EXT_color_buffer_float')) return { error: 'EXT_color_buffer_float が無い' }
  const dbg = gl.getExtension('WEBGL_debug_renderer_info')
  const renderer = dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER)
  const comps = ['x', 'y', 'z', 'w']
  const arr = Math.max(c.nin, 1)
  const fill = Array.from({ length: c.nin }, (_, k) => `p[${k}] = t.${comps[k]};`).join(' ')
  const vs = `#version 300 es
in vec2 aPos; void main() { gl_Position = vec4(aPos, 0.0, 1.0); }`
  const fs = `#version 300 es
precision highp float; precision highp int; precision highp sampler2D;
uniform sampler2D uIn;
out vec4 o;
${c.glsl}
void main() {
  vec4 t = texelFetch(uIn, ivec2(int(gl_FragCoord.x), 0), 0);
  float p[${arr}]; p[0] = 0.0; ${fill}
  o = vec4(F(p), 0.0, 0.0);
}`
  const sh = (type, src) => {
    const s = gl.createShader(type)
    gl.shaderSource(s, src)
    gl.compileShader(s)
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s))
    return s
  }
  const prog = gl.createProgram()
  try {
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, vs))
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, fs))
  } catch (e) {
    return { error: String(e.message || e) }
  }
  gl.linkProgram(prog)
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return { error: gl.getProgramInfoLog(prog) }
  gl.useProgram(prog)
  const data = new Float32Array(n * 4)
  for (let i = 0; i < n; i++) for (let k = 0; k < c.nin; k++) data[i * 4 + k] = c.points[i][k]
  const tex = gl.createTexture()
  gl.activeTexture(gl.TEXTURE0)
  gl.bindTexture(gl.TEXTURE_2D, tex)
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, n, 1, 0, gl.RGBA, gl.FLOAT, data)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST)
  gl.uniform1i(gl.getUniformLocation(prog, 'uIn'), 0)
  if (c.params.length) gl.uniform1fv(gl.getUniformLocation(prog, 'uParam'), new Float32Array(c.params))
  const outTex = gl.createTexture()
  gl.bindTexture(gl.TEXTURE_2D, outTex)
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, n, 1, 0, gl.RGBA, gl.FLOAT, null)
  const fb = gl.createFramebuffer()
  gl.bindFramebuffer(gl.FRAMEBUFFER, fb)
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, outTex, 0)
  gl.bindTexture(gl.TEXTURE_2D, tex)
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const loc = gl.getAttribLocation(prog, 'aPos')
  gl.enableVertexAttribArray(loc)
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0)
  gl.viewport(0, 0, n, 1)
  gl.drawArrays(gl.TRIANGLES, 0, 3)
  const out = new Float32Array(n * 4)
  gl.readPixels(0, 0, n, 1, gl.RGBA, gl.FLOAT, out)
  const enc = (v) => (Number.isFinite(v) ? v : String(v))
  return { renderer, out: Array.from(out, enc) }
}

const dec = (v) => (typeof v === 'string' ? Number(v) : v)

;(async () => {
  const browser = await launchBrowser()
  const page = await browser.newPage()
  await page.setContent('<!doctype html><title>f1</title>')
  const rows = []
  let failed = 0
  let renderer = ''
  for (const c of cases) {
    const res = await page.evaluate(runCase, c)
    if (res.error) {
      console.log(`✗ ${c.src}: ${res.error}`)
      failed++
      continue
    }
    renderer = res.renderer
    const o = res.out.map(dec)
    const st = { r: [0, 0, 0], off: [0, 0, 0, 0], on: [0, 0, 0] } // [点の数, 外れ, 誤差の最大]（off は 4 つ目に同じ側の数）
    const worst = []
    for (let i = 0; i < c.points.length; i++) {
      const rv = c.values[i]
      if (rv === null) continue
      const [gr, gi] = [o[i * 4], o[i * 4 + 1]]
      const e = Number.isFinite(gr) && Number.isFinite(gi) ? Math.hypot(gr - rv[0], gi - rv[1]) / Math.max(1, Math.hypot(rv[0], rv[1])) : Infinity
      const k = c.kinds[i]
      const s = k === 'r' ? st.r : k === 'c+' || k === 'c-' ? st.off : st.on
      s[0]++
      s[2] = Math.max(s[2], e)
      if (!(e <= 1e-4)) {
        s[1]++
        if (worst.length < 3) worst.push(`${k} (${c.points[i].slice(0, 2).join(', ')}): GLSL ${gr}, ${gi} / Rust ${rv[0]}, ${rv[1]}`)
      }
      if (s === st.off && e < 1e-2) s[3]++
    }
    const ok = !c.strict || (st.r[1] === 0 && st.off[1] === 0 && st.on[1] === 0)
    if (!ok) failed++
    rows.push({ src: c.src, strict: c.strict, ok, st, worst })
  }
  await browser.close()
  const sci = (x) => (Number.isFinite(x) ? x.toExponential(1) : '∞')
  console.log(`GPU: ${renderer}\n`)
  console.log('| 式 | 乱数の点の相対誤差の最大 | 外れ | 切れ目の上下（±1e-6）の相対誤差の最大 | 同じ側 | 切れ目の上（±0）の相対誤差の最大 |')
  console.log('|---|---|---|---|---|---|')
  for (const r of rows) {
    const { st } = r
    const off = st.off[0] ? `${sci(st.off[2])} | ${st.off[3]}/${st.off[0]}` : '- | -'
    const on = st.on[0] ? sci(st.on[2]) : '-'
    console.log(`| ${r.ok ? '' : '✗ '}\`${r.src}\`${r.strict ? '' : '（参考）'} | ${sci(st.r[2])} | ${st.r[1]}/${st.r[0]} | ${off} | ${on} |`)
  }
  for (const r of rows) if (r.worst.length) console.log(`\n${r.src}:\n  ${r.worst.join('\n  ')}`)
  console.log(failed ? `\n${failed} 式が失敗` : `\n全部の式で合格（${rows.length} 式）`)
  process.exit(failed ? 1 : 0)
})()
