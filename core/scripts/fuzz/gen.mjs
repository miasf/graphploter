// でたらめな行を作る（種を決めた乱数。同じ種・同じサンプルなら同じ行）。流すのは core/examples/fuzz_rows.rs。
//
//   node gen.mjs <行の表.tsv> <出力.txt> [--seed 1] [--count 50000] [--kinds mix,break,bracket,args,wild,slider,back]
//
// 行の表は web/scripts/sample-rows.mjs --all --tests の出力（サンプルとテストの行の、計算エンジンの文）。README の $…$ の行も足す。
//   mix     正しい行の部品を、別の行の部品と取り替える・つなぐ・命令の中に入れる
//   break   正しい行の字と記号を消す・重ねる・入れ替える・途中で切る
//   bracket 正しい行の、括弧の組の種類を変える・片側だけ変える・中身を記号 1 字にする（字の切り出しが記号の途中で切れないか）
//   args    正しい行の、命令・関数の引数を 1 つ抜く・重ねる・入れ替える・全部抜く（引数の数を確かめずに使っていないか）
//   wild    とても大きい数・小さい数・0・負・∞、深い入れ子、長い名前・長い一覧、同じ名前の重なり、めぐり合う定義
//   slider  スライダーを、範囲の端・0・負・とても大きい値にする
//   back    スライダーを動かして戻す（「⟲」でつなぐ。始めと終わりの答えと図が同じか。fuzz_rows の --fixed で流す）
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { latexToSetText } from '../../../web/src/lib/latex.ts'

const args = process.argv.slice(2)
const opt = (n, d) => (args.includes(n) ? args[args.indexOf(n) + 1] : d)
const [table, out] = args
if (!table || !out || table.startsWith('--')) throw Error('使い方: gen.mjs <行の表.tsv> <出力.txt> [--seed 1] [--count 50000] [--kinds …]')

