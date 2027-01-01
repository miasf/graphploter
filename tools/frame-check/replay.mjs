// check.cjs --requests が残した頼みを、画面と同じ計算担当（plot.worker.ts）のまま Node で流し直す（docs/perf/frames.md）。
//
//   node tools/frame-check/replay.mjs <requests.jsonl> [--wasm 置き場] [--other 直す前の置き場] [--jobs 3] [--only 名前の一部] [--repeat 1] [--still] [--limit 300] [--out 結果.json]
//
// - 1 つの版なら、操作ごとの計算の時間（1 歩の中央値。同じ担当の行は足し、担当どうしはいちばん長いもの）を遅い順に出す
// - --other があれば、同じ頼みを 2 つの版で交互に流し、時間の比と、返事の頂点・法線・番号・線・文が同じかを比べる。
//   違う配列は、数がそろっていれば、ずれの最大を表示範囲の大きさで割って出す
// --still: 計算の中の時計を止めて流す。時間で変わる細かさ・打ち切りが無くなるので、頂点を比べるときに付ける（時間の数は、それでも本当の時計で測る）
// --prof 置き場: 子のプロセスごとに .cpuprofile を残す（組み立てるとき --names を付けた WASM なら関数の名前が出る。まとめは profile.mjs）
// 置き場は graph_core_bg.wasm と graph_core.js のあるフォルダ（既定 web/src/wasm-core）。
// サンプル 1 つを 1 つのプロセスのまとまりで流すので、--jobs で並べても、ほかのサンプルの覚えている形とは混ざらない。時間を比べるときは --jobs 1
import { createRequire } from 'node:module'
import { createHash } from 'node:crypto'
import { createReadStream, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createInterface } from 'node:readline'
import { fork } from 'node:child_process'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const here = fileURLToPath(import.meta.url)
const web = resolve(here, '../../../web')
const args = process.argv.slice(2)
const opt = (name, def) => {
  const i = args.indexOf(name)
  return i >= 0 ? args[i + 1] : def
}

const unpack = (_, v) => (v && typeof v === 'object' && typeof v.$ === 'string' ? (v.$ === 'n' ? Number(v.v) : globalThis[v.$].from(v.v.map(Number))) : v)

/** 見るたびに 2 µs だけ進む時計（--still）。時間で変える細かさが、機械の速さによらず同じになる。時間の守りで区切る長い計算は、
 * 時計を見た回数で切れるので、見る回数の違う版どうしでは切れ目がずれる（途中までの図どうしの比べになる） */
function stillClock() {
  let t = 0
  return { now: () => (t += 2e-3) }
}

/** 1 つの版の計算担当を 1 つ起こす。束ねたファイルを、担当ごとに別のモジュールとして読む */
async function startWorker(bundle, wasm, n, still) {
  const waiting = []
  let stopped = false
  const scope = {
    name: 'plot 0',
    onmessage: null,
    postMessage(m) {
      if (m.engineStopped) return void (stopped = true)
      const f = waiting.shift()
      if (f) f(m)
    },
  }
  // plot.worker.ts は self に onmessage を付けるので、読む間だけ self をこの入れ物にする。束ねた文では self を引数の名前に置き換えてある
  const mod = await import(`${pathToFileURL(bundle).href}?${n}`)
  mod.default(scope, async () => new Response(readFileSync(wasm), { headers: { 'content-type': 'application/wasm' } }), still ? stillClock() : performance)
  // WASM を読み終えるまで待つ（初めの頼みの時間に入れない）
  await scope.onmessage({ data: { releaseItem: -1 } })
  return {
    stopped: () => stopped,
    ask: (m) => {
      if ('releaseItem' in m) return scope.onmessage({ data: m })
      return new Promise((r) => {
        waiting.push(r)
        void scope.onmessage({ data: m })
      })
    },
  }
}

/** 返事の中の配列と文を、名前 → 値の表に（時間の欄は除く） */
function flatten(v, at, out) {
  if (ArrayBuffer.isView(v)) out.set(at, v)
  else if (Array.isArray(v) && v.length > 0 && v.every((x) => typeof x === 'number')) out.set(at, Float64Array.from(v))
  else if (v && typeof v === 'object') for (const [k, x] of Object.entries(v)) flatten(x, `${at}.${k}`, out)
  else if (v !== undefined) out.set(at, v)
}
/** 数の並びの中の、判定にかかった時間の場所（web/src/lib/relationText.ts の RELATION_MS・CONVEX_MS）。比べるときは 0 にする */
const CLOCKS = { 'mesh.relation': 91, 'mesh.convex': 16 }
const SKIP = new Set(['requestId', 'ms', 'timing'])
/** 使った名前の並びは、順番に意味が無いので、そろえてから比べる */
const NAMES = ['usedDefs', 'usedParams']
/** 数で比べられない違い。無限大は、子のプロセスから JSON で返すと null になる */
const OTHER = Number.MAX_VALUE
function parts(reply) {
  const out = new Map()
  for (const [k, v] of Object.entries(reply)) if (!SKIP.has(k)) flatten(NAMES.includes(k) && Array.isArray(v) ? [...v].sort().join('、') : v, k, out)
  for (const [k, at] of Object.entries(CLOCKS)) if (out.get(k)?.length > at) out.get(k)[at] = 0
  return out
}
const hash = (v) => (ArrayBuffer.isView(v) ? createHash('sha1').update(new Uint8Array(v.buffer, v.byteOffset, v.byteLength)).digest('hex') : JSON.stringify(v))

