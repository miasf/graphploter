// 組み立てたサイト（web/dist）を、決めた速さの回線で開き、式を打って描けるまでを測る（docs/perf/wasm-size.md）。
// load.mjs は計算エンジンだけの読み込み。こちらは画面の全部（画面の JS・計算担当が何回取りに行くか・2 回目のキャッシュ）を見る。
//
//   node page.mjs <回> <Mbps,Mbps,…（0 は手元のまま）> <CPU の遅さ,…（1 か 4）> <サイトの置き場>...
//
// - 送る速さは、全部の接続を合わせて決めた Mbps まで。返事の始まりは 40 ms 遅らせる。公開ページと同じく gzip で送り、10 分まで覚えてよいと書く
// - 「1 回目」は何も覚えていない新しい入れ物。「2 回目」は、同じ入れ物で Chrome を起こし直して開く
// - CPU の遅さは Chrome の口（Emulation.setCPUThrottlingRate）で掛ける。画面のスレッドだけに効き、計算担当と翻訳の裏の糸には掛からない
import { createRequire } from 'node:module'
import { createServer } from 'node:http'
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { basename, extname, join, relative } from 'node:path'
import { gzipSync } from 'node:zlib'
import { createHash } from 'node:crypto'
import { execFileSync } from 'node:child_process'

const [rounds, speeds, slows, ...dirs] = process.argv.slice(2)
const { chromium } = createRequire(import.meta.url)('playwright')
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' }
const RTT = 40

const walk = (d) => readdirSync(d).flatMap((f) => (statSync(join(d, f)).isDirectory() ? walk(join(d, f)) : [join(d, f)]))
/** サイトごと: 道 → 送る中身 */
const sites = dirs.map((d) => new Map(walk(d).map((f) => {
  const raw = readFileSync(f)
  const type = TYPES[extname(f)] ?? 'application/octet-stream'
  const pack = type !== 'font/woff2'
  return [relative(d, f).replaceAll('\\', '/'), { type, pack, body: pack ? gzipSync(raw, { level: 9 }) : raw, etag: `"${createHash('sha1').update(raw).digest('hex')}"` }]
})))

let mbps = 0
/** 送る順番待ち。全部の接続で 1 つの回線を分け合う */
const queue = []
let last = performance.now()
setInterval(() => {
  const now = performance.now()
  let room = mbps === 0 ? Infinity : ((now - last) * mbps * 1e6) / 8 / 1e3
  last = now
  while (queue.length && room > 0) {
    const share = mbps === 0 ? Infinity : Math.max(1, Math.ceil(room / queue.length))
    for (const q of [...queue]) {
      const n = Math.min(share, q.body.length - q.sent)
      q.res.write(q.body.subarray(q.sent, q.sent + n))
      q.sent += n
      q.hit.sent += n
      room -= n
      if (q.sent >= q.body.length || q.res.destroyed) q.res.end(), queue.splice(queue.indexOf(q), 1)
    }
  }
}, 5)

let hits = []
const server = createServer((req, res) => {
  const [, d, ...rest] = decodeURIComponent(req.url.split('?')[0]).split('/')
  const file = sites[d]?.get(rest.join('/') || 'index.html')
  setTimeout(() => {
    if (!file) return res.writeHead(404).end()
    const hit = { name: rest.join('/') || 'index.html', sent: 0 }
    hits.push(hit)
    const head = { 'content-type': file.type, etag: file.etag, 'cache-control': 'max-age=600' }
    if (req.headers['if-none-match'] === file.etag) return res.writeHead(304, head).end()
    res.writeHead(200, { ...head, 'content-length': file.body.length, ...(file.pack ? { 'content-encoding': 'gzip' } : {}) })
    queue.push({ res, body: file.body, sent: 0, hit })
  }, RTT)
})
await new Promise((ok) => server.listen(0, ok))
const base = `http://localhost:${server.address().port}`

