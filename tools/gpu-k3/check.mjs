// 文書 3 の K3: 深い拡大を GPU の摂動法で描く（web/src/lib/deepGpu.ts の deepComputeSource と、計算エンジンの差の式 fDelta・xDelta）の検査。
// 計算エンジンが作った材料（cargo run --profile fasttest --example k3_fixture）を、ブラウザの WebGL2 で何コマにも分けて回し、
// K2 の基準の実装（CPU の摂動法 Deep::pixel）の 160 × 120 画素の回数 n と比べる。ブラウザの選び方は G3 と同じ（tools/gpu-g3/browser.cjs）。
//
//   cd web && npm run test:gpu      （F7 の検査の後に回る）
//   node --experimental-strip-types --no-warnings tools/gpu-k3/check.mjs [fixture.json]
//
// 確かめること:
// 1. 基準の実装との突き合わせ: K2 の場所と幅（10^{-300} を除く）で、n（脱出しない画素は −1）が同じ画素が 98 % 以上。
//    幅 10^{-30} より細かい所は指数を分けた数の道。10^{-300} より深い所・浅い所で指数を分けた数の道を通したものは参考
// 2. 少しずつ描く状態の受け渡し: 1 コマ 2,000 回で描いたものと、1 コマ 37 回（何十コマにも分ける）で描いたものが、全部の画素で同じ
// 3. 時間: 幅 10^{-100}・N = 20,000・1920 × 1080 を、画面と同じ回数の決め方（コマの間隔で増減、上限 2,000）で描き終わるまで。
//    10 秒以内、描いている間のコマの間隔が 50 ms 以内
import { execFileSync } from 'child_process'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { fileURLToPath, pathToFileURL } from 'url'
import { createRequire } from 'module'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../..')
const require = createRequire(import.meta.url)
const { launchBrowser } = require('../gpu-g3/browser.cjs')
const deep = await import(pathToFileURL(path.join(root, 'web/src/lib/deepGpu.ts')).href)

let fixture = process.argv[2]
if (!fixture) {
  fixture = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'k3-')), 'fixture.json')
  execFileSync('cargo', ['run', '--profile', 'fasttest', '-q', '--example', 'k3_fixture', '--', fixture], { cwd: path.join(root, 'core'), stdio: 'inherit' })
}
const fx = JSON.parse(fs.readFileSync(fixture, 'utf8'))
for (const c of fx.cases) c.source = deep.deepComputeSource(c.glsl)
const shared = {
  vertex: deep.DEEP_VERTEX,
  count: deep.DEEP_COUNT_SOURCE,
  grid: deep.DEEP_COUNT_GRID,
  chunkMax: deep.DEEP_CHUNK_MAX,
  frameMs: deep.DEEP_FRAME_MS,
}