let state = Number(opt('--seed', '1')) >>> 0
/** mulberry32 */
const random = () => {
  state = (state + 0x6d2b79f5) >>> 0
  let t = state
  t = Math.imul(t ^ (t >>> 15), t | 1)
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const upto = (n) => Math.floor(random() * n)
const pick = (list) => list[upto(list.length)]
const chance = (p) => random() < p

// ---- もとの行 ----
const SEP = '␞'
const rows = readFileSync(table, 'utf8').split('\n').filter(Boolean).map((l) => {
  const [, , , , params, defs, src] = l.split('\t')
  const sliders = params.split(SEP).filter(Boolean).map((p) => p.split('=')).filter((p) => p.length === 2 && Number.isFinite(Number(p[1])))
  return { sliders: sliders.map(([n, v]) => [n.replace(/[_{}]/g, ''), Number(v)]), defs: defs.split(SEP).filter(Boolean), src }
})
const here = dirname(fileURLToPath(import.meta.url))
let unread = 0
for (const m of readFileSync(join(here, '../../../README.md'), 'utf8').matchAll(/\$([^$\n]{3,200})\$/g)) {
  try {
    const src = latexToSetText(m[1]).replace(/\s+/g, ' ').trim()
    if (src) rows.push({ sliders: [], defs: [], src })
  } catch (e) {
    // 読めない式の誤りは Error と LatexError。ほかの誤りは画面の変換の不具合
    if (!['Error', 'LatexError'].includes(e.constructor.name)) console.error(`変換が落ちた: ${e.constructor.name} ${e.message}: ${m[1]}`)
    unread++
  }
}

// ---- 部品 ----
const OPEN = '([{⦃⟨'
const CLOSE = ')]}⦄⟩'
/** 行を字句に切る（数・名前・@命令・記号 1 つ） */
const tokens = (s) => s.match(/@?[A-Za-zα-ωΑ-Ωϕϵ]+|\d+(?:\.\d+)?|<=|>=|:=|->|\s+|./gu) ?? []
/** 括弧の組 1 つ分の部品（中身のある、字句 60 個まで） */
function pieces(s) {
  const t = tokens(s)
  const found = []
  const stack = []
  t.forEach((x, k) => {
    if (OPEN.includes(x)) stack.push(k)
    else if (CLOSE.includes(x) && stack.length) {
      const from = stack.pop()
      if (k - from > 1 && k - from < 60) found.push([from, k])
    }
  })
  return { t, found }
}
const small = rows.filter((r) => r.src.length < 400)
const parts = []
for (const r of small) {
  const { t, found } = pieces(r.src)
  for (const [a, b] of found) parts.push(t.slice(a, b + 1).join(''))
  const eq = r.src.indexOf('=')
  if (eq > 0 && r.src.length < 120) parts.push(`(${r.src.slice(eq + 1)})`)
  if (r.src.length < 60) parts.push(r.src)
}
const uniq = [...new Set(parts)]
const heads = [...new Set(rows.flatMap((r) => r.src.match(/(?:@[a-z_A-Z]+|\{[a-z_A-Z]+\}|\b[a-z]{2,})(?= ?\()/g) ?? []))]
const JOIN = ['+', '-', '*', '/', '^', ' cross ', '=', '<', '<=', '≠', '≈', '∈', '⊆', '∪', '∩', '∖', '×', '∧', '∨', '⇒', '⇔', '∘', '⊗', '|', ',', ';', '∼', '∣', '→', '↦', '⊕', '/', '·']
const NUMS = ['0', '-1', '1', '2', '1e308', '1e-308', '10^(100)', '(-10^(100))', '10^(10^(10))', '99999999999999999999999999', '4294967296', '2147483648', '-2147483649', '9007199254740993', '18446744073709551616', '-9223372036854775808', '0.0000000000000000000001', '∞', '-∞', '(1/0)', '(0/0)', '0.1', '1000', '100000', '1000000000', 'i', 'pi', 'e', '-0', '1.5', '(-1/3)', '999983', '1000000007']
const FRAMES = [
  (a, b) => `@sum(k,0,${b}) ${a}`, (a, b) => `@prod(k,1,${b}) ${a}`, (a, b) => `@int(x,0,${b})(${a})`, (a) => `@int(x,-∞,∞)(${a})`, (a, b) => `@lim(x,${b}) ${a}`,
  (a, b) => `⦃x∣x∈${a}, ${b}⦄`, (a, b) => `⦃${a}∣x∈${b}⦄`, (a) => `det(${a})`, (a) => `(${a})^(-1)`, (a) => `f(x)=${a}`, (a) => `A=${a}`, (a, b) => `${a}^(${b})`,
  (a) => `(d)/(dx)(${a})`, (a, b) => `@cases(${a}, x>0; ${b})`, (a, b) => `@forall(x,ℝ,${a}<${b})`, (a, b) => `@exists(x,${a},${b})`, (a, b) => `[[${a},${b}],[${b},${a}]]`, (a) => `abs(${a})`,
  (a) => `sqrt(${a})`, (a) => `y'=${a}`, (a) => `y''+y=${a}`, (a, b) => `(${a},${b},t)`, (a, b) => `P(${a}<${b})`, (a) => `X∼${a}`, (a, b) => `${a}/⟨${b}⟩`, (a) => `(${a})!`,
  (a, b) => `d(${a})∧d(${b})`, (a, b) => `a_(n+1)=${a}, a_0=${b}`, (a) => `x↦${a}`, (a, b) => `${a}≡${b} (mod 7)`, (a, b) => `nCr(${a},${b})`, (a) => `floor(${a})`, (a) => `(${a}>0)`,
]

/** もとの行 1 つ分の、ほかの行とスライダー（長すぎる一式は、見る行だけにする） */
const context = (r) => (r.defs.length > 12 || r.defs.join('').length > 1500 ? [] : r.defs.filter((d) => d !== r.src))
const line = (sliders, defs, src) => [...sliders.map(([n, v]) => `$${n}=${v}`), ...defs, src].map((s) => String(s).replace(/ ; /g, ';').replace(/[\r\n\t⟲]/g, ' ')).join(' ; ')

function swapped(src, other) {
  const { t, found } = pieces(src)
  if (!found.length) return `${src}${pick(JOIN)}${other}`
  const [a, b] = pick(found)
  return [...t.slice(0, a), other, ...t.slice(b + 1)].join('')
}
function mixed(src) {
  const other = pick(uniq)
  switch (upto(7)) {
    case 0: return pick(FRAMES)(pick(uniq), other)
    case 1: return `${src}${pick(JOIN)}${other}`
    case 2: return `${pick(heads)}(${src.includes('=') && chance(0.7) ? src.slice(src.indexOf('=') + 1) : src})`
    case 3: return pick(FRAMES)(src, other)
    case 4: return `${pick(heads)}(${other},${pick(uniq)})`
    default: return swapped(src, other)
  }
}
function broken(src) {
  const t = tokens(src)
  for (let n = 1 + upto(3); n > 0; n--) {
    const at = upto(t.length || 1)
    switch (upto(7)) {
      case 0: t.splice(at, 1); break
      case 1: t.splice(at, 1 + upto(6)); break
      case 2: t.splice(at, 0, t[at] ?? '('); break
      case 3: { const b = upto(t.length || 1); [t[at], t[b]] = [t[b], t[at]]; break }
      case 4: t.length = at; break
      case 5: t.splice(at, 0, pick(['(', ')', '[', ']', '⦃', '⦄', '{', '}', ',', ';', '^', '_', '=', '|', '∣', '-', '/', '@', "'", '"', '\\', '…', '&', '%', '#', '￿', '́', '🙂', '⟨', '⟩', '.'])); break
      default: t[at] = pick(tokens(pick(rows).src))
    }
  }
  const s = t.map((x) => x ?? '').join('')
  return s || '('
}
const PAIRS = ['()', '[]', '⦃⦄', '⟨⟩', '{}', '⟦⟧']
const SIGNS = ['∀', '∅', 'ℝ', 'π', '∞', '⦃', '⦄', '', ' ', '−', '∁A', '⟦1⟧', '²', 'é', '∈', '∣', '⊥']
function bracketed(src) {
  const { t, found } = pieces(src)
  if (!found.length) return broken(src)
  for (let n = 1 + upto(2); n > 0; n--) {
    const [a, b] = pick(found)
    const [open, close] = pick(PAIRS)
    switch (upto(6)) {
      case 0: t[a] = open; break
      case 1: t[b] = close; break
      case 2: t.fill('', a + 1, b); t[a + 1] = pick(SIGNS); break
      case 3: t[a + 1] = pick(SIGNS) + t[a + 1]; break
      default: [t[a], t[b]] = [open, close]
    }
  }
  return t.join('')
}
/** いちばん外の「,」「;」で分けた引数 1 つを、抜く・重ねる・入れ替える */
function rearranged(src) {
  const { t, found } = pieces(src)
  const calls = found.filter(([a]) => a > 0 && /[A-Za-z}_^]$/.test(t[a - 1]) && '([{⟦'.includes(t[a]))
  if (!calls.length) return mixed(src)
  const [a, b] = pick(calls)
  const items = [[]]
  const marks = []
  let depth = 0
  for (const x of t.slice(a + 1, b)) {
    if (OPEN.includes(x)) depth++
    if (CLOSE.includes(x)) depth--
    if (depth === 0 && (x === ',' || x === ';')) { marks.push(x); items.push([]) } else items.at(-1).push(x)
  }
  const texts = items.map((i) => i.join(''))
  const at = upto(texts.length)
  switch (upto(6)) {
    case 0: case 1: texts.splice(at, 1); marks.splice(Math.max(0, at - 1), 1); break
    case 2: texts.splice(at, 0, texts[at]); marks.splice(at, 0, pick([',', ';'])); break
    case 3: { const c = upto(texts.length); [texts[at], texts[c]] = [texts[c], texts[at]]; break }
    case 4: if (marks.length) marks[upto(marks.length)] = pick([',', ';']); else texts[0] = ''; break
    default: texts.length = 0
  }
  return [...t.slice(0, a + 1), texts.map((x, k) => (k ? marks[k - 1] ?? ',' : '') + x).join(''), ...t.slice(b)].join('')
}
const nest = (n, a, b, x) => a.repeat(n) + x + b.repeat(n)
function wild(src) {
  const deep = pick([30, 100, 300, 1000, 3000, 20000])
  const x = src.length < 120 ? src : 'x'
  switch (upto(20)) {
    case 0: return [[], nest(deep, '(', ')', x)]
    case 1: return [[], `y=${nest(deep, pick(['sin(', 'sqrt(', 'abs(', '-(', '1/(1+', 'floor(', '2^('])  , ')', 'x')}`]
    case 2: return [[], nest(deep, '⦃', '⦄', '1')]
    case 3: return [[], `x${'^2'.repeat(deep)}`]
    case 4: return [[], `y=${Array(deep).fill(pick(['x', '1', 'sin(x)', '2x'])).join(pick(['+', '*', '-', '/', '^']))}`]
    case 5: return [[], Array(deep).fill(pick(['x>0', 'y<x', '¬(x<y)'])).join(pick(['∧', '∨', '⇒', '⇔']))]
    case 6: { const n = 'a'.repeat(deep); return [[`${n}=2`], `y=${n} x`] }
    case 7: return [[`a_(${'b'.repeat(deep)})=1`], x]
    case 8: return [[`f(x)=g(x)+1`, `g(x)=${pick(['f(x)', 'h(x)', 'f(f(x))'])}`, 'h(x)=f(x-1)'], `y=f(x)`]
    case 9: return [['A=B∪⦃1⦄', 'B=A'], pick(['A', '1∈A', 'A=B'])]
    case 10: return [['a=b', 'b=c', 'c=a'], pick(['a', 'y=a x', 'a+b=c'])]
    case 11: { const d = pick(rows).defs; return [[...d.slice(0, 5), ...d.slice(0, 5)], x] }
    case 12: { const r = pick(small); return [[src, r.src, src, ...r.defs.slice(0, 4)], r.src] }
    case 13: return [[], `(${Array(deep).fill('1').join(',')})`]
    case 14: return [[], `⦃${Array.from({ length: deep }, (_, k) => k).join(',')}⦄`]
    case 15: return [[], `f${"'".repeat(Math.min(deep, 300))}(x)`]
    case 16: return [[`f(x)=${pick(['f(x-1)+f(x-2)', 'f(f(x-1))', 'x f(x-1)', 'f(x/2)+1', 'f(x+1)'])}`, 'f(0)=1', 'f(1)=1'], pick(['f(5)', `f(${pick(NUMS)})`, 'y=f(x)', '@sum(n,0,10) f(n)'])]
    default: {
      // 数を極端な値に
      const t = tokens(src).map((q) => (/^\d/.test(q) && chance(0.5) ? pick(NUMS) : q))
      return [[], t.join('')]
    }
  }
}
const EDGE = [0, -1, 1, 0.5, -0.5, 1e-9, -1e-9, 1e-300, 1e9, -1e9, 1e100, 1e308, -1e308, 100, 10, -10, 3.7, 1000, 2147483648, 1e16]

const kinds = opt('--kinds', 'mix,mix,mix,break,break,bracket,args,wild,slider').split(',')
const count = Number(opt('--count', '50000'))
const withSliders = rows.filter((r) => r.sliders.length && r.defs.length <= 25 && r.defs.join('').length < 4000)
const lines = []
while (lines.length < count) {
  const kind = kinds[lines.length % kinds.length]
  const r = pick(rows)
  if (kind === 'mix') {
    lines.push(line(r.sliders, context(r), mixed(r.src)))
  } else if (kind === 'break') {
    const defs = context(r)
    // ときどき、見る行でなく定義の行を壊す
    if (defs.length && chance(0.3)) defs[upto(defs.length)] = broken(pick(defs))
    lines.push(line(r.sliders, defs, chance(0.8) ? broken(r.src) : r.src))
  } else if (kind === 'bracket' || kind === 'args') {
    const how = kind === 'args' ? rearranged : bracketed
    const defs = context(r)
    if (defs.length && chance(0.3)) defs[upto(defs.length)] = how(pick(defs))
    lines.push(line(r.sliders, defs, how(r.src)))
  } else if (kind === 'wild') {
    const [defs, src] = wild(r.src)
    lines.push(line(r.sliders, [...(chance(0.5) ? context(r) : []), ...defs], src))
  } else if (kind === 'slider') {
    const s = pick(withSliders)
    lines.push(line(s.sliders.map(([n, v]) => [n, chance(0.6) ? pick(EDGE) : v]), s.defs, s.src))
  } else if (kind === 'back') {
    const s = pick(withSliders)
    const moved = s.sliders.map(([n, v]) => [n, chance(0.7) ? pick([v + 1, v - 1, v * 1.1, -v, 0, 1, v + 0.01]) : v])
    const [a, b] = [line(s.sliders, s.defs, s.src), line(moved, s.defs, s.src)]
    lines.push(`${a}⟲${b}⟲${a}`)
  } else throw Error(`知らない種類: ${kind}`)
}
writeFileSync(out, lines.join('\n') + '\n')
console.log(`もとの行 ${rows.length}（README で変換できない式 ${unread}）・部品 ${uniq.length}・作った行 ${lines.length}`)
