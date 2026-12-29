// でたらめな行を、画面と同じ WASM で流す（スタックの大きさ・32 ビットの大きさが、手元のプログラムと違うため）。
//
//   node wasm.mjs <文のファイル> <出力.tsv> [--jobs 3] [--secs 20] [--mem 2000]
//
// 先に web/ で npm run wasm -- --fast。文のファイルと出力の欄は core/examples/fuzz_rows.rs と同じ（分類は ok・err・trap・range・time・memory）。
// 1 行ごとに、計算担当（plot.worker.ts・exact.worker.ts）と同じ口（definitions → plot、exact_eval）を通す。
// 途中で止まった（trap）計算エンジンは壊れたままなので、作り直して次へ進む
import { createWriteStream, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { isMainThread, parentPort, Worker, workerData } from 'node:worker_threads'

const TAU = 2 * Math.PI

async function serve() {
  const at = (f) => new URL(`../../../web/src/wasm-core/${f}`, import.meta.url)
  const core = await import(at('graph_core.js').href)
  const wasm = core.initSync({ module: workerData.module })
  const view = new Float64Array([-5, 5, -5, 5, -5, 5])
  const answer = (line) => {
    const rows = line.split(' ; ')
    const sliders = rows.filter((r) => r.startsWith('$') && r.includes('='))
    const own = rows.filter((r) => !sliders.includes(r))
    const src = own.pop()
    if (src === undefined) return ['err', '行が無い']
    const defs = own.join('\n')
    const names = sliders.map((s) => s.slice(1, s.indexOf('=')).trim()).join(',')
    const values = new Float64Array(sliders.flatMap((s) => [...s.slice(s.indexOf('=') + 1).split(','), '0'].slice(0, 2).map((v) => Number(v) || 0)))
    const said = []
    let good = false
    const attempt = (what, f) => {
      try {
        said.push(f())
        good = true
      } catch (e) {
        if (e instanceof WebAssembly.RuntimeError || e instanceof RangeError) {
          // 落ちた所: 埋め込まれた関数の名前の、始めの 3 つ（--fast の WASM には名前がある）
          const frames = [...String(e.stack).matchAll(/at (?:graph_core\.wasm\.)?([^\s(]+)/g)].map((m) => m[1]).filter((n) => !/panic|rust_|unwrap|__rg|abort/.test(n)).slice(0, 3)
          throw Object.assign(Error(`${e.message} [${what}] ${frames.join(' < ')}`), { trap: e instanceof RangeError || /out of bounds|call stack/.test(e.message) ? 'range' : 'trap' })
        }
        said.push(`誤り: ${e.message}`)
      }
    }
    try {
      attempt('厳密値', () => {
        const r = core.exact_eval(src, defs, names, values, '', 0)
        const s = r.latex()
        r.free()
        return s
      })
      for (const flat of [true, false]) {
        attempt(flat ? '図 2D' : '図 3D', () => {
          core.definitions(defs)
          const m = core.plot(src, view, 60, 40, 't,u,v', new Float64Array([0, TAU, 0, TAU, 0, TAU]), names, values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3), new Float64Array(6).fill(NaN), '', new Float64Array(0), 16, new Float64Array(10), new Float64Array(5), 0, 0, false, flat, 1, false, 0)
          const s = `${m.kind} ${m.take_positions().length}`
          m.free()
          return s
        })
      }
    } catch (e) {
      if (!e.trap) throw e
      return [e.trap, e.message]
    }
    return [good ? 'ok' : 'err', said.join(' ‖ ')]
  }
  parentPort.on('message', (line) => {
    const [kind, text] = answer(line)
    parentPort.postMessage({ kind, text, bytes: wasm.memory.buffer.byteLength })
  })
  parentPort.postMessage('ready')
}

async function main() {
  const args = process.argv.slice(2)
  const opt = (n, d) => Number(args.includes(n) ? args[args.indexOf(n) + 1] : d)
  const [input, out] = args
  if (!input || !out) throw Error('使い方: wasm.mjs <文のファイル> <出力.tsv> [--jobs 3] [--secs 20] [--mem 2000]')
  const module = await WebAssembly.compile(readFileSync(new URL('../../../web/src/wasm-core/graph_core_bg.wasm', import.meta.url)))
  const lines = readFileSync(input, 'utf8').split('\n').filter(Boolean)
  const file = createWriteStream(out)
  const [secs, mem] = [opt('--secs', 20), opt('--mem', 2000)]
  const found = new Map()
  let next = 0
  // Chrome のスタックは 1 MB ほど（Node の Worker の既定は 4 MB）
  const start = async () => {
    const w = new Worker(fileURLToPath(import.meta.url), { workerData: { module }, resourceLimits: { stackSizeMb: 1 } })
    // 受け取る関数は 1 度だけ付け、1 行ごとに中身を替える（removeAllListeners は、Worker の中の受け口まで外してしまう）
    w.answer = () => {}
    await new Promise((ok) => {
      w.answer = ok
      w.on('message', (x) => w.answer(x))
      w.on('error', (e) => w.answer({ kind: 'died', text: e.message }))
      w.on('exit', () => w.answer({ kind: 'died', text: '' }))
    })
    return w
  }
  const lane = async () => {
    let w = await start()
    for (let k; (k = next++) < lines.length; ) {
      const t = performance.now()
      const r = await new Promise((done) => {
        const end = (x) => (clearTimeout(timer), done(x))
        const timer = setTimeout(() => end({ kind: 'time', text: '' }), secs * 1000)
        w.answer = end
        w.postMessage(lines[k])
      })
      if (r.bytes > mem * 1e6 && ['ok', 'err'].includes(r.kind)) r.kind = 'memory'
      const clean = r.text.replace(/\s+/g, ' ')
      file.write(`${k}\t${r.kind}\t${clean}\t${Math.round(performance.now() - t)}\t${lines[k]}\n`)
      if (!['ok', 'err'].includes(r.kind)) {
        const why = `${r.kind} ${clean}`
        const f = found.get(why) ?? [0, lines[k]]
        found.set(why, [f[0] + 1, lines[k].length < f[1].length ? lines[k] : f[1]])
        await w.terminate()
        w = await start()
      }
    }
    await w.terminate()
  }
  await Promise.all(Array.from({ length: opt('--jobs', 3) }, lane))
  file.end()
  console.log(`${lines.length} 行・落ち方 ${found.size} 通り`)
  for (const [why, [n, line]] of [...found].sort((a, b) => b[1][0] - a[1][0])) console.log(`${n}\t${why}\t${line.slice(0, 300)}`)
}

await (isMainThread ? main() : serve())
