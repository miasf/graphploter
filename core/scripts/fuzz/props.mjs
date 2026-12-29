// 書き方を変えても答えが変わらないかを見る（空白・余分な括弧・ほかの行の順・文字の付け替え・A=B と B=A）。
//
//   node props.mjs make <行の表.tsv> <出力.txt> [--seed 1] [--count 4000]   2 行 1 組（もとの行・書き方を変えた行）を作る。変え方は 出力.txt.how
//   （fuzz_rows <出力.txt> <答え.tsv> --fixed で流す）
//   node props.mjs compare <出力.txt> <答え.tsv>                            組ごとに答えを比べ、違うものを出す
//
// 行の表は web/scripts/sample-rows.mjs --all --tests の出力。文字の付け替えでは、答えの文の中の名前を戻してから比べる
import { readFileSync, writeFileSync } from 'node:fs'

const [mode, first, second, ...rest] = process.argv.slice(2)
const opt = (n, d) => (rest.includes(n) ? rest[rest.indexOf(n) + 1] : d)
const tokens = (s) => s.match(/@?[A-Za-zα-ωΑ-Ω_]+|\d+(?:\.\d+)?|<=|>=|:=|->|\s+|./gu) ?? []
const WORDS = /^(?:sin|cos|tan|exp|ln|log|sqrt|abs|max|min|det|pi|mod|floor|atan|asin|acos|sinh|cosh|tanh)$/

function make() {
  let state = Number(opt('--seed', '1')) >>> 0
  const random = () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = Math.imul(state ^ (state >>> 15), state | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  const upto = (n) => Math.floor(random() * n)
  const pick = (l) => l[upto(l.length)]
  const rows = readFileSync(first, 'utf8').split('\n').filter(Boolean).map((l) => {
    const [, , , , params, defs, src] = l.split('\t')
    const sliders = params.split('␞').map((p) => p.split('=')).filter((p) => p.length === 2 && Number.isFinite(Number(p[1])) && p[1] !== '')
    return { sliders: sliders.map(([n, v]) => [n.replace(/[_{}]/g, ''), v]), defs: defs.split('␞').filter(Boolean), src }
  }).filter((r) => r.src.length < 300 && r.defs.join('').length < 1200 && !/ ; /.test(r.src))
  const line = (r) => [...r.sliders.map(([n, v]) => `$${n}=${v}`), ...r.defs, r.src].join(' ; ')
  /** 書き方を変える。変えられなければ null */
  const WAYS = {
    // 2 項の記号の前後に空白を足す（命令と括弧・名前と括弧の間は、意味が変わる記法があるので触らない）
    空白: (r) => {
      const s = tokens(r.src).map((t) => (['+', '=', '<=', ',', '∪', '∩', '∈', '∧', '∨', '⇒'].includes(t) && random() < 0.6 ? ` ${t} ` : t)).join('')
      return s === r.src ? null : { ...r, src: s }
    },
    括弧: (r) => {
      // y=式 の右辺か、数だけの式の全部を括弧で囲む
      const m = /^([a-z](?:\([a-z](?:,[a-z])*\))?=)([^=<>,;@⦃∣]+)$/u.exec(r.src)
      if (m) return { ...r, src: `${m[1]}(${m[2]})` }
      return /^[-+*/^().\d\sa-z]+$/.test(r.src) ? { ...r, src: `(${r.src})` } : null
    },
    行の順: (r) => {
      const others = r.defs.filter((d) => d !== r.src)
      if (others.length < 2) return null
      const mixed = [...others].map((d) => [random(), d]).sort((a, b) => a[0] - b[0]).map((x) => x[1])
      return mixed.join() === others.join() ? null : { ...r, defs: mixed }
    },
    文字: (r) => {
      const all = [...r.defs, r.src]
      const names = r.sliders.map((s) => s[0]).filter((n) => /^[a-z]$/.test(n))
      if (!names.length) return null
      const old = pick(names)
      const used = new Set(all.join(''))
      const fresh = ['q', 'g', 'h', 'c', 'b', 'k', 'm', 'p'].filter((c) => !used.has(c) && !names.includes(c))
      if (!fresh.length || all.some((s) => tokens(s).some((t) => t.length > 1 && t.includes(old) && !WORDS.test(t)))) return null
      const now = pick(fresh)
      const swap = (s) => tokens(s).map((t) => (t === old ? now : t)).join('')
      return { sliders: r.sliders.map(([n, v]) => [n === old ? now : n, v]), defs: r.defs.map(swap), src: swap(r.src), names: [old, now] }
    },
    左右: (r) => {
      // 定義にならない等式（左辺が式）だけ
      const m = /^([^=<>≠;∣⦃@{]+)=([^=<>≠;∣⦃@{]+)$/u.exec(r.src)
      if (!m || !/[-+*/^]/.test(m[1]) || /['_{]/.test(r.src) || !/[xyz]/.test(m[1]) || /^\s*[a-zA-Z]+\(/.test(m[2])) return null
      return /[-+*/^\d]/.test(m[2]) ? { ...r, src: `${m[2]}=${m[1]}` } : null
    },
  }
  const [out, how] = [[], []]
  for (let tries = 0; how.length < Number(opt('--count', '4000')) && tries < 400000; tries++) {
    const r = pick(rows)
    r.defs = r.defs.filter((d) => d !== r.src)
    const way = pick(Object.keys(WAYS))
    const other = WAYS[way](r)
    if (!other) continue
    out.push(line(r), line(other))
    how.push([way, ...(other.names ?? [])].join(' '))
  }
  writeFileSync(second, out.join('\n') + '\n')
  writeFileSync(`${second}.how`, how.join('\n') + '\n')
  console.log(`${how.length} 組`)
}

function compare() {
  const how = readFileSync(`${first}.how`, 'utf8').split('\n').filter(Boolean)
  const got = new Map(readFileSync(second, 'utf8').split('\n').filter(Boolean).map((l) => {
    const [k, kind, text, , src] = l.split('\t')
    return [Number(k), { kind, text, src }]
  }))
  let bad = 0
  how.forEach((h, k) => {
    const [way, old, now] = h.split(' ')
    const [a, b] = [got.get(2 * k), got.get(2 * k + 1)]
    if (!a || !b) return
    // 答えの文に書き写された式の、空白・括弧・名前の違いは数えない
    const plain = (s) => (now ? s.replaceAll(now, old) : s).replace(/\s|\\left|\\right|[()（）]/g, '')
    const parts = (x) => x.text.split(' ‖ ')
    const same = a.kind === b.kind && (a.kind !== 'ok' || parts(a).every((p, i) => (now ? plain(p.replaceAll(now, old)) === plain(p) || plain(p) === plain(parts(b)[i] ?? '') : plain(p) === plain(parts(b)[i] ?? ''))))
    if (same || (a.kind === 'err' && b.kind === 'err')) return
    bad++
    console.log(`${way}\t${a.kind} → ${b.kind}\n  ${a.src}\n  ${b.src}\n    ${a.text.slice(0, 260)}\n    ${b.text.slice(0, 260)}`)
  })
  console.log(`${how.length} 組のうち、答えが違うもの ${bad}`)
}

if (mode === 'make') make()
else if (mode === 'compare') compare()
else throw Error('使い方: props.mjs make|compare …（ファイルの頭）')
