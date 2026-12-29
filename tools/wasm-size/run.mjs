// 計算エンジンの WASM の版（組み立ての設定・wasm-opt の違い）どうしで、大きさ・計算の時間・結果のビットを比べる（docs/perf/wasm-size.md）。
//
//   node run.mjs size  <版の置き場>...                       生・gzip（-9）・brotli（11）の大きさ
//   node run.mjs bits  <行.tsv> <出力.tsv> <版の置き場> [飛び]   行（飛びごとに 1 行）を描いて、結果の指紋を書く（版どうしは diff で比べる）
//   node run.mjs time  <行.tsv> <行の数> <回> <版の置き場>...    行を版ごとに交互に流し、1 番目の版との比を出す
//
// 版の置き場は、graph_core.js と graph_core_bg.wasm のある所（npm run wasm の web/src/wasm-core/ の写し）。
// 行.tsv は web/ で node --experimental-strip-types --no-warnings scripts/sample-rows.mjs 行.tsv --all で作る
import { execFile, fork } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { availableParallelism } from 'node:os'
import { basename, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { brotliCompressSync, constants, gzipSync } from 'node:zlib'
import { clock, drawRow, fingerprint, fresh, readRows } from './rows.mjs'

const me = fileURLToPath(import.meta.url)
const [mode, ...args] = process.argv.slice(2)
const files = (dir) => [resolve(dir, 'graph_core.js'), readFileSync(join(dir, 'graph_core_bg.wasm'))]
/** 1 行にかける上限（ms）。超えた行は、どの版でも「時間切れ」と書く（比べない） */
const LIMIT = 120_000

if (mode === 'size') {
  console.log('| 版 | 生 | gzip -9 | brotli 11 |\n|---|---|---|---|')
  for (const dir of args) {
    const [, bytes] = files(dir)
    const br = brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_LGWIN]: 24, [constants.BROTLI_PARAM_SIZE_HINT]: bytes.length } })
    console.log(`| ${basename(dir)} | ${[bytes, gzipSync(bytes, { level: 9 }), br].map((b) => (b.length / 1e6).toFixed(2)).join(' | ')} |`)
  }
} else if (mode === 'bits') {
  const [table, out, dir, step = '1'] = args
  const picked = readRows(table).map((r, k) => [r, k]).filter(([, k]) => k % Number(step) === 0)
  const lines = picked.map(([r]) => `${r.name}\t時間切れ`)
  let next = 0
  const lane = () => new Promise((done) => {
    let child, timer, at
    const give = () => {
      if (next >= picked.length) return child.kill(), done()
      at = next++
      timer = setTimeout(() => (child.kill('SIGKILL'), start()), LIMIT)
      child.send(picked[at][1])
    }
    const start = () => {
      child = fork(me, ['bits-child', table, dir])
      child.on('message', (m) => {
        if (m === 'ready') return give()
        clearTimeout(timer)
        lines[at] = `${picked[at][0].name}\t${m}`
        give()
      })
    }
    start()
  })
  await Promise.all(Array.from({ length: availableParallelism() }, lane))
  writeFileSync(out, lines.join('\n') + '\n')
  console.log(`${picked.length} 行。時間切れ ${lines.filter((l) => l.endsWith('時間切れ')).length}・止まった ${lines.filter((l) => l.includes('\t止まった')).length}・誤りの文 ${lines.filter((l) => l.includes('\t誤り')).length}`)
} else if (mode === 'bits-child') {
  const [table, dir] = args
  const rows = readRows(table)
  const [glue, bytes] = files(dir)
  const module = new WebAssembly.Module(bytes)
  process.on('message', async (k) => {
    const out = drawRow(await fresh(glue, module), rows[k])
    const kind = out.error === undefined ? '図' : out.error.startsWith('止まった') ? out.error : '誤り'
    process.send(`${kind}\t${fingerprint(out)}`)
  })
  process.send('ready')
} else if (mode === 'time') {
  const [table, count, rounds, ...dirs] = args
  const run = (dir) => new Promise((ok, ng) =>
    execFile(process.execPath, [me, 'time-child', table, count, dir], { maxBuffer: 1 << 26 }, (e, out) => (e ? ng(e) : ok(JSON.parse(out)))))
  const got = dirs.map(() => [])
  for (let k = 0; k < Number(rounds); k++) {
    // 回ごとに始める版をずらす（いつも同じ版が先にならないように）
    for (let i = 0; i < dirs.length; i++) {
      const at = (i + k) % dirs.length
      got[at].push(await run(dirs[at]))
    }
  }
  const median = (v) => [...v].sort((a, b) => a - b)[v.length >> 1]
  // 行ごとに、全部の回の最小
  const best = got.map((g) => g[0].warm.map((_, r) => Math.min(...g.map((x) => x.warm[r]))))
  const sum = (v) => v.reduce((s, x) => s + x, 0)
  console.log(`行 ${best[0].length}・回 ${rounds}`)
  console.log('| 版 | 合計（行ごとの最小。ms） | 比 | 行ごとの比の中央値 | 回ごとの合計 | 温まる前の合計（中央値） | 比 | 読み込み（compile） |\n|---|---|---|---|---|---|---|---|')
  const cold = got.map((g) => median(g.map((x) => sum(x.cold))))
  dirs.forEach((dir, d) => {
    const ratio = best[d].map((x, r) => x / best[0][r])
    console.log(`| ${basename(dir)} | ${sum(best[d]).toFixed(0)} | ${(sum(best[d]) / sum(best[0])).toFixed(3)} | ${median(ratio).toFixed(3)} | ${got[d].map((x) => sum(x.warm).toFixed(0)).join('・')} | ${cold[d].toFixed(0)} | ${(cold[d] / cold[0]).toFixed(3)} | ${median(got[d].map((x) => x.compile)).toFixed(0)} |`)
  })
  // 重い行（10 ms 以上）で、いちばん遅くなったもの
  const names = got[0][0].names
  dirs.slice(1).forEach((dir, d) => {
    const worst = best[d + 1].map((x, r) => [x / best[0][r], best[0][r], names[r]]).filter((w) => w[1] >= 10).sort((a, b) => b[0] - a[0])
    console.log(`${basename(dir)}: 10 ms 以上の ${worst.length} 行の比 中央値 ${median(worst.map((w) => w[0])).toFixed(3)}。上位 ${worst.slice(0, 5).map((w) => `${w[0].toFixed(2)}（${w[1].toFixed(0)} ms。${w[2]}）`).join('・')}`)
  })
} else if (mode === 'time-child') {
  const [table, count, dir] = args
  const all = readRows(table)
  const step = Math.max(1, Math.floor(all.length / Number(count)))
  const rows = all.filter((_, k) => k % step === step >> 1).slice(0, Number(count))
  const [glue, bytes] = files(dir)
  const t0 = clock()
  const module = await WebAssembly.compile(bytes)
  const compile = clock() - t0
  const passes = []
  for (let k = 0; k < 4; k++) {
    const pass = []
    for (const r of rows) {
      const out = drawRow(await fresh(glue, module), r)
      out.mesh?.free()
      pass.push(out.ms)
    }
    passes.push(pass)
  }
  // 初めの一巡は機械語の翻訳が混ざる。後の 3 回の最小を、その行の時間にする
  console.log(JSON.stringify({ names: rows.map((r) => r.name), compile, cold: passes[0], warm: rows.map((_, r) => Math.min(...passes.slice(1).map((p) => p[r]))) }))
} else {
  console.error('使い方はファイルの頭')
  process.exit(1)
}
