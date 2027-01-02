// 答えの表の行を「画面に打った道」で流し、表の答えと合わない行を出す（core/scripts/rows/README.md の「画面の道」）。
//
//   node --experimental-strip-types --no-warnings core/scripts/rows/screen.mjs [--all] [--only 表の名前] [--states 300] [--bin 実行ファイル] [--jobs 4] [--secs 5]
//
// 表を読むテスト（run.mjs）は、上の行を全部「定義」として渡す。画面は、web/src/lib/ の決まりが選んだ行だけを渡す。その違いで答えが変わる行を見つける。
// 渡す行は web/src/lib/sentRows.ts が求める（画面は起こさない）。LaTeX の無い表の行は使わない。
// 既定は、複数行の組から等間隔に選んだ約 1,500 組（1 分以内）。--all は全部の組。
// --states N: N 組を 1 行ずつ打った途中の状態（下の行が無い・上の行を 1 つ消した・上の 2 行を入れ替えた）でも流し、
//   「条件を減らしたら真になった偽」「上の行の順番で変わった真偽」を出す（条件を減らして真になる偽は無い。偽の反例は、条件が減っても反例のまま）
import { execFileSync, spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { availableParallelism } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { sentRows } from '../../../web/src/lib/sentRows.ts'
import { fits, parse, verdict } from './compare.mjs'
import { make } from './tables.mjs'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..')
const keep = join(root, 'core/target/rows')
const args = process.argv.slice(2)
const opt = (n, d) => (args.includes(n) ? args[args.indexOf(n) + 1] : d)
const truth = (v) => v === '真' || v === '偽'
const clean = (s) => s.replace(/[\t\n]+/g, ' ')

/** 1 つの行を流す 1 組（row_table の欄）。スライダーの行・変換できない行は null */
function job(key, sent, at, value = false) {
  const r = sent.rows[at]
  if (r.text === null) return null
  const rows = [...sent.sliders.map(([n, v]) => `$${n}=${v}`), ...r.given, r.text].map(clean)
  return `${key}\t${r.line ? 'line ' : ''}view=10${value ? ' value' : ''}\t${rows.join(' ; ')}`
}

function flow(jobs) {
  if (jobs.length === 0) return new Map()
  mkdirSync(keep, { recursive: true })
  const [input, output] = [join(keep, 'screen.tsv'), join(keep, 'screen.out')]
  writeFileSync(input, `${jobs.join('\n')}\n`)
  const r = spawnSync(binary(), [input, output, '--jobs', opt('--jobs', String(availableParallelism())), '--secs', opt('--secs', '5')], { stdio: 'inherit' })
  if (r.status !== 0) throw Error(`row_table が終了コード ${r.status ?? r.signal}`)
  return parse(readFileSync(output, 'utf8'))
}
let built
function binary() {
  built ??= opt('--bin', '')
  if (built) return built
  execFileSync('cargo', ['build', '--profile', 'fasttest', '--example', 'row_table'], { cwd: join(root, 'core'), stdio: 'inherit' })
  return (built = join(root, `core/target/fasttest/examples/row_table${process.platform === 'win32' ? '.exe' : ''}`))
}
if (opt('--bin', '') && !existsSync(opt('--bin', ''))) throw Error(`無い実行ファイル: ${opt('--bin')}`)

/** 表の、LaTeX で書いた複数行の組 */
async function sets() {
  const { rows } = await make({ only: new RegExp(opt('--only', '.')) })
  const seen = new Map()
  for (const r of rows) {
    if (!r.source.includes('\\') || !r.source.includes(';;') || !/\bline\b/.test(r.how)) continue
    const own = r.source.split(';;').map((l) => l.trim()).filter(Boolean)
    // m=ord_0 f の m の値は、画面では計算エンジンの答えから決まる（ここでは分からないので使わない）
    if (own.some((l) => /^[a-z]=\\operatorname\{ord\}/.test(l))) continue
    if (own.length > 1 && !seen.has(own.join(';;'))) seen.set(own.join(';;'), { rows: own, want: r.want, at: r.at })
  }
  return [...seen.values()]
}
const every = (list, n) => (list.length <= n ? list : Array.from({ length: n }, (_, k) => list[Math.floor((k * list.length) / n)]))

async function answers() {
  const all = await sets()
  const chosen = args.includes('--all') ? all : every(all, 1500)
  const jobs = chosen.flatMap((s, n) => job(String(n), sentRows(s.rows), s.rows.length - 1, !truth(s.want)) ?? [])
  const got = flow(jobs)
  const wrong = []
  const lost = []
  chosen.forEach((s, n) => {
    const a = got.get(String(n))
    if (!a || fits(s.want, a) !== false) return
    const v = verdict(a)
    const other = /^(?:[真偽中]|≠.|.\?)$/.test(s.want) || s.want === ''
    ;(truth(v) && other ? wrong : lost).push(`- ${s.at}［答え ${s.want}］ ${s.rows.join(' ;; ')}\n  - ${v}: ${a.kind.slice(0, 200)}`)
  })
  console.log(`画面の道で流した組 ${got.size}（全部で ${all.length}）・間違った真偽 ${wrong.length}・表の答えに届かない ${lost.length}`)
  for (const [title, list] of [['間違った真偽', wrong], ['答えに届かない', lost]]) if (list.length) console.log(`\n## ${title}\n${list.join('\n')}`)
  if (wrong.length) process.exitCode = 1
}

async function states(count) {
  const chosen = every((await sets()).filter((s) => truth(s.want) && s.rows.length > 2).concat((await sets()).filter((s) => truth(s.want) && s.rows.length === 2)), count)
  const jobs = []
  const cases = []
  const push = (n, name, rows, at) => {
    const key = `${n}|${name}|${at}`
    const j = job(key, sentRows(rows), at)
    if (j !== null && !cases.some((c) => c.key === key)) {
      jobs.push(j)
      cases.push({ key, n, name, rows, at })
    }
  }
  chosen.forEach((s, n) => {
    const last = s.rows.length - 1
    s.rows.forEach((_, k) => {
      push(n, '全部', s.rows, k)
      if (k < last) push(n, '下が無い', s.rows.slice(0, k + 1), k)
      if (k < last) push(n, `${k + 1} 行目を消す`, s.rows.filter((_, j) => j !== k), last - 1)
    })
    if (last > 1) push(n, '上の 2 行を入れ替える', [s.rows[1], s.rows[0], ...s.rows.slice(2)], last)
  })
  const got = flow(jobs)
  const at = (n, name, k) => got.get(`${n}|${name}|${k}`)
  const found = []
  for (const c of cases) {
    const s = chosen[c.n]
    const last = s.rows.length - 1
    const a = got.get(c.key)
    const v = verdict(a)
    const say = (why) => found.push(`- ${why}: ${s.at}［答え ${s.want}］ ${c.rows.slice(0, c.at + 1).join(' ;; ')}\n  - ${a.kind.slice(0, 200)}`)
    // 元の宣言 a∈G を消すと、a は数の文字になり別の文なので見ない
    const declared = c.name.endsWith('消す') && /\\in\b/.test(s.rows[Number.parseInt(c.name) - 1])
    if (c.name.endsWith('消す') && !declared && v === '真' && s.want === '偽') say(`${c.name}と、偽が真になる`)
    if (c.name.startsWith('上の 2 行') && truth(v) && v !== s.want) say('上の行を入れ替えると、間違った真偽')
    if (c.name === '全部' && c.at === last && truth(v) && v !== s.want) say('全部の行で、間違った真偽')
    const whole = c.name === '下が無い' ? verdict(at(c.n, '全部', c.at) ?? a) : v
    if (truth(v) && truth(whole) && v !== whole) say(`下の行を打つと、${v}が${whole}になる`)
  }
  console.log(`途中の状態 ${cases.length}（${chosen.length} 組）・間違った真偽の疑い ${found.length}`)
  found.forEach((l) => console.log(l))
  if (found.length) process.exitCode = 1
}

await (args.includes('--states') ? states(Number(opt('--states', 300))) : answers())
