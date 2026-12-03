// 計算エンジンの時間を、ネイティブ・WASM・WASM＋SIMD の 3 列で並べる（docs/plan-performance.md の O0）。
//
//   node tools/wasm-bench/run.mjs [--only 式の一部] [--proxy 0] [--no-build]
//
// --proxy 0 は特殊関数の代理（docs/plan-performance.md の Q1）を切る（画面の ?proxy=0 と同じ。代理の前と指紋を比べる用）
//
// 4 列目「JIT」は JIT の試作（docs/plan-performance.md の Q5）: WASM＋SIMD のビルドに機能 jit を立て、--jit 1 で動かす。
// JIT のモジュールは core/js/jit.js が組み立てる（計算エンジンの memory と、書き出した libm の関数を import する）
//
// 1. 同じクレート（src/main.rs）を、ネイティブと wasm32-wasip1（ふつうと RUSTFLAGS="-C target-feature=+simd128"）でビルドする
// 2. WASM は Node の node:wasi で動かす（WASI 以外の取り込み（wasm-bindgen の印）は、呼ばれたら止まる空の関数で埋める）
// 3. 3 つの結果を Markdown の表に並べ、出力の指紋（ビットの FNV-1a）がネイティブと違えば「違う」と書く
import { execFileSync } from 'node:child_process'
import { readFile } from 'node:fs/promises'
import { WASI } from 'node:wasi'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { jitImports } from '../../core/js/jit.js'

const here = path.dirname(fileURLToPath(import.meta.url))
const args = process.argv.slice(2)
const onlyAt = args.indexOf('--only')
const only = onlyAt >= 0 ? args[onlyAt + 1] : null
const proxyAt = args.indexOf('--proxy')
const extra = [...(only ? ['--only', only] : []), ...(proxyAt >= 0 ? ['--proxy', args[proxyAt + 1]] : [])]

function build(name, target, flags, features) {
  if (args.includes('--no-build')) return
  console.error(`ビルド: ${name}`)
  const env = { ...process.env }
  if (flags) env.RUSTFLAGS = flags
  const cmd = ['build', '--release', '--target-dir', path.join(here, 'target', name)]
  if (target) cmd.push('--target', target)
  if (features) cmd.push('--features', features)
  execFileSync('cargo', cmd, { cwd: here, env, stdio: ['ignore', 'ignore', 'inherit'] })
}

/** 出力（タブ区切りの行）を、種類と式と点の種類（細かさ）をつないだ鍵 → 残りの列 の表にする */
function parse(text) {
  const rows = new Map()
  for (const line of text.trim().split('\n')) {
    const cols = line.split('\t')
    if (cols.length < 4) continue
    rows.set(cols.slice(0, 3).join('\t'), cols.slice(3))
  }
  return rows
}

function native() {
  const bin = path.join(here, 'target', 'native', 'release', 'wasm-bench')
  return parse(execFileSync(bin, extra, { encoding: 'utf8', maxBuffer: 1 << 26 }))
}

async function wasm(name, more = []) {
  const file = path.join(here, 'target', name, 'wasm32-wasip1', 'release', 'wasm-bench.wasm')
  const mod = await WebAssembly.compile(await readFile(file))
  let out = ''
  const wasi = new WASI({ version: 'preview1', args: ['wasm-bench', ...extra, ...more], env: {}, returnOnExit: true })
  // 標準出力は fd_write を横取りして集める（node:wasi の stdout は親の fd に直接書くので）
  const imports = wasi.getImportObject()
  let memory
  let inst
  imports.graph_jit = jitImports(() => inst)
  const fdWrite = imports.wasi_snapshot_preview1.fd_write
  imports.wasi_snapshot_preview1.fd_write = (fd, iovs, iovsLen, nwritten) => {
    if (fd !== 1) return fdWrite(fd, iovs, iovsLen, nwritten)
    const view = new DataView(memory.buffer)
    let total = 0
    for (let k = 0; k < iovsLen; k++) {
      const ptr = view.getUint32(iovs + 8 * k, true)
      const len = view.getUint32(iovs + 8 * k + 4, true)
      out += Buffer.from(memory.buffer, ptr, len).toString('utf8')
      total += len
    }
    view.setUint32(nwritten, total, true)
    return 0
  }
  for (const imp of WebAssembly.Module.imports(mod)) {
    if (imp.kind !== 'function' || imports[imp.module]?.[imp.name]) continue
    imports[imp.module] ??= {}
    imports[imp.module][imp.name] = () => {
      throw new Error(`WASI 以外の取り込み ${imp.module}.${imp.name} が呼ばれた`)
    }
  }
  inst = await WebAssembly.instantiate(mod, imports)
  memory = inst.exports.memory
  wasi.start(inst)
  return parse(out)
}

