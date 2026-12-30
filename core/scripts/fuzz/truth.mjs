// 真偽と値のつじつまを見る（間違った答えを探す）。もとの行から、答えの分かる形で決まる行を作り、真偽・値を比べる。
//
//   node truth.mjs make <行の表.tsv> <出力.txt> [--seed 1] [--count 4000]   2 行 1 組。変え方は 出力.txt.how
//   （fuzz_rows <出力.txt> <答え.tsv> --fixed で流す）
//   node truth.mjs compare <出力.txt> <答え.tsv>                             つじつまの合わない組を出す
//
//   不等   A=B   と A≠B              真偽は逆（どちらも真・どちらも偽は間違い。文字の残る行の「どちらも偽」は正しいので数えない）
//   否定   文    と ¬(文)            逆
//   量化   ∀x∈S P と ∃x∈S ¬P         逆
//   足す   A=B   と (A)+3=(B)+3      同じ
//   倍     A=B   と 2*(A)=2*(B)      同じ
//   かつ   文    と (文)∧(1=1)       同じ
//   値     式    と (式)+1           値の差が 1
// 「決められません」は間違いではない。真と偽が食い違うもの、値が食い違うものだけを出す
import { readFileSync, writeFileSync } from 'node:fs'

const [mode, first, second, ...rest] = process.argv.slice(2)
const opt = (n, d) => (rest.includes(n) ? rest[rest.indexOf(n) + 1] : d)

/** いちばん外の = の位置（1 つだけで、ほかの比べ・論理の記号が外に無いとき） */
function equals(s) {
  let depth = 0
  const found = []
  const cs = [...s]
  for (let k = 0; k < cs.length; k++) {
    const c = cs[k]
    if ('([{⦃⟦⟨'.includes(c)) depth++
    else if (')]}⦄⟧⟩'.includes(c)) depth--
    else if (depth === 0 && '≠<>≤≥∧∨⇒⇔∈⊆,;∣≡∼¬:↦→∀∃≈⊨⊢'.includes(c)) return null
    else if (depth === 0 && c === '=') found.push(k)
  }
  return found.length === 1 ? [cs.slice(0, found[0]).join(''), cs.slice(found[0] + 1).join('')] : null
}
const WAYS = {
  不等: (s) => { const e = equals(s); return e && `${e[0]}≠${e[1]}` },
  否定: (s) => (/[=<>≠∈⊆]/.test(s) && !/^[A-Za-z{][^=]{0,12}=|:⇔|∼/.test(s) ? `¬(${s})` : null),
  量化: (s) => {
    const m = /^@(forall|exists)(\([^()]*(?:\([^()]*\)[^()]*)*\)) (.+)$/u.exec(s)
    return m && !/^@(?:forall|exists|unique)/.test(m[3]) ? `@${m[1] === 'forall' ? 'exists' : 'forall'}${m[2]} ¬(${m[3]})` : null
  },
  足す: (s) => { const e = equals(s); return e && `(${e[0]})+3=(${e[1]})+3` },
  倍: (s) => { const e = equals(s); return e && `2*(${e[0]})=2*(${e[1]})` },
  かつ: (s) => (/[=<>≠∈⊆]/.test(s) && !/^[A-Za-z{][^=]{0,12}=|:⇔|∼/.test(s) ? `(${s})∧(1=1)` : null),
  値: (s) => (/[=<>≠∈⊆∣;∼↦→⇔:]|^@(?:forall|exists)/.test(s.replace(/\([^()]*\)/g, '').replace(/\([^()]*\)/g, '')) ? null : `(${s})+1`),
}

function make() {
  let state = Number(opt('--seed', '1')) >>> 0
  const random = () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = Math.imul(state ^ (state >>> 15), state | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  const pick = (l) => l[Math.floor(random() * l.length)]
  const seen = new Set()
  const rows = readFileSync(first, 'utf8').split('\n').filter(Boolean).map((l) => {
    const [, , , , params, defs, src] = l.split('\t')
    const sliders = params.split('␞').map((p) => p.split('=')).filter((p) => p.length === 2 && Number.isFinite(Number(p[1])) && p[1] !== '')
    return [...sliders.map(([n, v]) => `$${n.replace(/[_{}]/g, '')}=${v}`), ...defs.split('␞').filter((d) => d && d !== src), src]
  }).filter((r) => r.at(-1).length < 300 && r.join('').length < 1500)
  const [out, how] = [[], []]
  for (let tries = 0; how.length < Number(opt('--count', '4000')) && tries < 1000000; tries++) {
    const r = pick(rows)
    const way = pick(Object.keys(WAYS))
    const other = WAYS[way](r.at(-1).trim())
    const line = r.join(' ; ')
    if (!other || seen.has(way + line)) continue
    seen.add(way + line)
    out.push(line, [...r.slice(0, -1), other].join(' ; '))
    how.push(way)
  }
  writeFileSync(second, out.join('\n') + '\n')
  writeFileSync(`${second}.how`, how.join('\n') + '\n')
  console.log(`${how.length} 組`)
}

/** 答えの文から、真（true）・偽（false）・そのほか（null） */
function verdict(x) {
  if (x.kind !== 'ok') return null
  const head = x.text.split(' ‖ ')[0]
  if (/調べた|見積もり|近似|だけ成り立つ|とき/.test(head.slice(0, 30))) return null
  const t = /（真）/.test(head.slice(0, 40))
  const f = /（偽）/.test(head.slice(0, 40))
  return t === f ? null : t
}

function compare() {
  const how = readFileSync(`${first}.how`, 'utf8').split('\n').filter(Boolean)
  const got = new Map(readFileSync(second, 'utf8').split('\n').filter(Boolean).map((l) => {
    const [k, kind, text, , src] = l.split('\t')
    return [Number(k), { kind, text, src }]
  }))
  const count = {}
  how.forEach((way, k) => {
    const [a, b] = [got.get(2 * k), got.get(2 * k + 1)]
    if (!a || !b) return
    let bad = false
    let judged = false
    if (way === '値') {
      const [u, v] = [a, b].map((x) => (x.kind === 'ok' ? x.text.split(' ‖ ')[3] : ''))
      if (u && v && !/[i(]/.test(u + v)) {
        judged = true
        bad = !(Math.abs(Number(v) - Number(u) - 1) <= 1e-6 * (1 + Math.abs(Number(u)))) && Number.isFinite(Number(u))
      }
    } else {
      const [u, v] = [verdict(a), verdict(b)]
      judged = u !== null && v !== null
      const free = /いつでも|一般には|どの|反例/.test(a.text.slice(0, 200) + b.text.slice(0, 200))
      bad = judged && (['不等', '否定', '量化'].includes(way) ? u === v && !(u === false && free && way !== '量化') : u !== v)
    }
    count[way] ??= [0, 0, 0]
    count[way][0]++
    if (judged) count[way][1]++
    if (!bad) return
    count[way][2]++
    console.log(`${way}\n  ${a.src}\n  ${b.src.slice(-300)}\n    ${a.text.slice(0, 220)}\n    ${b.text.slice(0, 220)}`)
  })
  for (const [w, [n, j, b]] of Object.entries(count)) console.log(`${w}: ${n} 組・両方とも決まった ${j}・食い違い ${b}`)
}

if (mode === 'make') make()
else if (mode === 'compare') compare()
else throw Error('使い方: truth.mjs make|compare …（ファイルの頭）')