/** 2 つの返事の違い: null なら同じ。数がそろった配列は、ずれの最大 */
function differ(a, b, size) {
  const [pa, pb] = [parts(a), parts(b)]
  const out = []
  for (const k of new Set([...pa.keys(), ...pb.keys()])) {
    const [x, y] = [pa.get(k), pb.get(k)]
    if (hash(x) === hash(y)) continue
    if (ArrayBuffer.isView(x) && ArrayBuffer.isView(y) && x.length === y.length && !/ndices/.test(k)) {
      let m = 0
      for (let i = 0; i < x.length; i++) if (!Object.is(x[i], y[i])) m = Math.max(m, Number.isNaN(x[i]) !== Number.isNaN(y[i]) ? OTHER : Math.abs(x[i] - y[i]) || 0)
      out.push({ key: k, by: m === OTHER ? m : m / size })
    } else out.push({ key: k, by: OTHER, a: ArrayBuffer.isView(x) ? `長さ ${x.length}` : String(JSON.stringify(x)).slice(0, 120), b: ArrayBuffer.isView(y) ? `長さ ${y.length}` : String(JSON.stringify(y)).slice(0, 120) })
  }
  return out
}

const median = (xs) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)] ?? 0

/** 子のプロセス: 1 つのサンプルの頼みを、版ごとに担当をそろえて流す */
async function child() {
  const { bundle, wasms, still } = JSON.parse(process.env.FRAME_REPLAY)
  let n = 0
  process.on('message', async ({ sample, lines }) => {
    console.error = console.warn = () => {}
    const teams = wasms.map(() => new Map())
    const asks = lines.map((l) => JSON.parse(l, unpack))
    const ops = new Map()
    const diffs = []
    for (const [k, { op, worker, m }] of asks.entries()) {
      const replies = []
      // 順番の得が片方に付かないように、頼みごとに先に流す版を替える
      for (const v of wasms.keys()) {
        const w = k % 2 ? wasms.length - 1 - v : v
        if (!teams[w].has(worker) || teams[w].get(worker).stopped()) teams[w].set(worker, await startWorker(bundle, wasms[w], n++, still))
        const copy = structuredClone(m)
        const t0 = performance.now()
        const r = await teams[w].get(worker).ask(copy)
        replies[w] = { r, ms: performance.now() - t0 }
      }
      if ('releaseItem' in m) continue
      // 1 つの版で流したときも 2 つの版で流したときも、操作ごとに頼みを並べる
      if (!ops.has(op)) ops.set(op, [])
      ops.get(op).push({ worker, item: m.itemId, source: m.source ?? '（ふた）', ms: replies.map((x) => x.ms), kind: replies[0].r?.kind ?? '', error: replies[0].r?.error })
      if (wasms.length === 2 && replies.every((x) => x.r)) {
        const d = m.domain
        const size = d ? Math.max(d.xmax - d.xmin, d.ymax - d.ymin, d.zmax - d.zmin) : 1
        const found = differ(replies[0].r, replies[1].r, size)
        if (found.length) diffs.push({ op, k, source: m.source, found: found.slice(0, 4) })
      }
    }
    process.send({ sample, ops: [...ops], diffs, count: asks.length }, () => process.exit())
  })
  process.send({ ready: true })
}

/** 操作の頼みを歩に分ける: 同じ行がもう一度頼まれたら次の歩。歩の時間 = 担当ごとの和の最大 */
function stepTimes(asks, v) {
  const steps = []
  let seen = new Set()
  let load = new Map()
  const flush = () => {
    if (load.size) steps.push(Math.max(...load.values()))
    seen = new Set()
    load = new Map()
  }
  for (const a of asks) {
    if (seen.has(a.item)) flush()
    seen.add(a.item)
    load.set(a.worker, (load.get(a.worker) ?? 0) + a.ms[v])
  }
  flush()
  return steps
}

/** plot.worker.ts を 1 つの ES モジュールに束ねる。self と WASM の取り寄せを外から渡す形の関数で包む */
async function bundleWorker(dir) {
  const req = createRequire(join(web, 'package.json'))
  const { rolldown } = await import(pathToFileURL(createRequire(req.resolve('vite')).resolve('rolldown')))
  const b = await rolldown({ input: join(web, 'src/lib/plot.worker.ts'), logLevel: 'silent' })
  const { output } = await b.generate({ format: 'es' })
  await b.close()
  const code = output[0].code.replaceAll('import.meta.url', '"file:///worker.js"')
  const file = join(dir, 'worker.mjs')
  writeFileSync(file, `export default function (self, fetch, performance) {\n${code}\n}\n`)
  return file
}

