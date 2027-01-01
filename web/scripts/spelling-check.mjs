// 答えの表（core/tests/data/）の LaTeX の行を、書き方だけを替えて（src/lib/spellingWays.ts）変換し、前後の答えを比べる。
//
//   node --experimental-strip-types --no-warnings scripts/spelling-check.mjs [--way 名前の正規表現] [--only 表の正規表現] [--every 3] [--typed] [--show 5] [--engine row_table の場所]
//
// 貼り付けの直し（latexPaste.ts）→ 変換（latex.ts）→ 計算エンジンの順に流す。--typed は貼り付けの直しを通さない（保存した行・共有した行）。
// 変換した文が同じなら、答えも同じ。違う文になった行だけを、計算エンジン（core/examples/row_table.rs の実行ファイル）で流して比べる。
//   cd core && cargo build --profile fasttest --example row_table
// --engine が無ければ、変換した文の違いまでを出す。--every N は、行を N 行に 1 行だけ使う。結果の全部は OS の一時置き場の spelling-check.json
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { make } from '../../core/scripts/rows/tables.mjs'
import { latexToSetText } from '../src/lib/latex.ts'
import { normalizeExternalLatex } from '../src/lib/latexPaste.ts'
import { WAYS } from '../src/lib/spellingWays.ts'

const args = process.argv.slice(2)
const opt = (n, d) => (args.includes(n) ? args[args.indexOf(n) + 1] : d)
const way = new RegExp(opt('--way', '.'))
const every = Number(opt('--every', '1'))
const show = Number(opt('--show', '4'))
const engine = opt('--engine')
const typed = args.includes('--typed')

const { rows } = await make({ root: resolve(dirname(fileURLToPath(import.meta.url)), '../..'), only: new RegExp(opt('--only', '.')) })
const sources = new Map()
for (const r of rows) if (r.how !== '読めない' && /\\/.test(r.source) && r.how.includes('line') && !sources.has(r.source)) sources.set(r.source, r)
const picked = [...sources.values()].filter((_, k) => k % every === 0)

const read = (latex) => {
  try {
    return latexToSetText(typed ? latex : normalizeExternalLatex(latex, 'plain')).replace(/\s+/g, ' ').trim()
  } catch (e) {
    return `読めない: ${e.message}`
  }
}
const plain = (latex) => {
  try {
    return latexToSetText(latex).replace(/\s+/g, ' ').trim()
  } catch (e) {
    return `読めない: ${e.message}`
  }
}
const tight = (rows) => rows.join(';;').replace(/\s+/g, '')

const found = []
const count = {}
for (const [name, f] of Object.entries(WAYS)) {
  if (!way.test(name)) continue
  const c = (count[name] = { 行: 0, 同じ文: 0, 読めない: 0, 違う文: 0 })
  for (const r of picked) {
    const before = r.source.split(';;').map((s) => s.trim())
    if (r.source.includes(' ; ')) continue
    const after = before.map(f)
    if (after.every((a, k) => a === before[k])) continue
    c.行++
    const [a, b] = [before.map(plain), after.map(read)]
    if (tight(a) === tight(b)) {
      c.同じ文++
      continue
    }
    const unread = b.find((t) => t.startsWith('読めない: '))
    c[unread ? '読めない' : '違う文']++
    found.push({ way: name, at: r.at, how: r.how, want: r.want, before, after, a, b, unread, base: r.text })
  }
}

const SLIDER = /^([\p{L}\d_{} ]*)=(-?[\d.]+)$/u
const line = (texts) => texts.map((t, k) => (k < texts.length - 1 && SLIDER.test(t) ? `$${t.replace(/^[^=]*/, (n) => n.replace(/[_{} ]/g, ''))}` : t)).join(' ; ')
if (engine && found.length) {
  const jobs = new Map()
  const numbers = new Map()
  const put = (how, text) => {
    const key = `${how}|${text}`
    if (numbers.has(key)) return
    numbers.set(key, `k${numbers.size}`)
    jobs.set(key, `${numbers.get(key)}\t${how}\t${text}`)
  }
  for (const f of found) {
    if (f.unread) continue
    f.x = line(f.a)
    f.y = line(f.b)
    put(f.how, f.x)
    put(f.how, f.y)
  }
  const [inFile, outFile] = ['in', 'out'].map((n) => join(tmpdir(), `spelling-check.${n}.tsv`))
  writeFileSync(inFile, `${[...jobs.values()].join('\n')}\n`)
  const r = spawnSync(engine, [inFile, outFile, '--jobs', '4', '--secs', '20'], { stdio: ['ignore', 'ignore', 'inherit'] })
  if (r.status !== 0) throw Error('計算エンジンが失敗')
  const got = new Map(readFileSync(outFile, 'utf8').split('\n').filter(Boolean).map((l) => {
    const c = l.split('\t')
    return [c[0], c.slice(1, 5)]
  }))
  const verdict = ([end, kind] = ['流れていない', '']) => (end !== '答えた' ? end : /^[^‖]*（真）/.test(kind) ? '真' : /^[^‖]*（偽）/.test(kind) ? '偽' : /決められません|確かめられません/.test(kind) ? '決められない' : '図や値')
  for (const f of found) {
    if (f.unread) continue
    const [x, y] = [f.x, f.y].map((t) => got.get(numbers.get(`${f.how}|${t}`)))
    f.kinds = [x, y]
    f.same = x && y && x.join('\t') === y.join('\t')
    f.step = f.same ? '同じ答え' : verdict(x) !== verdict(y) ? `${verdict(x)}→${verdict(y)}` : '説明だけが違う'
  }
}
for (const [name, c] of Object.entries(count)) {
  const mine = found.filter((f) => f.way === name)
  if (!mine.length) continue
  const steps = {}
  for (const f of mine) if (f.step) steps[f.step] = (steps[f.step] ?? 0) + 1
  console.log(`## ${name}: 行 ${c.行}・同じ文 ${c.同じ文}・読めない ${c.読めない}・違う文 ${c.違う文}${engine ? ` ${JSON.stringify(steps)}` : ''}`)
  const bad = mine.filter((f) => !f.same)
  for (const f of bad.filter((_, k) => k % Math.max(1, Math.floor(bad.length / show)) === 0).slice(0, show)) {
    console.log(`  ${f.at} ${f.after.join(' ;; ').slice(0, 220)}`)
    const k = f.a.findIndex((t, j) => t.replace(/\s+/g, '') !== f.b[j].replace(/\s+/g, ''))
    console.log(`     前 ${f.a[k].slice(0, 200)}\n     後 ${f.b[k].slice(0, 200)}`)
    if (f.kinds && f.step !== '同じ答え') console.log(`     答え ${f.step}: ${f.kinds.map((x) => `${x?.[0]} ${x?.[1]} ${x?.[2]}`.slice(0, 160)).join(' ⟷ ')}`)
  }
}
const total = Object.values(count).reduce((t, c) => ({ 行: t.行 + c.行, 同じ文: t.同じ文 + c.同じ文, 読めない: t.読めない + c.読めない, 違う文: t.違う文 + c.違う文 }), { 行: 0, 同じ文: 0, 読めない: 0, 違う文: 0 })
console.log(`\n合計 ${JSON.stringify(total)}`)
writeFileSync(join(tmpdir(), 'spelling-check.json'), JSON.stringify(found, null, 1))
