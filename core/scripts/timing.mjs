// 時間のテスト（feature "timing" に関わるテスト）だけを、ほかのテストと並べずに 1 つずつ流す（CLAUDE.md の「知っている揺れ」）。
//
//   node scripts/timing.mjs            （core/ で。cargo nextest run --cargo-profile timing --features timing -j 1 で流す。設定は core/Cargo.toml の timing）
//   node scripts/timing.mjs --list     （流すテストの一覧だけを出す）
//   node scripts/timing.mjs -- --no-capture   （-- の後は nextest に渡す。--no-capture で測った数を出す）
//
// 時間のテストの一覧は持たず、毎回ソースから探す（足すときは今までどおり印を付けるだけ）:
// - `#[cfg_attr(... not(feature = "timing") ..., ignore ...)]`・`#[cfg(feature = "timing")]` の付いたテスト（次の fn）
// - 本体の中で `cfg!(feature = "timing")` のときだけ時間を確かめる正しさのテスト（その所を含む #[test] の fn）
import { readdirSync, readFileSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { dirname, join, relative } from 'node:path'

const core = join(dirname(fileURLToPath(import.meta.url)), '..')
const FN = /^\s*(?:pub\s+)?fn\s+([a-z0-9_]+)/

/** ファイルの中の時間のテストの名前 */
function timingTests(path) {
  const lines = readFileSync(path, 'utf8').split('\n')
  const names = []
  lines.forEach((line, i) => {
    if (!line.includes('feature = "timing"')) return
    const t = line.trim()
    if (t.startsWith('#[cfg_attr(') || t.startsWith('#[cfg(')) {
      const j = lines.findIndex((l, k) => k > i && FN.test(l))
      if (j < 0 || j > i + 12) throw new Error(`${path}:${i + 1}: 印の後に fn が無い`)
      names.push(FN.exec(lines[j])[1])
    } else {
      // 本体の中の cfg!: その所を含む #[test] の fn
      for (let j = i - 1; j >= 0; j--) {
        const m = FN.exec(lines[j])
        if (m && lines.slice(Math.max(0, j - 4), j).some((l) => l.trim() === '#[test]')) {
          names.push(m[1])
          return
        }
      }
      throw new Error(`${path}:${i + 1}: 前に #[test] の fn が無い`)
    }
  })
  return [...new Set(names)]
}

function* rustFiles(dir) {
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    if (e.isDirectory()) yield* rustFiles(join(dir, e.name))
    else if (e.name.endsWith('.rs')) yield join(dir, e.name)
  }
}

const parts = []
const shown = []
for (const f of readdirSync(join(core, 'tests')).filter((f) => f.endsWith('.rs')).sort()) {
  const bin = f.slice(0, -3)
  for (const name of timingTests(join(core, 'tests', f))) {
    parts.push(`(binary(=${bin}) & test(/(^|::)${name}$/))`)
    shown.push(`${bin} ${name}`)
  }
}
for (const f of rustFiles(join(core, 'src'))) {
  for (const name of timingTests(f)) {
    parts.push(`(kind(lib) & test(/(^|::)${name}$/))`)
    shown.push(`lib（${relative(core, f).replaceAll('\\', '/')}） ${name}`)
  }
}

const args = process.argv.slice(2)
if (args.includes('--list')) {
  console.log(shown.join('\n'))
  console.log(`${shown.length} 個`)
  process.exit(0)
}
const rest = args.includes('--') ? args.slice(args.indexOf('--') + 1) : args
const cmd = ['nextest', 'run', '--cargo-profile', 'timing', '--features', 'timing', '--no-fail-fast', '-j', '1', '-E', parts.join(' | '), ...rest]
console.log(`時間のテスト ${shown.length} 個を 1 つずつ流す`)
const r = spawnSync('cargo', cmd, { cwd: core, stdio: 'inherit' })
process.exit(r.status ?? 1)