/** ページの中で: 1 つの場合を描く。chunk が数なら決まった回数、'auto' なら画面と同じ決め方（コマの間隔）で、描き終わるまで */
async function runCase(c, sh, chunkMode, ext) {
  const canvas = (window.__k3canvas ??= document.createElement('canvas'))
  const gl = (window.__k3gl ??= canvas.getContext('webgl2'))
  if (!gl) return { error: 'WebGL2 が使えない' }
  if (!gl.getExtension('EXT_color_buffer_float')) return { error: 'EXT_color_buffer_float が無い' }
  const dbg = gl.getExtension('WEBGL_debug_renderer_info')
  const renderer = dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER)
  const sh_ = (type, src) => {
    const s = gl.createShader(type)
    gl.shaderSource(s, src)
    gl.compileShader(s)
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s))
    return s
  }
  const program = (fs) => {
    const p = gl.createProgram()
    gl.attachShader(p, sh_(gl.VERTEX_SHADER, `#version 300 es\n${sh.vertex}`))
    gl.attachShader(p, sh_(gl.FRAGMENT_SHADER, `#version 300 es\n${fs}`))
    gl.bindAttribLocation(p, 0, 'position')
    gl.linkProgram(p)
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p))
    return p
  }
  let prog, countProg
  try {
    prog = program(c.source)
    countProg = program(sh.count)
  } catch (e) {
    return { error: String(e.message || e), renderer }
  }
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), gl.STATIC_DRAW)
  gl.enableVertexAttribArray(0)
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0)
  const tex = (w, h, data = null) => {
    const t = gl.createTexture()
    gl.bindTexture(gl.TEXTURE_2D, t)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, w, h, 0, gl.RGBA, gl.FLOAT, data)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST)
    return t
  }
  // 軌道（base64 の f32）
  const bin = atob(c.orbit)
  const bytes = new Uint8Array(bin.length)
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i)
  const orbit = new Float32Array(bytes.buffer)
  const rows = orbit.length / 4 / 4096
  const orbitTex = tex(4096, rows, orbit)
  const { w, h } = c
  const states = [0, 1].map(() => {
    const a = tex(w, h)
    const b = tex(w, h)
    const fb = gl.createFramebuffer()
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, a, 0)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT1, gl.TEXTURE_2D, b, 0)
    gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1])
    return { a, b, fb }
  })
  const g = sh.grid
  const countTex = tex(g, g)
  const countFb = gl.createFramebuffer()
  gl.bindFramebuffer(gl.FRAMEBUFFER, countFb)
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, countTex, 0)
  const u = (p, name) => gl.getUniformLocation(p, name)
  gl.useProgram(prog)
  gl.uniform1i(u(prog, 'uOrbit'), 0)
  gl.uniform1i(u(prog, 'uStateA'), 1)
  gl.uniform1i(u(prog, 'uStateB'), 2)
  gl.uniform1i(u(prog, 'uMaxIter'), c.maxIter)
  gl.uniform1i(u(prog, 'uLast'), c.len - 1)
  gl.uniform1i(u(prog, 'uExt'), ext ? 1 : 0)
  gl.uniform1i(u(prog, 'uRebase'), 1)
  gl.uniform1f(u(prog, 'uR'), c.radius)
  gl.uniform1f(u(prog, 'uDegree'), c.degree)
  // 画素 → 中心からのずれ ÷ 10^k（横の幅 = 1。1 画素 = 1/160。大きな画面は同じ幅の 1 画素を細かく）
  const s = 1 / (c.w === 160 ? 160 : c.w)
  gl.uniform2f(u(prog, 'uQ0'), 0, 0)
  gl.uniform2f(u(prog, 'uC'), w / 2, h / 2)
  gl.uniform2f(u(prog, 'uDx'), s, 0)
  gl.uniform2f(u(prog, 'uDy'), 0, s)
  gl.uniform2f(u(prog, 'uScale'), c.scale[0], c.scale[1])
  if (c.nBeta > 0) gl.uniform2fv(u(prog, 'uBeta'), new Float32Array(c.coefs.slice(0, 2 * c.nBeta)))
  if (c.nSigma > 0) gl.uniform2fv(u(prog, 'uSigma'), new Float32Array(c.coefs.slice(2 * c.nBeta, 2 * (c.nBeta + c.nSigma))))
  gl.useProgram(countProg)
  gl.uniform1i(u(countProg, 'uStateB'), 0)
  gl.uniform2i(u(countProg, 'uSize'), w, h)
  let cur = 0
  let first = true
  const pass = (chunk) => {
    const next = 1 - cur
    gl.useProgram(prog)
    gl.bindFramebuffer(gl.FRAMEBUFFER, states[next].fb)
    gl.viewport(0, 0, w, h)
    gl.activeTexture(gl.TEXTURE0)
    gl.bindTexture(gl.TEXTURE_2D, orbitTex)
    gl.activeTexture(gl.TEXTURE1)
    gl.bindTexture(gl.TEXTURE_2D, states[cur].a)
    gl.activeTexture(gl.TEXTURE2)
    gl.bindTexture(gl.TEXTURE_2D, states[cur].b)
    gl.uniform1i(u(prog, 'uFirst'), first ? 1 : 0)
    gl.uniform1i(u(prog, 'uChunk'), chunk)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
    cur = next
    first = false
  }
  const readCount = () => {
    gl.useProgram(countProg)
    gl.bindFramebuffer(gl.FRAMEBUFFER, countFb)
    gl.viewport(0, 0, g, g)
    gl.activeTexture(gl.TEXTURE0)
    gl.bindTexture(gl.TEXTURE_2D, states[cur].b)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
  }
  const result = { renderer }
  if (chunkMode === 'auto') {
    // 画面と同じ回数の決め方（deepGpu.ts の DeepChunk と同じ）。進み具合は区画ごとに数えたものを PBO と fence で非同期に読む
    let chunk = 32
    let last = 0
    let iters = 0
    let frames = 0
    let maxFrame = 0
    let maxChunk = 0
    const pending = []
    const t0 = performance.now()
    let doneAt = 0
    let progressAt = []
    await new Promise((resolve) => {
      const frame = (now) => {
        if (last > 0) {
          const dt = now - last
          if (frames > 1) maxFrame = Math.max(maxFrame, dt)
          if (dt > sh.frameMs * 1.5) chunk = Math.max(4, Math.floor(chunk * 0.6))
          else if (dt < sh.frameMs * 0.8) chunk = Math.min(sh.chunkMax, Math.ceil(chunk * 1.4) + 1)
        }
        last = now
        pass(chunk)
        iters += chunk
        frames++
        maxChunk = Math.max(maxChunk, chunk)
        readCount()
        const pbo = gl.createBuffer()
        gl.bindBuffer(gl.PIXEL_PACK_BUFFER, pbo)
        gl.bufferData(gl.PIXEL_PACK_BUFFER, g * g * 16, gl.STREAM_READ)
        gl.readPixels(0, 0, g, g, gl.RGBA, gl.FLOAT, 0)
        gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null)
        pending.push({ pbo, sync: gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0), iters })
        gl.flush()
        let finished = iters >= c.maxIter + 1
        while (pending.length && gl.clientWaitSync(pending[0].sync, 0, 0) !== gl.TIMEOUT_EXPIRED) {
          const p = pending.shift()
          const out = new Float32Array(g * g * 4)
          gl.bindBuffer(gl.PIXEL_PACK_BUFFER, p.pbo)
          gl.getBufferSubData(gl.PIXEL_PACK_BUFFER, 0, out)
          gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null)
          gl.deleteBuffer(p.pbo)
          gl.deleteSync(p.sync)
          let done = 0
          let all = 0
          for (let k = 0; k < out.length; k += 4) {
            done += out[k]
            all += out[k + 1]
          }
          progressAt.push([Math.round(performance.now() - t0), Math.round((1000 * done) / all) / 10])
          if (done >= all) finished = true
        }
        if (finished) {
          gl.finish()
          doneAt = performance.now()
          for (const p of pending) {
            gl.deleteBuffer(p.pbo)
            gl.deleteSync(p.sync)
          }
          resolve()
        } else requestAnimationFrame(frame)
      }
      requestAnimationFrame(frame)
    })
    Object.assign(result, { ms: Math.round(doneAt - t0), frames, maxFrame: Math.round(maxFrame * 10) / 10, maxChunk, iters, progress: progressAt.filter((_, i) => i % Math.max(1, Math.floor(progressAt.length / 8)) === 0) })
  } else {
    let iters = 0
    while (iters < c.maxIter + 1) {
      pass(chunkMode)
      iters += chunkMode
    }
  }
  // 状態 B（ν, n, m, リベースの回数）を読む（大きな画面は読まない）
  if (w * h <= 160 * 120) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, states[cur].fb)
    gl.readBuffer(gl.COLOR_ATTACHMENT1)
    const px = new Float32Array(w * h * 4)
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, px)
    gl.readBuffer(gl.COLOR_ATTACHMENT0)
    const n = new Array(w * h)
    let maxReb = 0
    let undone = 0
    for (let k = 0; k < w * h; k++) {
      const nu = px[4 * k]
      n[k] = nu < -1.5 ? -2 : nu < 0 ? -1 : px[4 * k + 1]
      if (nu < -1.5) undone++
      maxReb = Math.max(maxReb, px[4 * k + 3])
    }
    Object.assign(result, { n, maxReb, undone })
  }
  for (const st of states) {
    gl.deleteTexture(st.a)
    gl.deleteTexture(st.b)
    gl.deleteFramebuffer(st.fb)
  }
  gl.deleteTexture(orbitTex)
  gl.deleteTexture(countTex)
  gl.deleteFramebuffer(countFb)
  gl.deleteProgram(prog)
  gl.deleteProgram(countProg)
  gl.deleteBuffer(buf)
  return result
}

