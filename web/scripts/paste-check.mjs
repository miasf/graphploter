// 組み込みのサンプルを、設定つきの版と、式の LaTeX だけを空のシートに貼った版で比べる（文書 33 の TI12）。
//
//   npm run wasm -- --fast
//   node --experimental-strip-types --no-warnings scripts/paste-check.mjs <出力.json> [--only 名前の一部] [--rows 行.json] [--jobs 4] [--limit 秒]
//
// 出力は、1 つのサンプルに 1 つの JSON の並び（saved: 設定つき、bare: 同じ範囲で式だけ、blank: 空のシートの範囲で式だけ）。
// 計算は子のプロセスでし、1 つのサンプルが --limit 秒（既定 120）を超えたら切って「時間切れ」と残す。
// まとめは scripts/paste-report.mjs。
import { fork } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const me = fileURLToPath(import.meta.url)
const here = dirname(me)

if (process.argv[2] === '--child') {
  const wasm = readFileSync(join(here, '..', 'src', 'wasm-core', 'graph_core_bg.wasm'))
  globalThis.fetch = async () => new Response(wasm, { headers: { 'content-type': 'application/wasm' } })
  globalThis.self = globalThis
  self.name = 'paste'
  self.postMessage = (r) => self.pasteReply?.(r)
  // plotClient が作る窓口の Worker は使わない
  globalThis.Worker = class {
    postMessage() {}
    addEventListener() {}
    terminate() {}
  }
  const m = await import(pathToFileURL(process.argv[3]).href)
  console.log = console.warn = console.error = () => {}
  process.on('message', async ([g, k, rows]) => {
    let out
    try {
      out = rows ? await m.typed(rows, g !== '3d') : await m.check(g, k)
    } catch (e) {
      out = { failed: String(e?.stack ?? e) }
    }
    process.send(out)
  })
  process.send('ready')
} else {
  const args = process.argv.slice(2)
  const option = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
  const file = args[0]
  if (!file || file.startsWith('--')) throw Error('使い方: paste-check.mjs <出力.json> [--only 名前の一部] [--jobs 4] [--limit 秒]')
  const only = option('--only', '')
  const limit = Number(option('--limit', 120)) * 1000
  const { rolldown } = await import('rolldown')
  const { SAMPLE_GROUPS } = await import('../src/lib/samples.ts')
  const dir = mkdtempSync(join(tmpdir(), 'paste-check-'))
  const bundle = join(dir, 'sheet.mjs')
  // 計算担当は窓口（plotClient.ts の ?worker）を通さずに、直に読み込む
  const noWorker = {
    name: 'no-worker',
    resolveId: (id) => (id.endsWith('?worker') ? `virtual:${id}` : null),
    load: (id) => (id.startsWith('virtual:') ? 'export default class { postMessage() {} }' : null),
  }
  const build = await rolldown({ input: join(here, 'paste-sheet.ts'), platform: 'node', logLevel: 'silent', plugins: [noWorker] })
  await build.write({ file: bundle, format: 'esm', codeSplitting: false })
  // --rows: 自分の行の組（JSON の [[行, 行, …], …]。初めが "3d" の組は 3D のシート）を、サンプルの代わりに調べる
  const own = option('--rows', '') && JSON.parse(readFileSync(option('--rows', ''), 'utf8')).map((r) => [r[0] === '3d' ? '3d' : '2d', 0, '', '', r.filter((x) => x !== '3d')])
  const list = own || SAMPLE_GROUPS.flatMap((g, i) => g.samples.map((s, j) => [i, j, g.title, s.label])).filter(([, , g, l]) => `${g}/${l}`.includes(only))
  const out = Array(list.length)
  let next = 0
  async function worker() {
    let child = null
    while (next < list.length) {
      const k = next++
      const [g, j, group, label, rows] = list[k]
      if (!child) {
        child = fork(me, ['--child', bundle], { stdio: ['ignore', 'ignore', 'inherit', 'ipc'], execArgv: ['--no-warnings'] })
        await new Promise((r) => child.once('message', r))
      }
      const t0 = Date.now()
      const got = await new Promise((resolve) => {
        const end = (r) => {
          clearTimeout(timer)
          child.off('exit', dead)
          child.off('message', end)
          resolve(r)
        }
        const dead = () => end({ failed: 'プロセスが止まった' })
        const timer = setTimeout(() => end({ failed: '時間切れ' }), limit)
        child.on('exit', dead)
        child.on('message', end)
        child.send([g, j, rows])
      })
      if (got.failed) {
        child.kill('SIGKILL')
        child = null
      }
      out[k] = { group, label, ms: Date.now() - t0, ...got }
      if (k % 50 === 0) console.log(`${k}/${list.length}`)
    }
    child?.kill()
  }
  await Promise.all(Array.from({ length: Number(option('--jobs', 4)) }, worker))
  writeFileSync(file, JSON.stringify(out))
  rmSync(dir, { recursive: true })
  console.log(`${out.length} 個。終わらなかったもの ${out.filter((r) => r.failed).length}`)
  process.exit(0)
}
