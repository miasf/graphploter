// 打っている途中の行・大きい数の行・たくさんの行の中の行を作る（答えの表とサンプルの行が材料。種を決めた乱数）。流すのは core/examples/fuzz_rows.rs。
//
//   node --experimental-strip-types --no-warnings typed.mjs make <行.tsv> <出力.txt> [--seed 1] [--rows 200] [--kinds typed,drop,…] [--max 4000]
//   node typed.mjs report <出力.txt> <結果.tsv> [--ms 1000] [--show 60]
//
// 行.tsv は core/scripts/rows/tables.mjs の出力（隣の .want の LaTeX も読む）。<出力>.from に、行ごとの 種類・もとの行の番号・もとの行 を書く。
//   typed   1 文字（LaTeX は 1 命令）ずつ打つ途中の全部の形。画面が閉じる括弧は閉じる。計算エンジンの文の行は、閉じない形も
//   drop    1 か所消した行
//   join    2 行を途中でつないだ行
//   open    括弧の片方を消した行
//   large   数を 10^6・10^30・50 にした行（1 つだけと、全部）
//   zero    数を 0・負の数にした行
//   nested  右辺・全体を深く入れ子にした行
//   crowd   関係の無い行が 100 行ある一覧の中の 1 行（もとの行だけの行と 2 行 1 組で、答えを比べる）
//   twice   同じ行を 2 回（「⟲」でつなぐ。答えが変わるか）
// report は、落ち方・遅い行・途中の形（演算子で終わる・括弧が閉じていない）なのに真偽を言った行・一覧に入れると答えの変わる行を出す
import { readFileSync, writeFileSync } from 'node:fs'
import { verdict } from '../rows/compare.mjs'

const [mode, input, out, ...rest] = process.argv.slice(2)
const opt = (n, d) => (rest.includes(n) ? rest[rest.indexOf(n) + 1] : d)
const KINDS = ['typed', 'drop', 'join', 'open', 'large', 'zero', 'nested', 'crowd', 'twice']
const OPEN = '([{⦃⟨⟦'
const CLOSE = ')]}⦄⟩⟧'

/** 計算エンジンの文の字句 */
const words = (s) => s.match(/@?[A-Za-zα-ωΑ-Ωϕϵ]+|\d+(?:\.\d+)?|<=|>=|:=|->|\s+|./gu) ?? []
/** LaTeX の字句（\left( は 1 つ） */
const marks = (s) => s.match(/\\(?:left|right)\s*(?:\\[{}|a-zA-Z]+|.)|\\(?:begin|end)\{\w+\}|\\(?:operatorname|mathbb|mathrm|text)\{[^}]*\}|\\[a-zA-Z]+|\\.|\d|\s+|./gu) ?? []
/** 画面の入力欄は、開いた括弧・波括弧・環境を自分で閉じる */
function closed(tokens) {
  const ends = { '(': '\\right)', '[': '\\right]', '\\{': '\\right\\}', '|': '\\right|', '\\langle': '\\right\\rangle', '\\lfloor': '\\right\\rfloor' }
  const stack = []
  for (const t of tokens) {
    if (t === '{') stack.push('}')
    else if (t.startsWith('\\left') && !/^\\left[a-z]/.test(t)) stack.push(ends[t.slice(5).trim()] ?? '\\right.')
    else if (t.startsWith('\\begin')) stack.push(t.replace('begin', 'end'))
    else if (t === '}' || /^\\right(?![a-z])/.test(t) || t.startsWith('\\end')) stack.pop()
  }
  let s = tokens.join('')
  // 打ちかけの \frac{1}・x^ には、空の枠がある
  if (/(?:\^|_|\\sqrt|\\frac)$/.test(s)) s += '{}'
  if (/\\frac\{[^{}]*\}$/.test(s)) s += '{}'
  return s + stack.reverse().join('')
}
function shut(text) {
  const stack = []
  for (const c of text) {
    if (OPEN.includes(c)) stack.push(CLOSE[OPEN.indexOf(c)])
    else if (CLOSE.includes(c)) stack.pop()
  }
  return text + stack.reverse().join('')
}