const browser = await launchBrowser()
const page = await browser.newPage()
await page.setContent('<!doctype html><title>k3</title>')
await page.addScriptTag({ content: runCase.toString() })
// 指数を分けた数をいつも使うか（確かめる用の uExt。ふだんは画素ごとに |δ| で選ぶ）
const extOf = (c) => !!c.forceExt
// 道: |δ| < 2^{-60} の間は指数を分けた数（マンデルブロ集合・ジュリア集合の D_PLAIN_EXP）。画素の間隔 10^k / 160 が 2^{-60} より小さければ、初めは指数を分けた数
const pathOf = (c) => (c.forceExt ? '指数を分けた数（いつも）' : c.k - Math.log10(160) < -60 * Math.log10(2) ? '指数を分けた数 → vec2' : 'vec2')
let failed = 0
let gpu = ''
console.log('| 場所 | 幅 | 道 | 違う n の数 | GPU と K2 の n が同じ | 2,000 回ずつと 37 回ずつ | リベースの最大 | 合格 |')
console.log('|---|---|---|---|---|---|---|---|')
const timings = []
for (const c of fx.cases) {
  const ext = extOf(c)
  if (!c.compare) {
    timings.push(c)
    continue
  }
  const r = await page.evaluate(([c, sh, ext]) => runCase(c, sh, 2000, ext), [c, shared, ext]).catch((e) => ({ error: String(e) }))
  if (r.error) {
    console.log(`| ✗ ${c.name} | 1e${c.k} | 誤り: ${r.error.split('\n')[0]} | | | | | ✗ |`)
    failed++
    continue
  }
  gpu = r.renderer
  const r2 = await page.evaluate(([c, sh, ext]) => runCase(c, sh, 37, ext), [c, shared, ext])
  const total = c.w * c.h
  let same = 0
  for (let i = 0; i < total; i++) if (r.n[i] === c.n[i]) same++
  let same2 = 0
  for (let i = 0; i < total; i++) if (r.n[i] === r2.n[i]) same2++
  const rate = same / total
  const ok = (!c.strict || rate >= 0.98) && same2 === total && r.undone === 0
  if (!ok) failed++
  console.log(
    `| ${ok ? '' : '✗ '}${c.name}${c.strict ? '' : '（参考）'} | $10^{${c.k}}$ | ${pathOf(c)} | ${c.distinct} | ${(rate * 100).toFixed(2)} % | ${same2 === total ? '同じ' : `${total - same2} 画素違う`} | ${r.maxReb} | ${ok ? '○' : '✗'} |`,
  )
}
console.log(`\nGPU: ${gpu}\n`)
for (const c of timings) {
  const r = await page.evaluate(([c, sh, ext]) => runCase(c, sh, 'auto', ext), [c, shared, extOf(c)]).catch((e) => ({ error: String(e) }))
  if (r.error) {
    console.log(`✗ ${c.name}: ${r.error}`)
    failed++
    continue
  }
  const ok = r.ms <= 10000 && r.maxFrame <= 50
  if (!ok && c.strict && c.name.includes('c = i')) failed++
  console.log(
    `${ok ? '○' : '✗'} ${c.name}・幅 1e${c.k}・N = ${c.maxIter}・${c.w} × ${c.h}: ${r.ms} ms（${r.frames} コマ、コマの間隔の最大 ${r.maxFrame} ms、1 コマの回数の最大 ${r.maxChunk}）` +
      `\n   進み具合 [ms, %]: ${JSON.stringify(r.progress)}`,
  )
}
await browser.close()
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
