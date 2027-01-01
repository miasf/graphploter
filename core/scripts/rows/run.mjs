// 答えの表の行を全部流し、前の版との違いだけを出す（core/scripts/rows/README.md）。
//
//   node core/scripts/rows/run.mjs [--base 版] [--no-base] [--only 表の名前の正規表現] [--jobs 4] [--secs 30] [--texts] [--wrong] [--solo]
//
// 組み立ては今の版の 1 回だけ。前の版の答えは core/target/rows/ に残し、次からはそれと比べる（無いときだけ、前の版も 1 回組み立てる）。
// --base の既定は、既定の枝と分かれた所。--solo は、今の版を 1 組 1 処理でも流して、スレッドで流した答えと全部同じかを確かめる。
//
// GitHub Actions（.github/workflows/rows.yml）は、同じ仕事を 3 つに分けて呼ぶ:
//   --prepare 置き場 --side now|old   その版を組み立て、行の表と実行ファイルを置く
//   --bins 置き場 --part 2/5          両方の版で、受け持ちの行を流す（答えは置き場の now-2.out・old-2.out）
//   （まとめは compare.mjs）
import { execFileSync, spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { availableParallelism } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { compare, parse, report, wants } from './compare.mjs'

const here = dirname(fileURLToPath(import.meta.url))
const root = resolve(here, '../../..')
const keep = join(root, 'core/target/rows')
const TOOL = 'core/examples/row_table.rs'
const args = process.argv.slice(2)
const has = (n) => args.includes(n)
const opt = (n, d) => (has(n) ? args[args.indexOf(n) + 1] : d)
const git = (...a) => execFileSync('git', ['-C', root, ...a], { encoding: 'utf8' }).trim()
const jobs = opt('--jobs', String(availableParallelism()))
const secs = opt('--secs', '30')
const EXE = process.platform === 'win32' ? '.exe' : ''
const lines = (path) => readFileSync(path, 'utf8').split('\n').filter(Boolean)
const keyOf = (l) => l.slice(0, l.indexOf('\t'))

function step(name, cmd, argv, options = {}) {
  const t = Date.now()
  const r = spawnSync(cmd, argv, { stdio: 'inherit', ...options })
  if (r.status !== 0) throw Error(`${name} が失敗（終了コード ${r.status ?? r.signal}）`)
  console.error(`${name}: ${((Date.now() - t) / 1000).toFixed(1)} 秒`)
}

/** その版の row_table を組み立てて、実行ファイルの場所を返す */
function build(tree, name) {
  const target = join(root, name === 'now' ? 'core/target' : 'core/target/rows/build')
  step(`組み立て（${name}）`, 'cargo', ['build', '--profile', 'fasttest', '--example', 'row_table'], { cwd: join(tree, 'core'), env: { ...process.env, CARGO_TARGET_DIR: target } })
  return join(target, `fasttest/examples/row_table${EXE}`)
}

function tables(out, latex, data) {
  const r = spawnSync(process.execPath, ['--experimental-strip-types', '--no-warnings', join(here, 'tables.mjs'), out, '--latex', latex, ...data.flatMap((d) => ['--data', d]), '--only', opt('--only', '.')], { stdio: 'inherit' })
  if (!existsSync(out) || r.signal) throw Error('行の表を作れない')
  // 読めない形の表がある: 流せる行は流し、終わりを失敗にする
  if (r.status !== 0) process.exitCode = 1
}

/** 比べる前の版の作業ツリー（core/target の中） */
function baseTree(ref) {
  const tree = join(keep, 'tree')
  if (!existsSync(tree)) git('worktree', 'add', '--detach', '--force', tree, ref)
  else execFileSync('git', ['-C', tree, 'checkout', '--detach', '--force', ref], { stdio: 'ignore' })
  return tree
}

function baseRef() {
  const given = opt('--base')
  if (given) return git('rev-parse', `${given}^{commit}`)
  const head = /ref: refs\/heads\/(\S+)/.exec(git('ls-remote', '--symref', 'origin', 'HEAD'))?.[1]
  return git('merge-base', 'HEAD', `origin/${head}`)
}

const flow = (name, binary, rows, out, more = []) => step(name, binary, [rows, out, '--jobs', jobs, '--secs', secs, ...more])

/**
 * 悪くなった行と値の変わった行を、両方の版で、並べる数を半分にして流し直す（時間の守りで切れる行は、混み具合で答えが変わるため）。
 * 流し直しても違う行だけが残る。答えの写しを書き替えて、流し直した数を返す
 */
function again(now, old, files) {
  const want = new Map([...wants(readFileSync(`${files.now.table}.want`, 'utf8'))].filter(([k]) => now.has(k)))
  const c = compare(want, now, old)
  const keys = new Set([...c.changed.filter((r) => r.bad), ...c.values].map((r) => r.key))
  if (!keys.size) return 0
  for (const [side, rows] of [['now', now], ['old', old]]) {
    const { binary, table, temp } = files[side]
    writeFileSync(`${temp}.again`, lines(table).filter((l) => keys.has(keyOf(l))).join('\n') + '\n')
    step(`流し直す（${side}。${keys.size} 行）`, binary, [`${temp}.again`, `${temp}.again.out`, '--jobs', String(Math.max(1, Math.floor(Number(jobs) / 2))), '--secs', secs])
    for (const [k, a] of parse(readFileSync(`${temp}.again.out`, 'utf8'))) rows.set(k, a)
  }
  return keys.size
}

const text = (rows) => [...rows].map(([k, a]) => `${[k, a.end, a.kind, a.exact, a.value, a.ms].join('\t')}\n`).join('')

function prepare(dir, side) {
  mkdirSync(dir, { recursive: true })
  const tree = baseTree(baseRef())
  const data = [root, tree]
  const [latex, from] = side === 'now' ? [root, root] : [tree, tree]
  tables(join(dir, `${side}.tsv`), latex, data)
  if (side === 'old') copyFileSync(join(root, TOOL), join(tree, TOOL))
  copyFileSync(build(from, side), join(dir, side))
}

function share(dir, part) {
  const [k] = part.split('/')
  const files = {}
  const got = {}
  for (const side of ['now', 'old']) {
    const binary = join(dir, side)
    chmodSync(binary, 0o755)
    files[side] = { binary, table: join(dir, `${side}.tsv`), temp: join(dir, `${side}-${k}`) }
    flow(`流す（${side} ${part}）`, binary, files[side].table, `${files[side].temp}.out`, ['--part', part])
    got[side] = parse(readFileSync(`${files[side].temp}.out`, 'utf8'))
  }
  again(got.now, got.old, files)
  for (const side of ['now', 'old']) writeFileSync(`${files[side].temp}.out`, text(got[side]))
}

function whole() {
  mkdirSync(keep, { recursive: true })
  const ref = has('--no-base') ? null : baseRef()
  const tree = ref && baseTree(ref)
  const data = tree ? [root, tree] : [root]
  const table = { now: join(keep, 'now.tsv'), old: join(keep, 'old.tsv') }
  tables(table.now, root, data)
  const binary = { now: build(root, 'now') }
  flow('流す（今の版）', binary.now, table.now, join(keep, 'now.out'))
  const now = parse(readFileSync(join(keep, 'now.out'), 'utf8'))

  let old = null
  if (ref) {
    tables(table.old, tree, data)
    // 前の答えは、版と道具が同じなら使い回す。無い行（新しく足した行）だけを流す
    const tool = createHash('sha256').update(readFileSync(join(root, TOOL))).update(secs).digest('hex').slice(0, 8)
    const kept = join(keep, `${ref.slice(0, 12)}-${tool}`)
    binary.old = `${kept}${EXE || '.bin'}`
    if (!existsSync(binary.old)) {
      copyFileSync(join(root, TOOL), join(tree, TOOL))
      copyFileSync(build(tree, 'old'), binary.old)
    }
    const all = existsSync(`${kept}.out`) ? parse(readFileSync(`${kept}.out`, 'utf8')) : new Map()
    const rest = lines(table.old).filter((l) => !all.has(keyOf(l)))
    if (rest.length) {
      writeFileSync(join(keep, 'rest.tsv'), `${rest.join('\n')}\n`)
      flow(`流す（前の版 ${ref.slice(0, 9)}。${rest.length} 行）`, binary.old, join(keep, 'rest.tsv'), join(keep, 'rest.out'))
      for (const [k, a] of parse(readFileSync(join(keep, 'rest.out'), 'utf8'))) all.set(k, a)
      writeFileSync(`${kept}.new`, text(all))
      renameSync(`${kept}.new`, `${kept}.out`)
    }
    // 前の版の表に残る、今は流さない行（--only・消した行の控え）は比べない
    old = new Map(lines(table.old).map((l) => [keyOf(l), all.get(keyOf(l))]))
    const files = { now: { binary: binary.now, table: table.now, temp: join(keep, 'now') }, old: { binary: binary.old, table: table.old, temp: join(keep, 'old') } }
    console.error(`変わった行の流し直し: ${again(now, old, files)} 行`)
  }

  const c = compare(wants(readFileSync(`${table.now}.want`, 'utf8')), now, old)
  const how = { texts: has('--texts'), wrong: has('--wrong'), compared: old !== null }
  console.log(report(c, now, { ...how, most: 5 }))
  writeFileSync(join(keep, 'report.md'), `${report(c, now, how)}\n`)
  if (c.worse || c.missing.length) process.exitCode = 1

  if (has('--solo')) {
    flow('流す（1 組 1 処理）', binary.now, table.now, join(keep, 'solo.out'), ['--solo'])
    const solo = parse(readFileSync(join(keep, 'solo.out'), 'utf8'))
    const apart = [...now].filter(([k, a]) => ['end', 'kind', 'exact', 'value'].some((f) => a[f] !== solo.get(k)?.[f]))
    console.log(`\n1 組 1 処理の答えと違う行: ${apart.length}（全部で ${now.size} 行）`)
    for (const [k, a] of apart) console.log(`- ${k}\n  - 続けて: ${a.end} ${a.kind} ${a.exact} ${a.value}\n  - 1 つずつ: ${Object.values(solo.get(k) ?? {}).join(' ')}`)
    if (apart.length) process.exitCode = 1
  }
}

if (has('--prepare')) prepare(resolve(opt('--prepare')), opt('--side'))
else if (has('--bins')) share(resolve(opt('--bins')), opt('--part', '1/1'))
else whole()
