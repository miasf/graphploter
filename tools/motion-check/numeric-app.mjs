// node tools/motion-check/numeric-app.mjs web/before-numeric web/src/wasm-core
// 同じアプリで計算エンジンだけを入れ替える。JS の接着コードが違う版同士は比較しない。
import { createRequire } from 'node:module'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const web = fileURLToPath(new URL('../../web/', import.meta.url))
const req = createRequire(resolve(web, 'package.json'))
const { chromium } = req('playwright-core')
const { createServer } = await import(pathToFileURL(req.resolve('vite')))
const dirs = process.argv.slice(2).map(dir => resolve(dir))
const current = resolve(web, 'src/wasm-core')
if (!dirs.length) dirs.push(current)
const glue = readFileSync(resolve(current, 'graph_core.js'))
for (const dir of dirs) {
  if (!glue.equals(readFileSync(resolve(dir, 'graph_core.js')))) throw Error('WASM glue differs: ' + dir)
}
const server = await createServer({ root: web, server: { host: '127.0.0.1', port: 5231, strictPort: true } })
await server.listen()
let browser
try {
  browser = await chromium.launch({ channel: 'chrome' })
  console.log(browser.version())
  for (const dir of dirs) {
    const wasm = readFileSync(resolve(dir, 'graph_core_bg.wasm'))
    const queries = process.env.MOTION_QUERY ? [process.env.MOTION_QUERY] : ['frames=30&only=sin(x)', 'set=view2d&seconds=2']
    for (const query of queries) {
      const page = await browser.newPage({ viewport: { width: 960, height: 640 }, deviceScaleFactor: 1 })
      const errors = []
      page.on('pageerror', error => errors.push(error.message))
      let requests = 0
      await page.route(/graph_core_bg\.wasm/, route => {
        requests++
        return route.fulfill({ contentType: 'application/wasm', body: wasm })
      })
      await page.goto('http://127.0.0.1:5231/?bench=1&' + query)
      await page.waitForFunction(() => globalThis.__benchResults, null, { timeout: 180_000 })
      const result = await page.evaluate(() => globalThis.__benchResults)
      console.log(dir, requests, result.text)
      if (errors.length) throw Error(errors.join('\n'))
      if (!requests || !(result.results?.length || result.view2d?.length === 18)) throw Error('incomplete benchmark')
      await page.close()
    }
  }
} finally {
  await browser?.close()
  await server.close()
}
