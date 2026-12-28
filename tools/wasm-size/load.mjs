// ページを開いてから初めの式が描けるまでの時間を、WASM の版どうしで比べる（docs/perf/wasm-size.md）。
//
//   node load.mjs <回> <Mbps,Mbps,…（0 は手元のまま）> <版の置き場>...
//
// 版の .wasm を gzip -9 で、決めた速さで送る小さなサーバーを立て、Chromium の新しい入れ物（何も覚えていない）で
// 画面と同じ読み方（fetch の返事を init に渡す = 流れながらの翻訳）をして、z = x² − y² を 1 回描く。
import { createRequire } from 'node:module'
import { createServer } from 'node:http'
import { readFileSync } from 'node:fs'
import { basename, join } from 'node:path'
import { gzipSync } from 'node:zlib'

const [rounds, speeds, ...dirs] = process.argv.slice(2)
const { chromium } = createRequire(import.meta.url)('playwright')
const packs = dirs.map((d) => ({ glue: readFileSync(join(d, 'graph_core.js')), wasm: gzipSync(readFileSync(join(d, 'graph_core_bg.wasm')), { level: 9 }) }))

const server = createServer(async (req, res) => {
  const [, d, mbps, file] = req.url.split('/')
  if (file === 'graph_core.js') return res.writeHead(200, { 'content-type': 'text/javascript' }).end(packs[d].glue)
  if (file !== 'core.wasm') return res.writeHead(200, { 'content-type': 'text/html' }).end('<!doctype html>')
  res.writeHead(200, { 'content-type': 'application/wasm', 'content-encoding': 'gzip', 'cache-control': 'no-store' })
  const body = packs[d].wasm
  if (mbps === '0') return res.end(body)
  const t0 = performance.now()
  const perMs = (Number(mbps) * 1e6) / 8 / 1e3
  for (let sent = 0; sent < body.length; ) {
    const due = Math.min(body.length, Math.floor((performance.now() - t0) * perMs))
    if (due > sent) res.write(body.subarray(sent, due))
    sent = Math.max(sent, due)
    await new Promise((ok) => setTimeout(ok, 10))
  }
  res.end()
})
await new Promise((ok) => server.listen(0, ok))
const base = `http://localhost:${server.address().port}`

async function once(d, mbps) {
  const browser = await chromium.launch()
  const page = await browser.newPage()
  await page.goto(`${base}/${d}/${mbps}/`)
  const got = await page.evaluate(async () => {
    const api = await import('./graph_core.js')
    const t0 = performance.now()
    await api.default({ module_or_path: fetch('./core.wasm') })
    const ready = performance.now() - t0
    api.definitions('')
    const n = NaN
    api.plot('z=x^2-y^2', new Float64Array([-10, 10, -10, 10, -10, 10]), 100, 60, 't,u,v', new Float64Array([0, 6, 0, 6, 0, 6]), '', new Float64Array(0), '', 3,
      new Uint32Array([0, 1, 2]), new Float64Array(3), new Float64Array([n, n, n, n, n, n]), '', new Float64Array(0), 16, new Float64Array(10), new Float64Array(5), 0, 0, false, false, 1, false, 0)
    return [ready, performance.now() - t0]
  })
  await browser.close()
  return got
}

const median = (v) => [...v].sort((a, b) => a - b)[v.length >> 1]
console.log('| 送る速さ | 版 | 送る大きさ（MB） | 読み込み終わり（秒） | 初めの式まで（秒） |\n|---|---|---|---|---|')
for (const mbps of speeds.split(',')) {
  const got = dirs.map(() => [])
  for (let k = 0; k < Number(rounds); k++) for (let i = 0; i < dirs.length; i++) got[(i + k) % dirs.length].push(await once((i + k) % dirs.length, mbps))
  dirs.forEach((dir, d) => console.log(`| ${mbps === '0' ? '手元のまま' : `${mbps} Mbps`} | ${basename(dir)} | ${(packs[d].wasm.length / 1e6).toFixed(2)} | ${(median(got[d].map((x) => x[0])) / 1e3).toFixed(2)} | ${(median(got[d].map((x) => x[1])) / 1e3).toFixed(2)} |`))
}
server.close()
