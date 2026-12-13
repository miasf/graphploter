// node tools/motion-check/numeric.mjs [before-dir] [after-dir]
// 同じ Chrome で順序を交互にして測る。解像度・範囲は固定、パラメータだけを動かす。
import { createRequire } from 'node:module'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
const { chromium } = createRequire(new URL('../../web/package.json', import.meta.url))('playwright-core')
const dirs = process.argv.slice(2)
if (!dirs.length) dirs.push('web/src/wasm-core')
const frames = Number(process.env.NUMERIC_FRAMES ?? 32)
if (!Number.isSafeInteger(frames) || frames < 32) throw Error('NUMERIC_FRAMES must be an integer >= 32')
const table = name => readFileSync(new URL('../../core/tests/data/' + name + '.inc', import.meta.url), 'utf8')
  .split(/\r?\n/).filter(line => line.trim().startsWith('("'))
  .map(line => JSON.parse('[' + line.trim().slice(1, -2) + ']'))
const names = ['digamma', 'polygamma', 'besselJ', 'besselY', 'hankelH1', 'hankelH2', 'sphericalJ', 'sphericalY', 'hermiteH', 'ellipticPi', 'gegenbauerC', 'hyp2F1']
const points = table('special_n10').filter(([name]) => names.includes(name))
const bounds = new Map(table('special_n10_bound'))
if (!names.every(name => points.some(row => row[0] === name) && bounds.has(name))) throw Error('missing reference data')
const browser = await chromium.launch({ channel: 'chrome' })
try {
  const page = await browser.newPage()
  await page.route('http://localhost/**', route => {
    const [, id, file] = new URL(route.request().url()).pathname.split('/')
    if (!file) return route.fulfill({ contentType: 'text/html', body: '<title>numeric</title>' })
    if (!['graph_core.js', 'graph_core_bg.wasm'].includes(file)) return route.abort()
    return route.fulfill({ body: readFileSync(resolve(dirs[Number(id)], file)),
      contentType: file.endsWith('.js') ? 'text/javascript' : 'application/wasm' })
  })
  await page.goto('http://localhost/')
  console.log(browser.version(), dirs, frames)
  // NUMERIC_PROFILE=1 は時間比較とは別に 1 版ずつ実行する。
  const profiler = process.env.NUMERIC_PROFILE === '1' ? await page.context().newCDPSession(page) : null
  if (profiler) {
    await profiler.send('Profiler.enable')
    await profiler.send('Profiler.start')
  }
  const results = await page.evaluate(async ({ count, frames }) => {
    const cores = []
    for (let i = 0; i < count; i++) {
      const api = await import('/' + i + '/graph_core.js')
      const { memory } = await api.default()
      cores.push({ api, memory })
    }
    const domain = [-3, 3, -3, 3, -3, 3]
    const results = []
    for (const expr of ['sin(x+y+a)', 'sqrt(4-x^2-y^2)+a', 'floor(x+a)+floor(y)',
      'polygamma(1,8+x+y+a)', 'Re(polygamma(3,x+y*i+8+a))', 'Re(polygamma(3,x+y*i-20+a))',
      'Re(digamma(x+y*i-20+a))', 'x^2+y^2+z^2=4+a']) {
      const stats = cores.map(() => ({ times: [], vertices: 0 }))
      for (let frame = -6; frame < frames; frame++) {
        let reference
        for (let j = 0; j < count; j++) {
          const id = frame % 2 ? count - j - 1 : j
          const { api, memory } = cores[id], s = stats[id]
          const start = performance.now()
          const m = api.plot(expr, domain, 96, 48, '', [], 'a', [0.127 + (frame % 512) / 1024, 0],
            '', 3, [0, 1, 2], [0, 0, 0], Array(6).fill(NaN), '', [], 16,
            Array(10).fill(0), Array(5).fill(0), 0, 0, false, false, 1, false, 1)
          const p = m.take_positions()
          const indices = m.take_indices()
          const normals = m.take_normals()
          m.free()
          const elapsed = performance.now() - start
          if (!p.length || !p.every(Number.isFinite)) throw Error(expr + ': invalid mesh')
          if (!indices.length || normals.length !== p.length || !normals.every(Number.isFinite)) throw Error(expr + ': invalid triangles')
          if (!expr.includes('gamma')) {
            const buffers = [p, indices, normals]
            if (reference && buffers.some((a, k) => a.length !== reference[k].length ||
              a.some((v, i) => !Object.is(v, reference[k][i])))) throw Error(expr + ': mesh changed')
            reference = buffers
          }
          if (frame < 0) continue
          if (!frame) s.initial = memory.buffer.byteLength
          s.times.push(elapsed)
          s.vertices += p.length / 3
          s.growth = memory.buffer.byteLength - s.initial
        }
      }
      for (const [id, { times, vertices, growth }] of stats.entries()) {
        times.sort((a, b) => a - b)
        const median = (times[Math.floor((frames - 1) / 2)] + times[Math.floor(frames / 2)]) / 2
        results.push({ expr, id, vertices, growth, median, p95: times[Math.ceil(frames * 0.95) - 1], max: times.at(-1) })
      }
    }
    return results
  }, { count: dirs.length, frames })
  console.table(results)
  if (profiler) {
    const { profile } = await profiler.send('Profiler.stop')
    const hits = new Map()
    for (const { callFrame, hitCount } of profile.nodes) {
      const name = callFrame.functionName || callFrame.url || '(anonymous)'
      hits.set(name, (hits.get(name) ?? 0) + (hitCount ?? 0))
    }
    for (const [name, samples] of [...hits].sort((a, b) => b[1] - a[1]).slice(0, 20)) {
      console.log((samples * 100 / profile.samples.length).toFixed(1) + '%', name.slice(0, 150))
    }
    await profiler.detach()
  }
  // 時間の計測とは別に、同じ WASM の数値を参照値と比べる。最後が検査対象。
  const accuracy = await page.evaluate(async ({ points, count }) => {
    const results = []
    for (let id = 0; id < count; id++) {
      const api = await import('/' + id + '/graph_core.js')
      const errors = {}
      for (const [name, expr, re, im] of points) {
        try {
          const dr = api.eval_constant('Re(' + expr + ')') - re
          const di = api.eval_constant('Im(' + expr + ')') - im
          const error = Math.hypot(dr, di) / (Math.hypot(re, im) || 1)
          errors[name] = Math.max(errors[name] ?? 0, error)
        } catch (e) {
          if (id === count - 1) throw e
          errors[name] = Infinity
        }
      }
      results.push(errors)
    }
    return results
  }, { points, count: dirs.length })
  console.log(points.length, accuracy)
  for (const name of names) {
    if (!(accuracy.at(-1)[name] <= bounds.get(name))) throw Error(name + ': reference tolerance exceeded')
  }
  // 平面を両軸で 2³⁰ だけ平行移動しても、面積 4 と格子の全三角形を保つ。
  const planes = await page.evaluate(async count => {
    const rows = []
    for (let id = 0; id < count; id++) {
      const api = await import('/' + id + '/graph_core.js')
      for (const shift of [0, 2 ** 30]) {
        const bounds = [shift - 1, shift + 1, shift - 1, shift + 1, -1, 1]
        const mesh = api.plot('z=0', bounds, 96, 48, '', [], '', [], '', 3, [0, 1, 2],
          [0, 0, 0], Array(6).fill(NaN), '', [], 16, Array(10).fill(0), Array(5).fill(0),
          0, 0, false, false, 1, false, 1)
        const p = mesh.take_positions()
        const t = mesh.take_indices()
        mesh.free()
        let area = 0
        for (let k = 0; k < t.length; k += 3) {
          const a = t[k] * 3, b = t[k + 1] * 3, c = t[k + 2] * 3
          area += ((p[b] - p[a]) * (p[c + 1] - p[a + 1]) - (p[b + 1] - p[a + 1]) * (p[c] - p[a])) / 2
        }
        rows.push({ id, shift, triangles: t.length / 3, area })
      }
    }
    return rows
  }, dirs.length)
  console.table(planes)
  if (planes.slice(-2).some(p => p.triangles !== 2 * 96 ** 2 || !(Math.abs(p.area - 4) < 5e-6))) {
    throw Error('translated plane lost coverage')
  }
} finally {
  await browser.close()
}
