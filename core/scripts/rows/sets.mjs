// 数行の組の表（core/tests/data/unseen_sets.tsv の形）を、画面の道と表のテストの道の両方で流し、成績を出す（kc47。docs/unseen-sets.md）。
//
//   node --experimental-strip-types --no-warnings core/scripts/rows/sets.mjs 表.tsv [--bin 実行ファイル] [--jobs 4] [--secs 20] [--every] [--good] [--only 番号,番号]
//
// 画面の道: web/src/lib/sentRows.ts が選んだ行だけを渡す。表の道: 上の行を全部渡す（tables.mjs と同じスライダーの決まり）。
// --without: 図・スライダーになる行に包んで渡す @given(…) を渡さない（その段の入る前の答え）
// --every: 終わりの行だけでなく、途中の行の答えも出す。--good: 合っている組も出す
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { latexToSetText } from '../../../web/src/lib/latex.ts'
import { sentRows } from '../../../web/src/lib/sentRows.ts'
import { parse, verdict } from './compare.mjs'
import { letters } from './tables.mjs'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..')
const keep = join(root, 'core/target/rows')
const args = process.argv.slice(2)
const opt = (n, d) => (args.includes(n) ? args[args.indexOf(n) + 1] : d)
const bin = opt('--bin', join(root, `core/target/fasttest/examples/row_table${process.platform === 'win32' ? '.exe' : ''}`))
if (!existsSync(bin)) throw Error(`無い実行ファイル: ${bin}（cargo build --profile fasttest --example row_table）`)
const clean = (s) => s.replace(/[\t\n ]+/g, ' ')
const only = opt('--only', '').split(',').filter(Boolean)

const sets = readFileSync(args[0], 'utf8').split(/\r?\n/).filter((l) => l && !l.startsWith('#')).map((l) => {
  const [no, field, text, want, why] = l.split('\t')
  return { no, field, rows: text.split(';;').map((r) => r.trim()), want, why }
}).filter((s) => only.length === 0 || only.includes(s.no))

const jobs = []
const unread = new Map()
for (const s of sets) {
  s.rows.forEach((latex, k) => {
    // 途中の行も、全部の行を打った一覧の中の答え
    const key = `${s.no}|画面|${k}`
    let sent
    try {
      sent = sentRows(s.rows)
      latexToSetText(latex)
    } catch (e) {
      unread.set(key, `画面の変換: ${e.message}`.replace(/\s+/g, ' '))
      return
    }
    const r = sent.rows[k]
    if (r.text === null && r.slider === undefined) return
    const rows = [...sent.sliders.map(([n, v]) => `$${n}=${v}`), ...r.given.filter((g) => !args.includes('--without') || !g.startsWith('@given(')), r.text ?? r.slider].map(clean)
    s.sent ??= []
    s.sent[k] = rows
    jobs.push(`${key}\t${r.line ? 'line ' : ''}view=10 value\t${rows.join(' ; ')}`)
  })
  const key = `${s.no}|表`
  try {
    jobs.push(`${key}\tline all view=10 value\t${letters(s.rows.map((l) => clean(latexToSetText(l)).trim())).join(' ; ')}`)
  } catch (e) {
    unread.set(key, `画面の変換: ${e.message}`.replace(/\s+/g, ' '))
  }
}
mkdirSync(keep, { recursive: true })
const [input, output] = [join(keep, `sets-${process.pid}.tsv`), join(keep, `sets-${process.pid}.out`)]
writeFileSync(input, `${jobs.join('\n')}\n`)
const r = spawnSync(bin, [input, output, '--jobs', opt('--jobs', '4'), '--secs', opt('--secs', '20')], { stdio: 'inherit' })
if (r.status !== 0) throw Error(`row_table が終了コード ${r.status ?? r.signal}`)
const got = parse(readFileSync(output, 'utf8'))
const answer = (key) => got.get(key) ?? { end: '誤り', kind: unread.get(key) ?? 'スライダーの行', exact: '', value: '', ms: 0 }

/** 正しい・逆の真偽・決められない・誤り（読めない・時間切れ・止まった）・図だけ（真偽を問う行に真偽を言わない） */
function grade(want, a) {
  const v = verdict(a)
  if (want === '中') return v === '真' || v === '偽' ? '逆の真偽' : a.end === '答えた' ? '正しい' : '誤り'
  if (want === '図') return a.end === '答えた' && v !== '偽' ? '正しい' : a.end === '答えた' ? '逆の真偽' : '誤り'
  if (v === want) return '正しい'
  if (v === '真' || v === '偽') return '逆の真偽'
  return v === '決められない' ? '決められない' : v === '図や値' ? '図だけ' : '誤り'
}
const GRADES = ['正しい', '逆の真偽', '決められない', '誤り', '図だけ']
const count = (list, of) => GRADES.map((g) => list.filter((s) => of(s) === g).length)
const last = (s) => answer(`${s.no}|画面|${s.rows.length - 1}`)
for (const s of sets) {
  s.screen = grade(s.want, last(s))
  s.table = grade(s.want, answer(`${s.no}|表`))
}
console.log(`| 分野 | 組 | ${GRADES.join(' | ')} | 1 秒超 |`)
for (const [field, list] of [...Map.groupBy(sets, (s) => s.field.split('・')[0]), ['計', sets]]) console.log(`| ${field} | ${list.length} | ${count(list, (s) => s.screen).join(' | ')} | ${list.filter((s) => last(s).ms > 1000).length} |`)
console.log(`| 表の道の計 | ${sets.length} | ${count(sets, (s) => s.table).join(' | ')} | ${sets.filter((s) => answer(`${s.no}|表`).ms > 1000).length} |`)
console.log(`画面の道と表の道で違う組 ${sets.filter((s) => s.screen !== s.table).length}`)
const show = (a) => `${verdict(a)} ${a.kind.slice(0, 220)}${a.exact || a.value ? ` [${a.exact}|${a.value}]` : ''} ${a.ms}ms`
for (const s of sets) {
  const rows = s.rows.map((_, k) => answer(`${s.no}|画面|${k}`))
  const middle = rows.slice(0, -1).flatMap((a, k) => (a.kind === 'スライダーの行' || (!args.includes('--every') && verdict(a) !== '偽' && a.end === '答えた') ? [] : [`   途中 ${k + 1}: ${show(a)}`]))
  if (!args.includes('--good') && s.screen === '正しい' && s.table === '正しい' && middle.length === 0) continue
  console.log(`\n${s.no}［${s.want}］画面: ${s.screen}・表: ${s.table}  ${s.rows.join(' ;; ')}`)
  console.log(`   渡す: ${(s.sent?.[s.rows.length - 1] ?? []).join(' ; ')}`)
  console.log(`   画面: ${show(last(s))}`)
  if (s.table !== s.screen) console.log(`   表  : ${show(answer(`${s.no}|表`))}`)
  middle.forEach((l) => console.log(l))
}