/** Chrome の全部のプロセスの、実際に使っている記憶（重なりは割り勘にした PSS の和。MB）。Linux だけ */
function memory(profile) {
  try {
    const pids = execFileSync('pgrep', ['-f', profile], { encoding: 'utf8' }).split('\n').filter(Boolean)
    const all = new Set(pids)
    for (const p of all) for (const c of execFileSync('sh', ['-c', `pgrep -P ${p} || true`], { encoding: 'utf8' }).split('\n').filter(Boolean)) all.add(c)
    let kb = 0
    for (const p of all) if (existsSync(`/proc/${p}/smaps_rollup`)) kb += Number(/^Pss:\s+(\d+)/m.exec(readFileSync(`/proc/${p}/smaps_rollup`, 'utf8'))?.[1] ?? 0)
    return kb / 1e3
  } catch {
    return NaN
  }
}

async function visit(d, slow, profile) {
  hits = []
  const ctx = await chromium.launchPersistentContext(profile, {
    viewport: { width: 900, height: 600 },
    args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
  })
  const page = ctx.pages()[0] ?? (await ctx.newPage())
  if (slow > 1) {
    const cdp = await ctx.newCDPSession(page)
    await cdp.send('Emulation.setCPUThrottlingRate', { rate: slow })
  }
  const t0 = performance.now()
  const since = () => (performance.now() - t0) / 1e3
  await page.goto(`${base}/${d}/`, { waitUntil: 'commit' })
  await page.locator('math-field').first().waitFor({ timeout: 120_000 })
  const ready = since()
  // 2 回目は、前に打った式が残っている
  await page.evaluate(() => {
    const field = document.querySelector('aside math-field')
    if (field.value !== '') return
    field.value = 'z=x^2-y^2'
    field.dispatchEvent(new InputEvent('input', { bubbles: true }))
  })
  // 途中の文（読み込み中の案内）も見ておく
  const seen = []
  for (;;) {
    const info = await page.evaluate(() => [...document.querySelectorAll('p.info')].map((e) => {
      // 説明の高さを取る見えない写し（kindReserve.ts）は除く
      const copy = e.cloneNode(true)
      copy.querySelectorAll('.kind-ghost').forEach((g) => g.remove())
      return copy.textContent.trim()
    }).find((s) => s !== '') ?? '')
    if (info !== '' && seen.at(-1) !== info) seen.push(info)
    if (/\d ms/.test(info)) break
    if (since() > 90) throw new Error(`描けない: ${JSON.stringify(seen.slice(-3))}`)
    await page.waitForTimeout(20)
  }
  const first = since()
  // 厳密値などの後から来る担当が読み込み終わるまで待ってから、記憶を見る
  await page.waitForTimeout(1500)
  const mem = memory(profile)
  const wasm = hits.filter((h) => h.name.endsWith('.wasm'))
  await ctx.close()
  return { ready, first, mem, times: wasm.length, mb: hits.reduce((s, h) => s + h.sent, 0) / 1e6, seen }
}

const median = (v) => [...v].sort((a, b) => a - b)[v.length >> 1]
console.log('| 回線 | CPU | サイト | 開き方 | 欄に打てるまで（秒） | 式が描けるまで（秒） | WASM を頼んだ回数 | 送った量（MB） | 記憶（MB） |\n|---|---|---|---|---|---|---|---|---|')
for (const speed of speeds.split(',')) {
  for (const slow of slows.split(',')) {
    const got = dirs.map(() => [[], []])
    for (let k = 0; k < Number(rounds); k++) {
      for (let i = 0; i < dirs.length; i++) {
        const d = (i + k) % dirs.length
        mbps = Number(speed)
        const profile = mkdtempSync(join(tmpdir(), 'wasm-page-'))
        for (const turn of [0, 1]) got[d][turn].push(await visit(d, Number(slow), profile))
        rmSync(profile, { recursive: true, force: true })
      }
    }
    dirs.forEach((dir, d) => got[d].forEach((g, turn) => {
      const of = (key, n) => median(g.map((x) => x[key])).toFixed(n)
      console.log(`| ${speed === '0' ? '手元のまま' : `${speed} Mbps`} | ${slow === '1' ? 'そのまま' : `1/${slow}`} | ${basename(dir)} | ${turn + 1} 回目 | ${of('ready', 2)} | ${of('first', 2)} | ${of('times', 0)} | ${of('mb', 1)} | ${of('mem', 0)} |`)
    }))
    if (process.env.SEEN) dirs.forEach((dir, d) => console.log(basename(dir), JSON.stringify(got[d][0][0].seen)))
  }
}
process.exit(0)
