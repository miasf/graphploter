// figure_check の出力をまとめる: 間違い（解でない点・余分な塗り）→ 描き落とし → 粗さ、に分けて数え、悪い行を並べる。
//
//   node core/scripts/figures/report.mjs <出力.tsv> [前の版の出力.tsv] [--rows 40]
//
// 段は、ずれが線の太さ（1/1000）の 3 倍を超えるか。線の太さを超えるだけのものは「粗さ」。
// 調べた点の 1/1000 より少ない点だけが悪い行も「粗さ」に入れる（ただし 1/100 を超えるずれは、1 点でも間違い・描き落とし）。
// 前の版を渡すと、良くなった行・悪くなった行と、頂点の数・描く時間が 1.2 倍を超えて増えた行も出す
import { readFileSync } from 'node:fs'

const args = process.argv.slice(2)
const at = args.indexOf('--rows')
const most = at < 0 ? 40 : Number(args.splice(at, 2)[1])
const read = (path) =>
  readFileSync(path, 'utf8').split('\n').filter(Boolean).map((l) => {
    const c = l.split('\t')
    if (c[1] !== '調べた') return { name: c[0], state: c[1], why: c[2] ?? '' }
    const n = (t) => t.split(',').map(Number)
    const [off, lost] = [n(c[6]), n(c[8])]
    const bad = (v, all) => v[2] > 0 || v[1] > all / 1000
    const grade = bad(off, +c[5]) ? '間違い' : bad(lost, +c[7]) ? '描き落とし' : off[0] + lost[0] > 0 ? '粗さ' : '合う'
    return { name: c[0], state: '調べた', shape: c[2], count: +c[3], ms: +c[4], all: +c[5], off, sols: +c[7], lost, at: c[9], kind: c[10], grade, line: l }
  })
const tally = (list, key) => [...list.reduce((m, r) => m.set(key(r), (m.get(key(r)) ?? 0) + 1), new Map())].sort((a, b) => b[1] - a[1]).map(([k, n]) => `${k} ${n}`).join('・')

const now = read(args[0])
console.log(`行 ${now.length}: ${tally(now, (r) => r.state)}`)
const seen = now.filter((r) => r.state === '調べた')
console.log(`調べた行: ${tally(seen, (r) => r.grade)}`)
for (const grade of ['間違い', '描き落とし']) {
  const bad = seen.filter((r) => r.grade === grade)
  console.log(`\n## ${grade} ${bad.length}（${tally(bad, (r) => r.shape)}）`)
  for (const r of bad.slice(0, most)) console.log(`${r.name}\t${r.shape}\tずれ ${r.off}/${r.all}\t落ち ${r.lost}/${r.sols}\t${r.at}\t${r.kind.slice(0, 60)}`)
}
if (args[1]) {
  const old = new Map(read(args[1]).map((r) => [r.name, r]))
  const rank = { 合う: 0, 粗さ: 1, 描き落とし: 2, 間違い: 3 }
  const both = seen.map((r) => [r, old.get(r.name)]).filter(([, o]) => o?.state === '調べた')
  const moved = (sign) => both.filter(([r, o]) => sign * (rank[r.grade] - rank[o.grade]) > 0)
  const show = (title, list, text) => {
    console.log(`\n## ${title} ${list.length}`)
    for (const [r, o] of list.slice(0, most)) console.log(`${r.name}\t${text(r, o)}`)
  }
  const change = (r, o) => `${o.grade} → ${r.grade}\t${r.at}`
  show('良くなった行', moved(-1), change)
  show('悪くなった行', moved(1), change)
  show('頂点の数が 1.2 倍を超えた行', both.filter(([r, o]) => r.count > 1.2 * o.count && r.count > o.count + 20), (r, o) => `${o.count} → ${r.count}`)
  show('描く時間が 1.2 倍を超えた行（20 ms 以上）', both.filter(([r, o]) => r.ms > 1.2 * o.ms && r.ms > 20), (r, o) => `${o.ms} → ${r.ms} ms`)
  const gone = now.filter((r) => r.state !== '調べた' && old.get(r.name)?.state === '調べた').map((r) => [r, r])
  show('調べられなくなった行', gone, (r) => r.state)
}
