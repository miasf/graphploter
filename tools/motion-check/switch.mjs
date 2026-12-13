// node tools/motion-check/switch.mjs [wasm-dir] [baseline web/src directory]
import { createRequire } from 'node:module'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const web = fileURLToPath(new URL('../../web/', import.meta.url))
const req = createRequire(resolve(web, 'package.json'))
const { chromium } = req('playwright-core')
const { createServer } = await import(pathToFileURL(req.resolve('vite')))
const wasm = readFileSync(resolve(process.argv[2] ?? web + 'src/wasm-core', 'graph_core_bg.wasm'))
const baseline = process.argv[3]
const warmup = Number(process.env.SWITCH_WARMUP ?? 4)
if (!Number.isSafeInteger(warmup) || warmup < 0 || warmup % 2) throw Error('SWITCH_WARMUP must be even')
// Only expose the viewer and the app's own settling condition in this test server.
const probe = {
  name: 'switch-test', enforce: 'pre',
  transform(code, id) {
    if (baseline) {
      const file = ['App.svelte','lib/Viewer.ts','lib/plotClient.ts','lib/plot.worker.ts'].find(f => id.endsWith('/src/'+f))
      if (file) {
        code = readFileSync(resolve(baseline,file),'utf8')
        if (file !== 'App.svelte') return code
      }
    }
    if (!id.endsWith('/App.svelte')) return
    const entry = 'async function startBench(v: Viewer) {'
    return code.replace(entry, entry + `
      await addSample({label:'switch', view:{dims:3, half:4}, items:[
        {latex:'x^2+y^2+z^2=4'},
        {latex:'z=x^2-y^2'},
        {latex:'x^2+y^2=1'}
      ]})
      await benchIdle()
      Object.assign(window,{probe:{
        v,idle:benchIdle,busy:()=>running.size+again.size+fineNext.size+pendingPlot.size,
        status:()=>items.filter(it=>it.latex).map(it=>[it.id,it.error,it.kind]),
        clear:()=>{ for(const it of [...items]) removeItem(it) }
      }})
      return
    `)
  },
}
const server = await createServer({ root: web, plugins: [probe], server: { host: '127.0.0.1', port: 5231, strictPort: true } })
await server.listen()
let browser
try {
  browser = await chromium.launch({ channel: 'chrome' })
  const page = await browser.newPage({ viewport: { width: 960, height: 640 } })
  const errors = []
  page.on('pageerror', e => { errors.push(e.message); console.error(e.message) })
  await page.route(/graph_core_bg\.wasm/, route => route.fulfill({ contentType: 'application/wasm', body: wasm }))
  await page.goto('http://127.0.0.1:5231/?bench=1')
  await page.waitForFunction(() => window.probe)
  console.log(browser.version())
  const rows = await page.evaluate(async ({baseline, warmup}) => {
    const { v, idle, busy, status, clear } = window.probe
    const rows = []
    const expected = new Map()
    const verify = mode => {
      const state = status()
      if (busy() || state.length !== 3 || state.some(([id,error]) => error || !v.plotIds().includes(id))) {
        throw Error(JSON.stringify({state,ids:v.plotIds(),busy:busy()}))
      }
      const p = v.camera.position, t = v.controls.target
      if (!baseline && mode === '2D' && Math.hypot(p.x-t.x,p.y-t.y) > 1e-12 * p.distanceTo(t)) throw Error('tilted 2D camera')
      const signature = JSON.stringify([state,...[...p.toArray(),...t.toArray()].map(x => Math.abs(x)<1e-10 ? 0 : x.toPrecision(11))])
      if (expected.has(mode) && expected.get(mode) !== signature) throw Error('unstable view: '+expected.get(mode)+' vs '+signature)
      expected.set(mode,signature)
    }
    let row, start
    for (const key of ['setDomain', 'resetCamera', 'setPlot']) {
      const orig = v[key]
      v[key] = function (...args) {
        row[key]++
        const result = orig.apply(this, args)
        if (key === 'setPlot') row.lastPlot = performance.now() - start
        return result
      }
    }
    const frame = () => new Promise(resolve => requestAnimationFrame(() => resolve(performance.now())))
    for (let i = 0; i < warmup + 16; i++) {
      const button = document.querySelector('.mode-toggle')
      row = { mode: button.textContent.trim(), setDomain: 0, resetCamera: 0, setPlot: 0 }
      start = await frame()
      button.click()
      row.sync = performance.now() - start
      await frame()
      row.twoFrames = await frame() - start
      await idle()
      if (busy() || !row.setPlot || button.textContent.trim() === row.mode) throw Error(JSON.stringify(row))
      verify(row.mode)
      if (!baseline && (row.setDomain !== 1 || row.resetCamera !== 1)) throw Error('duplicate reset')
      if (i >= warmup) rows.push(row)
    }
    // Flip before earlier workers have returned, then check against settled views.
    row = { setDomain: 0, resetCamera: 0, setPlot: 0 }
    for (const flips of [9, 11]) {
      let mode
      for (let i = 0; i < flips; i++) {
        const button = document.querySelector('.mode-toggle')
        mode = button.textContent.trim()
        button.click()
        await frame()
      }
      await idle()
      verify(mode)
    }
    clear()
    await idle()
    if (busy() || v.plotIds().length) throw Error('plots remain after deletion')
    return rows
  }, {baseline: Boolean(baseline), warmup})
  console.table(rows)
  for (const mode of ['2D', '3D']) {
    for (const key of ['sync', 'twoFrames', 'lastPlot']) {
      const a = rows.filter(r => r.mode === mode).map(r => r[key]).sort((a,b) => a-b)
      console.log(mode, key, 'median/max', (a[3]+a[4])/2, a[7])
    }
  }
  if (errors.length) throw Error(errors.join('\n'))
} finally {
  await browser?.close()
  await server.close()
}