async function make() {
  const { latexToSetText } = await import('../../../web/src/lib/latex.ts')
  let state = Number(opt('--seed', '1')) >>> 0
  /** mulberry32 */
  const random = () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = state
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  const pick = (l) => l[Math.floor(random() * l.length)]
  const read = (f) => readFileSync(f, 'utf8').split('\n').filter(Boolean).map((l) => l.split('\t'))
  const want = new Map(read(`${input}.want`).map(([key, , , source]) => [key, source]))
  // 表ごとに同じ数ずつ選ぶ（行の多い表に偏らないように）
  const tables = Map.groupBy(read(input).filter(([, how]) => how !== '読めない'), ([key]) => key.split('|')[0])
  const all = [...tables.values()]
  const choose = (n) => Array.from({ length: n }, (_, k) => pick(all[k % all.length]))
  const count = Number(opt('--rows', '200'))
  const max = Number(opt('--max', '100000'))
  const lines = []
  const seen = new Set()
  const add = (kind, k, origin, text) => {
    const t = text.replace(/[\r\n\t]/g, ' ')
    if (!t.trim() || (kind !== 'crowd' && seen.has(t))) return
    seen.add(t)
    lines.push([kind, k, origin, t])
  }
  const number = /(?<![\p{L}_\d.])\d+(?![\d.])/gu
  // 式の中の書き方と、スライダーの値の書き方
  const SLOTS = { large: [['10^(6)', '1000000'], ['10^(30)', '1e30'], ['50', '50']], zero: [['0', '0'], ['(-1)', '-1'], ['(-3)', '-3']] }
  const unrelated = Array.from({ length: 100 }, (_, k) => [`ξ_{${k + 1}}=${k + 2}`, `η_{${k + 1}}(x)=x^2+${k}`, `⦃${k},${k + 1}⦄⊆⦃${k},${k + 1},${k + 2}⦄`, `${k}+1=${k + 1}`, `ζ_{${k + 1}}=(${k},1)`][k % 5])
  for (const kind of opt('--kinds', KINDS.join(',')).split(',')) {
    if (!KINDS.includes(kind)) throw Error(`知らない種類: ${kind}`)
    const before = lines.length
    const rows = choose(count)
    for (const [k, [key, , text]] of rows.entries()) {
      if (lines.length - before >= max) break
      const split = text.split(' ; ')
      const row = split.at(-1)
      const over = split.slice(0, -1)
      const put = (r) => add(kind, k, text, [...over, r].join(' ; '))
      const source = want.get(key)?.split(';;').at(-1) ?? ''
      if (kind === 'typed' && source.includes('\\')) {
        const t = marks(source)
        for (let n = 1; n < t.length; n++) {
          try {
            put(latexToSetText(closed(t.slice(0, n))).replace(/\s+/g, ' ').trim())
          } catch {
            // 画面の変換が断る形は、計算エンジンに届かない
          }
        }
      } else if (kind === 'typed') {
        const t = [...row]
        for (let n = 1; n < t.length; n++) for (const s of [t.slice(0, n).join(''), shut(t.slice(0, n).join(''))]) put(s)
      } else if (kind === 'drop') {
        const t = words(row)
        for (let n = 0; n < 4; n++) put(t.toSpliced(Math.floor(random() * t.length), 1).join(''))
      } else if (kind === 'join') {
        const [a, b] = [words(row), words(pick(rows)[2].split(' ; ').at(-1))]
        for (let n = 0; n < 4; n++) put(a.slice(0, 1 + Math.floor(random() * a.length)).join('') + b.slice(Math.floor(random() * b.length)).join(''))
      } else if (kind === 'open') {
        const t = words(row)
        const at = t.flatMap((x, n) => ((OPEN + CLOSE).includes(x) ? [n] : []))
        for (let n = 0; n < 4 && at.length; n++) put(t.toSpliced(pick(at), 1).join(''))
      } else if (kind === 'large' || kind === 'zero') {
        for (const [written, plain] of SLOTS[kind]) {
          const places = split.flatMap((r, n) => (r.startsWith('$') ? [[n, -1]] : [...r.matchAll(number)].map((m) => [n, m.index])))
          if (!places.length) continue
          const [n, at] = pick(places)
          const swap = (r, keep) => (r.startsWith('$') ? r.replace(/=.*$/, `=${plain}`) : r.replace(number, (m, p) => (keep(p) ? m : written)))
          add(kind, k, text, split.map((r, j) => (j === n ? swap(r, (p) => p !== at) : r)).join(' ; '))
          add(kind, k, text, split.map((r) => swap(r, () => false)).join(' ; '))
        }
      } else if (kind === 'nested') {
        const deep = pick([20, 60, 200, 900])
        const eq = row.indexOf('=')
        const [l, r] = eq > 0 ? [row.slice(0, eq + 1), row.slice(eq + 1)] : ['', row]
        const [a, b] = pick([['(', ')'], ['sin(', ')'], ['sqrt(', ')'], ['(1+', ')'], ['abs(', ')'], ['((1)/(1+', '))'], ['(-', ')'], ['⦃', '⦄'], ['@sum(k,1,3) (', ')'], ['@int(t,0,1) (', ')']])
        put(l + a.repeat(deep) + r + b.repeat(deep))
        put('¬('.repeat(deep) + row + ')'.repeat(deep))
        put(Array(deep).fill(`(${row})`).join(pick(['∧', '∨', '⇒'])))
      } else if (kind === 'crowd') {
        add(kind, k, text, text)
        add(kind, k, text, [...unrelated, text].join(' ; '))
      } else if (kind === 'twice') add(kind, k, text, `${text}⟲${text}`)
    }
    console.log(`${kind}: ${lines.length - before} 行`)
  }
  writeFileSync(out, lines.map((l) => l[3]).join('\n') + '\n')
  writeFileSync(`${out}.from`, lines.map((l) => l.slice(0, 3).join('\t')).join('\n') + '\n')
}