build('native', null, '')
build('wasm', 'wasm32-wasip1', '')
build('simd', 'wasm32-wasip1', '-C target-feature=+simd128')
build('jit', 'wasm32-wasip1', '-C target-feature=+simd128', 'jit')
const cols = [native(), await wasm('wasm'), await wasm('simd'), await wasm('jit', ['--jit', '1'])]

const fpNote = (fps) => (fps.every((f) => f === fps[0]) ? '同じ' : `**違う**（${fps.map((f) => f ?? '—').join(' / ')}）`)
const pick = (key, k) => cols.map((c) => c.get(key)?.[k])

console.log('## 命令列の 1 点の時間（ns。3 回の最小）\n')
console.log('| 式 | 点 | ネイティブ | WASM | WASM＋SIMD | JIT | 指紋 |')
console.log('|---|---|---|---|---|---|---|')
for (const key of cols[0].keys()) {
  if (!key.startsWith('point\t')) continue
  const [, src, kind] = key.split('\t')
  const ns = pick(key, 0)
  const fps = pick(key, 1)
  console.log(`| \`${src}\` | ${kind} | ${ns.join(' | ')} | ${fpNote(fps)} |`)
}
console.log('\n## 描画全体（ms。3 回のうち全体が最も短い回。括弧は 式の計算 / メッシュ / 粗い版）\n')
console.log('| 式 | 細かさ | ネイティブ | WASM | WASM＋SIMD | JIT | 陰関数の部分ごと（ネイティブ。F / 接する所 / セル / 四角形と法線） | 指紋 |')
console.log('|---|---|---|---|---|---|---|---|')
for (const key of cols[0].keys()) {
  if (!key.startsWith('plot\t')) continue
  const [, src, n] = key.split('\t')
  const cell = (c) => {
    const r = c.get(key)
    return r ? `${r[0]}（${r[1]} / ${r[2]} / ${r[3]}）` : '—'
  }
  const phases = cols[0].get(key).slice(4, 8).join(' / ')
  console.log(`| \`${src}\` | ${n} | ${cols.map(cell).join(' | ')} | ${phases} | ${fpNote(pick(key, 8))} |`)
}
const jit = cols[3]
console.log('\n## JIT（Q5）のモジュール（描画 1 回あたり。作った数 / 作れなかった式 / 作る時間 ms / バイト列の大きさ）\n')
console.log('| 式 | 細かさ | 作った | 作れない | ms | バイト |')
console.log('|---|---|---|---|---|---|')
for (const [key, r] of jit) {
  if (!key.startsWith('jitplot\t')) continue
  const [, src, n] = key.split('\t')
  console.log(`| \`${src}\` | ${n} | ${r.join(' | ')} |`)
}
console.log('\n## JIT と解釈の指紋（同じ実行の中で比べる）\n')
console.log('| 式 | 点 | 指紋 | JIT になったか |')
console.log('|---|---|---|---|')
for (const [key, r] of jit) {
  if (!key.startsWith('jitcheck\t')) continue
  const [, src, kind] = key.split('\t')
  console.log(`| \`${src}\` | ${kind} | ${r.join(' | ')} |`)
}
