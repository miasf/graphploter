// npm test: src/lib の *.test.ts を、CPU の数だけ並べて node で流す（1 ファイル = 1 プロセス）。
// テストを足すときは、ファイルを置くだけでよい（package.json の一覧に足さない。並べて作業するとき一覧の行がぶつかるため）
//
//   npm test                 全部を並べて流す（並べる数は CPU の数）
//   npm test -- -j 1         1 つずつ順に流す（前の流し方。並べたせいで落ちたかを見分けるとき）
//   npm test -- linear iter  名前に linear か iter を含むファイルだけ
//
// 出力が混ざらないように、各ファイルの出力はためておき、終わったときにまとめて出す。
// 通ったものは終わった順に出し、落ちたものは全部が終わってから最後にまとめて出す（1 つ落ちても止めない）。
// 並べてよい理由: どのテストも共有のファイル・ポートを使わない（2026-12-16 に grep で確かめた）。
// 足すテストがファイルやポートを使うなら、名前をファイルごとに分ける。
// 時間を測るファイル（performance.now を含む。curtain の 0.2 ms など）は、並べると CPU を取り合って上限に近づくので、
// ほかが全部終わってから 1 つずつ流す（前と同じ条件。3 個で 1.3 秒ほど）。
import { readdirSync, readFileSync } from 'node:fs'
import { spawn } from 'node:child_process'
import { availableParallelism } from 'node:os'
import { fileURLToPath } from 'node:url'
import { dirname, join } from 'node:path'

const lib = join(dirname(fileURLToPath(import.meta.url)), '..', 'src', 'lib')
const args = process.argv.slice(2)
let jobs = availableParallelism()
const filters = []
for (let i = 0; i < args.length; i++) {
  if (args[i] === '-j') jobs = Math.max(1, Number(args[++i]) || 1)
  else if (/^-j\d+$/.test(args[i])) jobs = Math.max(1, Number(args[i].slice(2)))
  else filters.push(args[i])
}
const files = readdirSync(lib)
  .filter((f) => f.endsWith('.test.ts'))
  .filter((f) => filters.length === 0 || filters.some((s) => f.includes(s)))
  .sort()
if (files.length === 0) {
  console.error('流すテストのファイルがない')
  process.exit(1)
}

function run(f) {
  return new Promise((resolve) => {
    const start = Date.now()
    const child = spawn(process.execPath, ['--experimental-strip-types', '--no-warnings', join(lib, f)], {
      stdio: ['ignore', 'pipe', 'pipe'],
    })
    const chunks = []
    child.stdout.on('data', (d) => chunks.push(d))
    child.stderr.on('data', (d) => chunks.push(d))
    child.on('error', (e) => chunks.push(Buffer.from(String(e))))
    child.on('close', (code, signal) => {
      resolve({ f, code, signal, ms: Date.now() - start, out: Buffer.concat(chunks).toString() })
    })
  })
}

const timed = (f) => readFileSync(join(lib, f), 'utf8').includes('performance.now(')
const t0 = Date.now()
const failed = []
async function pool(list, n) {
  let next = 0
  async function worker() {
    while (next < list.length) {
      const r = await run(list[next++])
      if (r.code === 0) process.stdout.write(r.out)
      else failed.push(r)
    }
  }
  await Promise.all(Array.from({ length: Math.min(n, list.length) }, worker))
}
await pool(files.filter((f) => !timed(f)), jobs)
await pool(files.filter(timed), 1)
const secs = ((Date.now() - t0) / 1000).toFixed(1)

if (failed.length > 0) {
  failed.sort((a, b) => a.f.localeCompare(b.f))
  for (const r of failed) {
    console.error(`\n===== ${r.f} が落ちた（終了コード ${r.code ?? r.signal}） =====`)
    process.stderr.write(r.out)
  }
  console.error(`\n${files.length} 個のうち ${failed.length} 個のテストのファイルが落ちた（${secs} 秒・${jobs} 並び）:`)
  for (const r of failed) console.error(`  ${r.f}`)
  process.exit(1)
}
console.log(`\n${files.length} 個のテストのファイルが全部通った（${secs} 秒・${jobs} 並び）`)
