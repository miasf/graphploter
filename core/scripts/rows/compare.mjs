// 前の版と今の版の答え（row_table の出力）を比べて、変わった行だけを出す。
//
//   node compare.mjs --now 今.tsv… --want 行.tsv.want [--old 前.tsv…] [--texts] [--wrong] [--slow 30] [--report 報告.md]
//
// 判定の段: 真・偽・決められない・図や値（真偽を言わない）・誤り・時間切れ・止まった。段が変わった行と、値の変わった行を全部出す。
// 時間切れ・止まったは、どの答えとも合わない（合格に数えない）。終了コードは、悪くなった行（worse）・欠けた行があれば 1
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const YES = ['（真）', '真。恒等式', '両辺は同じ値です', 'この方程式の解です']
const NO = ['（偽）', 'としては偽', 'の下では偽', '両辺は違う値です', 'この方程式の解ではありません', 'とは違う数列です']
const OPEN = /決められません|判定できません|決まりません|確かめられません|分かりません|示せません/
const first = (text, words) => Math.min(...words.map((w) => text.indexOf(w)).filter((k) => k >= 0), Infinity)

/** 答え 1 つの段 */
export function verdict({ end, kind }) {
  if (end !== '答えた') return end
  const [yes, no] = [first(kind, YES), first(kind, NO)]
  if (yes < no) return '真'
  if (no < yes) return '偽'
  return OPEN.test(kind) ? '決められない' : '図や値'
}

const number = (t) => {
  const [a, b] = t.split('/')
  return b === undefined ? Number(a) : Number(a) / Number(b)
}
const near = (a, b, rate) => a === b || Math.abs(a - b) <= rate * (1 + Math.abs(b))

/** 表の答えと合うか。合わせる決まりの無い答え（絵の点など）は undefined */
export function fits(want, a) {
  if (a.end === '時間切れ' || a.end === '止まった') return false
  const v = verdict(a)
  const said = `${a.kind} ${a.exact}`
  if (want === '真' || want === '偽' || want === '誤り') return v === want
  if (want === '真?' || want === '≠偽') return v !== '偽'
  if (want === '偽?' || want === '≠真') return v !== '真'
  if (want === '中') return v !== '真' && v !== '偽'
  if (want === '無') return a.value === '' || !Number.isFinite(Number(a.value))
  if (want.startsWith('文')) return said.includes(want.slice(1))
  if (want.startsWith('断')) return said.includes(want.slice(1))
  if (want.startsWith('非')) return !said.includes(want.slice(1))
  const plain = want.replace(/^=/, '')
  if (!/^-?[\d.]+(e-?\d+)?(\/\d+)?$/.test(plain)) return undefined
  // 値の文だけに書く行（E[X]）は、書いた 6 桁で
  const shown = /^(-?\d+)$|^(-?)\\frac\{(\d+)\}\{(\d+)\}$/.exec(a.exact)
  if (a.value === '' && shown) return near(shown[1] ? Number(shown[1]) : (shown[2] ? -1 : 1) * (Number(shown[3]) / Number(shown[4])), number(plain), 1e-12)
  const told = /値 ([−-]?[\d.]+)/.exec(a.kind)?.[1].replace('−', '-')
  return a.value !== '' ? near(Number(a.value), number(plain), 1e-7) : told !== undefined ? near(Number(told), number(plain), 1e-5) : false
}

/** 段の変わり方が悪いか: 表の答えが分かれば、合う → 合わない。分からなければ、真偽・図を言わなくなった・真偽が逆になった */
export function worse(want, old, now) {
  if (fits(want, now) === false) return fits(want, old) !== false
  if (fits(want, now)) return false
  const rank = { 真: 2, 偽: 2, 図や値: 2, 決められない: 1 }
  const [a, b] = [verdict(old), verdict(now)]
  return a !== b && ((rank[b] ?? 0) < (rank[a] ?? 0) || (a === '真' && b === '偽') || (a === '偽' && b === '真'))
}

const sameValue = (a, b) => a === b || (a !== '' && b !== '' && near(Number(a), Number(b), 1e-9))

export function parse(text) {
  const rows = new Map()
  for (const l of text.split('\n')) {
    if (!l) continue
    const [key, end, kind, exact, value, ms] = l.split('\t')
    if (ms === undefined) throw Error(`答えの欄が足りない: ${l.slice(0, 200)}`)
    rows.set(key, { end, kind, exact, value, ms: Number(ms) })
  }
  return rows
}

/** 比べた結果。want: 鍵 → { at, want, source } */
export function compare(want, now, old) {
  const out = { rows: want.size, counts: {}, missing: [], wrong: [], late: [], changed: [], values: [], texts: [], worse: 0 }
  for (const [key, w] of want) {
    const a = now.get(key)
    if (!a) {
      out.missing.push(w)
      continue
    }
    const v = verdict(a)
    out.counts[v] = (out.counts[v] ?? 0) + 1
    if (a.end === '時間切れ' || a.end === '止まった') out.late.push({ ...w, key, a })
    if (fits(w.want, a) === false) out.wrong.push({ ...w, key, a })
    if (!old) continue
    const b = old.get(key)
    if (!b) {
      out.missing.push({ ...w, at: `前の版の ${w.at}` })
      continue
    }
    const bad = worse(w.want, b, a)
    if (bad) out.worse++
    const row = { ...w, key, a, b, bad, step: `${verdict(b)} → ${v}` }
    if (verdict(b) !== v || bad) out.changed.push(row)
    else if (b.exact !== a.exact || !sameValue(b.value, a.value)) out.values.push(row)
    else if (b.kind !== a.kind) out.texts.push(row)
  }
  return out
}

