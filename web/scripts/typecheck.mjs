// npm run check: 型の検査。svelte-check（src/ 全部）と tsc（vite.config.ts）を同時に流す。
//
//   npm run check             途中の結果を .svelte-check/ に残して、変わったファイルとそれに関わるものだけを調べ直す（incremental）
//   npm run check -- --full   .svelte-check/ を消してから全部を調べる（前の流し方と同じ。incremental を疑うとき）
//
// incremental でも出る誤り・警告は全部を調べたときと同じ（2026-12-16 に確かめた: .ts と .svelte の型の誤り、
// .ts の関数の引数を変えて呼ぶ側の .svelte・.test.ts に出る誤り、.svelte の props を変えて親に出る誤り、
// 変えていないファイルの誤り・Svelte の警告が 2 回目以降も出ること）。
// 置き場を node_modules/.tmp にしないのは、git worktree では node_modules が本体へのリンクで、作業ツリーどうしで混ざるため。
// 出力が混ざらないように、それぞれの出力はためておき、終わってから svelte-check、tsc の順に出す。
import { spawn } from 'node:child_process'
import { rmSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const web = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const cache = path.join(web, '.svelte-check')
const full = process.argv.includes('--full')
if (full) rmSync(cache, { recursive: true, force: true })

function run(name, args) {
  return new Promise((resolve) => {
    const start = Date.now()
    const child = spawn(process.execPath, args, { cwd: web, stdio: ['ignore', 'pipe', 'pipe'] })
    const chunks = []
    child.stdout.on('data', (d) => chunks.push(d))
    child.stderr.on('data', (d) => chunks.push(d))
    child.on('error', (e) => chunks.push(Buffer.from(String(e))))
    child.on('close', (code) => resolve({ name, code, ms: Date.now() - start, out: Buffer.concat(chunks).toString() }))
  })
}

const t0 = Date.now()
const results = await Promise.all([
  run('svelte-check', [
    path.join(web, 'node_modules', 'svelte-check', 'bin', 'svelte-check'),
    '--tsconfig', './tsconfig.app.json',
    '--output', 'human', // 出力を pipe で受けると機械向けの形になるので、端末と同じ形を指定する
    '--incremental',
  ]),
  run('tsc -p tsconfig.node.json', [
    path.join(web, 'node_modules', 'typescript', 'bin', 'tsc'),
    '-p', 'tsconfig.node.json',
    '--incremental', '--tsBuildInfoFile', path.join(cache, 'tsconfig.node.tsbuildinfo'),
  ]),
])
let bad = 0
for (const r of results) {
  process.stdout.write(r.out)
  if (r.code !== 0) {
    bad++
    console.error(`${r.name} が落ちた（終了コード ${r.code}）`)
  }
}
console.log(`型の検査: ${((Date.now() - t0) / 1000).toFixed(1)} 秒（${results.map((r) => `${r.name} ${(r.ms / 1000).toFixed(1)} 秒`).join('・')}）${full ? '・全部' : ''}`)
process.exit(bad > 0 ? 1 : 0)
