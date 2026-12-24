// paste-check.mjs の出力を、群ごとの数と一覧にする（文書 33 の TI12）。
//
//   node scripts/paste-report.mjs <出力.json> [--list A|B|C]
//
// 行ごとに、設定つき（saved）と式だけ（bare）の種類の文・答え・誤り・点の数と範囲を比べ、違えば、変わった依頼の項目で理由を分ける:
//   A 見た目・見せ方の設定   B 式の意味が設定に頼る（範囲・初期値・範囲の欄・読み方の選択・選んだ点）   C 新しく打った行と保存した行の読みの違い
// B のうち、範囲・領域を教科書の書き方で式に書けば（written）設定つきと同じになる行も数える
import { readFileSync } from 'node:fs'

const [file, , which] = process.argv.slice(2)
if (!file) throw Error('使い方: paste-report.mjs <出力.json> [--list A|B|C]')
const all = JSON.parse(readFileSync(file, 'utf8'))

/** 計算の時間で変わる所・行の外の部品は比べない */
const LOOSE = /^(paramSpan\.|unfinished|scene\.(actions|handles|keep)|.*\.fromCache)/
const TIMED = /（[^（）]*まで）/g
const facts = (d) => JSON.stringify([d.error, d.role, (d.kind ?? '').replace(TIMED, ''), Object.entries(d.answers).filter(([k]) => !LOOSE.test(k)).sort()])
/** 点の数は、時間で区切る計算で少し揺れる。種類・範囲で比べる */
const near = (a, b) => {
  const [x, y] = [a.shape, b.shape]
  if (Object.keys(x).join() !== Object.keys(y).join()) return false
  return Object.keys(x).every((k) => {
    const [p, q] = [x[k].box, y[k].box]
    return !p || !q ? Math.abs(x[k].n - y[k].n) <= 0.02 * x[k].n : p.every((v, i) => Math.abs(v - q[i]) <= 0.02 * Math.max(1, Math.abs(p[1] - p[0]), Math.abs(p[3] - p[2])))
  })
}
const same = (a, b) => a.key === b.key || (facts(a) === facts(b) && (a.answers.unfinished !== undefined || near(a, b)))
const request = (d) => (d.key.startsWith('!') ? {} : JSON.parse(d.key))

/** 依頼の項目のうち、式の意味を決めるもの */
const MEANING = ['ranges', 'odeInit', 'odeStart', 'coord', 'hyperbolicModel', 'params', 'geodesic', 'section', 'hidden']
/** ⚙ の値（view の文）のうち、式の意味を決めるもの: 選んだ元の選び方と場所・時間の範囲・時間で変わる流れと読む */
const VIEW_MEANING = /^(?:@\S+ )?(?:pick|at\.\d+|from|to|span|flow\w*|shape|watch|read)=/

function reason(r, i, a, b) {
  const o = r.options[i]
  const [x, y] = [request(a), request(b)]
  // 関係の見せ方（ハッセ図・矢印図）
  if (x.relation?.shape !== y.relation?.shape) return 'A'
  if (a.source !== b.source) {
    const asked = o.boolean || o.complexZ || o.complexEval || o.surfaceModel === false || (r.regions && /@intset|@orient/.test(a.source))
    return o.surfaceModel === false ? 'A' : asked ? 'B' : 'C'
  }
  const keys = [...new Set([...Object.keys(x), ...Object.keys(y)])].filter((k) => JSON.stringify(x[k]) !== JSON.stringify(y[k]))
  const views = (v) => new Set((v ?? '').split('\n').filter((l) => l !== ''))
  const [p, q] = [views(x.view), views(y.view)]
  const lines = [...p].filter((l) => !q.has(l)).concat([...q].filter((l) => !p.has(l)))
  if (keys.some((k) => MEANING.includes(k)) || lines.some((l) => VIEW_MEANING.test(l))) return 'B'
  // 新しい行の印だけの違い
  if (lines.length > 0 && lines.every((l) => /^(?:@\S+ )?(?:line=|px=|range\.)/.test(l)) && keys.every((k) => ['view', 'definitions', 'relation'].includes(k))) return 'C'
  if (keys.includes('definitions') && !keys.includes('view')) return 'C'
  return 'A'
}

const groups = new Map()
const total = { rows: 0, same: 0, A: 0, B: 0, C: 0, error: 0, written: 0, failed: 0, blank: 0 }
const list = []
for (const r of all) {
  const g = groups.get(r.group) ?? { samples: 0, touched: 0, rows: 0, same: 0, A: 0, B: 0, C: 0, error: 0, written: 0 }
  groups.set(r.group, g)
  g.samples++
  if (r.failed) {
    total.failed++
    list.push(['?', r, 0, `終わらなかった: ${r.failed}`])
    continue
  }
  let touched = false
  r.saved.forEach((a, i) => {
    const b = r.bare[i]
    const add = (k) => (g[k]++, total[k]++)
    add('rows')
    if (same(a, b)) return add('same')
    const c = reason(r, i, a, b)
    add(c)
    touched ||= c !== 'A'
    if (!a.error && b.error) add('error')
    const fixed = c === 'B' && r.written && same(a, r.written[i])
    if (fixed) add('written')
    list.push([c, r, i, `${b.error ? `誤り: ${b.error}` : `${a.kind} → ${b.kind}`}${fixed ? ' ［式に書けば同じ］' : ''}`])
  })
  if (touched) g.touched++
}
if (which) {
  for (const [c, r, i, text] of list) if (c === which || c === '?') console.log(`[${r.group}] ${r.label.slice(0, 40)}\n    ${r.saved?.[i].latex.slice(0, 140) ?? ''}\n    ${text.slice(0, 300)}`)
} else {
  console.log('| 群 | 例 | 意味が変わる例 | 行 | 同じ | A | B | C | 誤りになる | 式に書けば同じ |\n|---|---|---|---|---|---|---|---|---|---|')
  for (const [n, g] of groups) console.log(`| ${n} | ${g.samples} | ${g.touched} | ${g.rows} | ${g.same} | ${g.A} | ${g.B} | ${g.C} | ${g.error} | ${g.written} |`)
  console.log(`\n全部: 例 ${all.length}・${JSON.stringify(total)}`)
}