async function main() {
  const input = args[0]
  if (!input || input.startsWith('--')) throw Error('使い方: replay.mjs <requests.jsonl> [--wasm 置き場] [--other 置き場] [--jobs N] [--only 名前] [--repeat N] [--out 結果.json]')
  const wasms = [opt('--other', null), opt('--wasm', join(web, 'src/wasm-core'))].filter(Boolean).map((d) => resolve(d, 'graph_core_bg.wasm'))
  const only = opt('--only', null)?.split('|')
  const prof = opt('--prof', null)
  const repeat = Number(opt('--repeat', '1'))
  const samples = new Map()
  for await (const line of createInterface({ input: createReadStream(input) })) {
    if (!line) continue
    const name = JSON.parse(line.slice(0, line.indexOf(',"op"')) + '}').sample
    if (only && !only.some((o) => name.includes(o))) continue
    if (!samples.has(name)) samples.set(name, [])
    samples.get(name).push(line)
  }
  const dir = mkdtempSync(join(tmpdir(), 'frame-replay-'))
  const results = []
  try {
    const bundle = await bundleWorker(dir)
    const queue = [...samples].flatMap((s) => Array(repeat).fill(s))
    const total = queue.length
    await Promise.all(
      Array.from({ length: Number(opt('--jobs', '3')) }, async () => {
        for (let next = queue.shift(); next; next = queue.shift()) {
          const [sample, lines] = next
          const got = await new Promise((done) => {
            const p = fork(here, ['--child'], { env: { ...process.env, FRAME_REPLAY: JSON.stringify({ bundle, wasms, still: args.includes('--still') }) }, execArgv: ['--no-warnings', '--max-old-space-size=3000', ...(prof ? ['--cpu-prof', `--cpu-prof-dir=${prof}`] : [])] })
            const timer = setTimeout(() => p.kill(), Number(opt('--limit', '300')) * 1000)
            p.on('message', (m) => {
              if (m.ready) p.send({ sample, lines })
              else {
                done(m)
              }
            })
            p.on('exit', (code, signal) => {
              clearTimeout(timer)
              done({ sample, failed: `途中で終わった（${signal ?? code}）`, ops: [], diffs: [], count: 0 })
            })
          })
          results.push(got)
          if (got.failed) console.log(`${sample}: ${got.failed}`)
          if (results.length % 100 === 0) console.log(`${results.length} / ${total}`)
        }
      }),
    )
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
  // 同じサンプルを何度か流したら、操作ごとに、歩の中央値のいちばん小さい回を使う
  const rows = new Map()
  for (const r of results) {
    for (const [op, asks] of r.ops) {
      if (op === '開く' || op === '止める') continue
      const ms = wasms.map((_, v) => median(stepTimes(asks, v).slice(1)))
      const heavy = asks.reduce((a, b) => (b.ms.at(-1) > a.ms.at(-1) ? b : a))
      const key = `${r.sample}\u001f${op}`
      const old = rows.get(key)
      rows.set(key, { sample: r.sample, op, ms: old ? ms.map((x, v) => Math.min(x, old.ms[v])) : ms, heavy: heavy.source, kind: heavy.kind, heavyMs: heavy.ms })
    }
  }
  const list = [...rows.values()].sort((a, b) => b.ms[0] - a.ms[0])
  const diffs = results.flatMap((r) => r.diffs.map((d) => ({ sample: r.sample, ...d })))
  if (args.includes('--out')) writeFileSync(opt('--out'), JSON.stringify({ rows: list, diffs, failed: results.filter((r) => r.failed) }, null, 1))
  console.log(`操作 ${list.length} 個・頼み ${results.reduce((t, r) => t + r.count, 0)} 個。計算が 16 ms を超える操作: ${wasms.map((_, v) => list.filter((r) => r.ms[v] > 16).length).join(' → ')}`)
  for (const r of list.slice(0, Number(opt('--top', '60')))) console.log(`${r.ms.map((x) => x.toFixed(1)).join(' → ')}\t${r.sample}\t${r.op}\t${r.heavy.slice(0, 100)}`)
  if (wasms.length === 2) {
    const far = diffs.filter((d) => d.found.some((f) => f.by > 1e-6))
    console.log(`返事の違う頼み ${diffs.length} 個（うち、ずれが表示範囲の 1e-6 倍を超える・数や文が違うもの ${far.length} 個）`)
    for (const d of far.slice(0, 20)) console.log(`  ${d.sample} / ${d.op}: ${String(d.source).slice(0, 80)} ${JSON.stringify(d.found)}`)
    if (far.length) process.exitCode = 1
  }
}

if (args[0] === '--child') await child()
else await main()