/** 途中の形か: 演算子・カンマで終わる、括弧の数が合わない、中身の無い括弧がある */
function unfinished(text) {
  const row = text.split(' ; ').at(-1).trim()
  let depth = 0
  for (const c of row) {
    if (OPEN.includes(c)) depth++
    // 半開区間 [a,b) は、種類の違う括弧の組。数だけを見る
    if (CLOSE.includes(c) && --depth < 0) break
  }
  return depth !== 0 || /(?:[-+*/^_=<>≤≥≠≈≡∈∉⊆⊂∪∩∖×∧∨⇒⇔¬,;:∣→↦∘·]|\(\)|\[\]|⦃⦄|\{\})[)\]}⦄]*$/u.test(row)
}

function report() {
  const from = readFileSync(`${input}.from`, 'utf8').split('\n').map((l) => l.split('\t'))
  const slow = Number(opt('--ms', '1000'))
  const got = readFileSync(out, 'utf8').split('\n').filter(Boolean).map((l) => {
    const [n, end, said, ms, ...t] = l.split('\t')
    // 誤りの行は欄が 1 つ多いことがあるので、行は終わりから取る
    return { n: Number(n), end, said, ms: Number(ms), text: t.join(' '), kind: from[Number(n)][0], group: from[Number(n)][1] }
  })
  const say = (title, list, show = (r) => `  ${r.end}\t${r.ms} ms\t${r.said.slice(0, 110)}\t${r.text.slice(0, 260)}`) => {
    console.log(`\n== ${title}: ${list.length}`)
    for (const r of list.slice(0, Number(opt('--show', '60')))) console.log(`${r.kind}${show(r)}`)
  }
  const judge = (r) => verdict({ end: r.end === 'ok' ? '答えた' : r.end, kind: r.said.split(' ‖ ')[0] })
  const bad = got.filter((r) => !['ok', 'err'].includes(r.end))
  for (const k of KINDS) {
    const of = got.filter((r) => r.kind === k)
    if (of.length) console.log(`${k}\t${of.length} 行\t落ちた ${of.filter((r) => /panic|stack|memory|died|trap|range/.test(r.end)).length}\t終わらない ${of.filter((r) => r.end.endsWith('time')).length}\t${slow} ms を超える ${of.filter((r) => r.ms > slow).length}`)
  }
  say('落ちた・終わらない・変わった', bad.sort((a, b) => a.end.localeCompare(b.end) || a.said.localeCompare(b.said)))
  say(`${slow} ms を超える`, got.filter((r) => r.ms > slow && !bad.includes(r)).sort((a, b) => b.ms - a.ms))
  say('途中の形なのに真偽を言った', got.filter((r) => ['typed', 'drop', 'join', 'open'].includes(r.kind) && ['真', '偽'].includes(judge(r)) && unfinished(r.text)))
  const pairs = Map.groupBy(got.filter((r) => r.kind === 'crowd'), (r) => r.group)
  const moved = [...pairs.values()].flatMap((p) => {
    const [a, b] = p.sort((x, y) => x.n - y.n)
    return b && (judge(a) !== judge(b) || a.end !== b.end) ? [{ ...a, other: b }] : []
  })
  say('100 行の一覧に入れると答えの変わる行', moved, (r) => `  ${judge(r)} → ${judge(r.other)}\t${r.said.slice(0, 120)}\t→ ${r.other.said.slice(0, 120)}\t${r.text.slice(0, 200)}`)
}

if (mode === 'make') await make()
else if (mode === 'report') report()
else throw Error('使い方: typed.mjs make <行.tsv> <出力.txt> | typed.mjs report <出力.txt> <結果.tsv>')