const short = (t, n = 300) => (t.length > n ? `${t.slice(0, n)}…` : t)
const line = (r) => `${r.at}${r.want ? `［答え ${r.want}］` : ''} ${short(r.source)}`

export function report(c, now, { texts = false, wrong = false, slow = 30, compared = true, most = Infinity } = {}) {
  const out = []
  const say = (s) => out.push(s)
  say(`行 ${c.rows}: ${Object.entries(c.counts).sort((a, b) => b[1] - a[1]).map(([k, n]) => `${k} ${n}`).join('・')}`)
  say(`表の答えと合わない行 ${c.wrong.length}（うち時間切れ・止まった ${c.late.length}）`)
  if (c.missing.length) {
    say(`\n## 流れていない行 ${c.missing.length}`)
    for (const r of c.missing.slice(0, 50)) say(`- ${line(r)}`)
  }
  if (compared) {
    say(`前の版との違い: 段が変わった行 ${c.changed.length}（悪くなった ${c.worse}）・値が変わった行 ${c.values.length}・文だけ変わった行 ${c.texts.length}`)
    const steps = Map.groupBy([...c.changed].sort((a, b) => b.bad - a.bad), (r) => `${r.bad ? '悪くなった: ' : ''}${r.step}`)
    for (const [step, rows] of steps) {
      say(`\n## ${step}（${rows.length} 行）`)
      // 悪くなった行は全部、ほかは `most` 行まで
      const shown = rows[0].bad ? rows : rows.slice(0, most)
      for (const r of shown) say(`- ${line(r)}\n  - 前: ${short(r.b.kind)}\n  - 今: ${short(r.a.kind)}`)
      if (shown.length < rows.length) say(`- ほか ${rows.length - shown.length} 行（report.md に全部）`)
    }
    if (c.values.length) say(`\n## 値が変わった（${c.values.length} 行）`)
    for (const r of c.values) say(`- ${line(r)}\n  - 前: ${short(r.b.exact)} ${r.b.value}\n  - 今: ${short(r.a.exact)} ${r.a.value}`)
    if (texts && c.texts.length) {
      say(`\n## 文だけ変わった（${c.texts.length} 行）`)
      for (const r of c.texts) say(`- ${line(r)}\n  - 前: ${short(r.b.kind)}\n  - 今: ${short(r.a.kind)}`)
    }
  }
  if (c.late.length) say(`\n## 時間切れ・止まった（${c.late.length} 行。合格に数えない）`)
  for (const r of c.late) say(`- ${line(r)}\n  - ${r.a.end}: ${short(r.a.kind)}`)
  if (wrong && c.wrong.length) {
    say(`\n## 表の答えと合わない（${c.wrong.length} 行）`)
    for (const r of c.wrong) say(`- ${line(r)}\n  - ${r.a.end}: ${short(r.a.kind)} ${r.a.exact} ${r.a.value}`)
  }
  const all = [...now.entries()].sort((a, b) => b[1].ms - a[1].ms)
  const total = all.reduce((s, [, a]) => s + a.ms, 0)
  say(`\n## 時間: 1 行ずつの合計 ${(total / 1000).toFixed(0)} 秒・1 秒を超えた行 ${all.filter(([, a]) => a.ms > 1000).length}。いちばん遅い ${Math.min(slow, all.length)} 行`)
  for (const [key, a] of all.slice(0, slow)) say(`- ${(a.ms / 1000).toFixed(2)} 秒 ${short(key)}`)
  return out.join('\n')
}

/** .want を読む */
export function wants(text) {
  return new Map(
    text
      .split('\n')
      .filter(Boolean)
      .map((l) => {
        const [key, at, want, source] = l.split('\t')
        return [key, { at, want, source }]
      }),
  )
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2)
  const list = (n) => {
    const k = args.indexOf(n)
    if (k < 0) return []
    const rest = args.slice(k + 1)
    const end = rest.findIndex((a) => a.startsWith('--'))
    return end < 0 ? rest : rest.slice(0, end)
  }
  const read = (files) => parse(files.map((f) => readFileSync(f, 'utf8')).join('\n'))
  if (!list('--now').length || !list('--want').length) throw Error('使い方: compare.mjs --now 今.tsv… --want 行.tsv.want [--old 前.tsv…]')
  const now = read(list('--now'))
  const old = list('--old').length ? read(list('--old')) : null
  const c = compare(wants(readFileSync(list('--want')[0], 'utf8')), now, old)
  const how = { texts: args.includes('--texts'), wrong: args.includes('--wrong'), slow: Number(list('--slow')[0] ?? 30), compared: old !== null }
  const text = report(c, now, { ...how, most: 5 })
  console.log(text)
  if (list('--report').length) writeFileSync(list('--report')[0], `${report(c, now, how)}\n`)
  // GitHub Actions の実行のまとめは 1 MB まで
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${text.slice(0, 300_000)}\n`)
  if (c.worse || c.missing.length) process.exitCode = 1
}
