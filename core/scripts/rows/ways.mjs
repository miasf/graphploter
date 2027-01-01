// 答えの表の行を、意味を変えない書き換え（と、意味が反対になる書き換え）にかけて、前後の真偽を比べる（core/scripts/rows/README.md）。
//
//   node core/scripts/rows/ways.mjs [--only 表の名前の正規表現] [--part 1/10] [--ways 名前,名前] [--jobs 4] [--secs 5] [--bin 実行ファイル] [--out 置き場]
//
// 計算エンジンに渡る文（tables.mjs の変換の後）を書き換えるので、画面の変換は通らない。元の答えが「真」か「偽」の行だけを書き換える。
// 出力: 置き場の ways.md（食い違いを、真偽が逆・反対の主張も真・片方だけ決められない・片方だけ誤り の順に）と、対の全部 ways.tsv
import { execFileSync, spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parse, verdict } from './compare.mjs'

/** 関数の名前（1 文字ずつの積と読まない英字の並び） */
const WORDS = new Set(
  ('abs sin cos tan sec csc cot sqrt ln log exp mod gcd lcm max min surd conj Re Im Arg Log arg floor ceil sign nCr nPr theta mu pi sigma phi nu rho gamma tau psi zeta omega chi xi eta kappa epsilon alpha beta delta lambda iota ' +
    'Gamma Beta Exp Po Ber jacobiSN jacobiCN jacobiDN sinh cosh tanh sech csch coth arctan arcsin arccos atan asin acos arsinh arcosh artanh erf erfc polylog ellipticK ellipticE stirling isprime legendreSymbol moebius totient dirac ' +
    'GL SL SO SU Sp Aut Gal Hom End Ker Var Cov').split(' '),
)
/** 決まった意味を持ちうる 1 文字。新しい名前にも使わない */
const FIXED = new Set([...'eidDEjkPCNOoITJHLUVRSGKBW'])
/** 入れ替えてよい仲間（同じ慣用の文字どうし） */
const KINS = ['abcpq', 'xyuvst', 'nmpq', 'ABQ', 'fgh', 'XYZ', 'zw', 'rs']

/** 文の中の 1 文字の名前の場所。{…}・@名前・関数の名前の中は数えない */
function letters(text) {
  const out = []
  const re = /\{[^{}]*\}|@[a-z]+|[a-zA-Z]+/g
  for (let m; (m = re.exec(text)); ) {
    if (!/^[a-zA-Z]/.test(m[0]) || WORDS.has(m[0])) continue
    for (let k = 0; k < m[0].length; k++) out.push([m.index + k, m[0][k]])
  }
  return out
}

const rename = (text, from, to) => {
  const at = new Set(letters(text).filter(([, c]) => c === from).map(([k]) => k))
  return [...Array(text.length).keys()].map((k) => (at.has(k) ? to : text[k])).join('')
}

const OPEN = '([⦃⟦⌊⌈'
const CLOSE = ')]⦄⟧⌋⌉'
/** かっこの外にある所を、場所と文字で */
function* outside(text) {
  let d = 0
  for (let k = 0; k < text.length; k++) {
    if (CLOSE.includes(text[k])) d--
    if (d === 0 && !OPEN.includes(text[k])) yield [k, text[k]]
    if (OPEN.includes(text[k])) d++
  }
}
const closing = (text, at) => {
  for (let k = at, d = 0; k < text.length; k++) {
    if (OPEN.includes(text[k])) d++
    if (CLOSE.includes(text[k]) && --d === 0) return k
  }
  return -1
}

/** 行の終わりの主張: 前置き（∀ や「仮定 ⇒」）・左・関係・右。1 つの関係でなければ null */
export function claim(row) {
  let head = 0
  for (let m; (m = /^\s*@(forall|exists)\(/.exec(row.slice(head))); ) {
    const end = closing(row, head + m[0].length - 1)
    if (end < 0) return null
    head = end + 1
  }
  const start = [...outside(row.slice(head))].filter(([, c]) => c === '⇒').pop()
  if (start) {
    head += start[0] + 1
    // 仮定の後ろにもう 1 つの ∀・∃
    if (/^\s*@(forall|exists)\(/.test(row.slice(head))) {
      const rest = claim(row.slice(head))
      return rest && { ...rest, head: row.slice(0, head) + rest.head }
    }
  }
  const body = row.slice(head)
  const marks = [...outside(body)]
  if (/@unique/.test(body) || marks.some(([, c]) => '⇔∧∨⇒:,∣≡∼→↦∈⊂⊆¬≈⊥∥∀∃;'.includes(c)) || /[ぁ-んァ-ヶ一-龠]| mod |@converges|@asymp|@tends|@arrow/.test(body)) return null
  const rel = []
  for (const [k, c] of marks) {
    if (c === '=' && !'<>'.includes(body[k - 1])) rel.push([k, '='])
    if (c === '≠') rel.push([k, '≠'])
    if (c === '<' || c === '>') rel.push([k, body[k + 1] === '=' ? `${c}=` : c])
  }
  if (rel.length !== 1) return null
  const [[k, op]] = rel
  const [left, right] = [body.slice(0, k).trim(), body.slice(k + op.length).trim()]
  return left && right ? { head: row.slice(0, head), left, op, right } : null
}

const FLIP = { '=': '=', '≠': '≠', '<': '>', '>': '<', '<=': '>=', '>=': '<=' }
const AGAINST = { '=': '≠', '≠': '=', '<': '>=', '>': '<=', '<=': '>', '>=': '<' }
/** 数でない側（集合・行列・空間・数列・大きさの記号）。移項や 1 を足す書き換えをしない */
const NOT_NUMBER = /⇒|[⦃⟦⟧∅ℝℂℤℕℚ∪∩∖×⊗⊕⋅△∞]|[O]_?\(|@(span|ker|im|cl|interior|gen|matrixof|grad|rot|unif|class|bigcup|bigcap|sumset\(.*⦃|supof)|\{(Theta|ord|dom|invertible|polys|diag|adj|id|Gal|Hom|argmin|argmax|scalars|Omega|omega|wp)\}|O\(|o\(|\^\(T\)|\^\(-1\)|\bI\b/
const glue = (c, body) => `${c.head}${c.head && !/\s$/.test(c.head) ? ' ' : ''}${body}`.trim()

/** 和の項（+ だけでつながる 2 つ以上）。- や総和の記号があれば null */
function terms(t) {
  if (/^[-−]|@|[±∓…]|[oO]\(/.test(t)) return null
  const cuts = [...outside(t)].filter(([k, c]) => (c === '+' || c === '-') && k > 0)
  if (!cuts.length || cuts.some(([, c]) => c === '-')) return null
  const at = [-1, ...cuts.map(([k]) => k), t.length]
  return at.slice(1).map((e, k) => t.slice(at[k] + 1, e).trim())
}

/** 積の因数（数・1 文字・かっこの組と、その累乗だけでできた項）。自作の関数 f(x) と行列の大文字があれば null */
function factors(t, calls) {
  const out = []
  let s = t.trim()
  while (s) {
    let n
    if (s[0] === '(') {
      n = closing(s, 0) + 1
      if (s.slice(0, n).match(/[,⦃⟦]/)) return null
    } else n = /^(\d+(\.\d+)?|\{(alpha|beta|gamma|delta|lambda)\}|[a-z](?![a-zA-Z_']))/.exec(s)?.[0].length ?? 0
    if (!n) {
      const run = /^[a-z]+/.exec(s)?.[0]
      if (!run || WORDS.has(run)) return null
      n = 1
    }
    if (calls.has(s.slice(0, n)) || "'_!".includes(s[n])) return null
    if (s[n] === '^') {
      if (s[n + 1] !== '(') return null
      n = closing(s, n + 1) + 1
    }
    out.push(s.slice(0, n))
    s = s.slice(n).trim()
  }
  return out.length > 1 && !out.some((f) => /^\(T\)|^e$/.test(f)) ? out : null
}

const UNUSED = ['h', 'g', 'q', 'u', 'b', 'c', 'v']

/** 意味を変えない書き換え。組 { rows, how } を受け、[名前, 新しい行の列] を返す */
export function same(rows) {
  const out = []
  const last = rows.at(-1)
  const above = rows.slice(0, -1)
  const put = (name, row) => row !== last && out.push([name, [...above, row]])
  const all = rows.join(' ; ')
  const used = new Set(letters(all).map(([, c]) => c))
  const calls = new Set([...all.matchAll(/([a-zA-Z])(?:_\([^()]*\))?'*\((?=[^()]*\))/g)].filter((m) => 'fghFGHuvwyP'.includes(m[1]) || new RegExp(`${m[1]}\\([a-z]\\)`).test(all) || new RegExp(`(^| ; )${m[1]}\\([^()]*\\)=`).test(all)).map((m) => m[1]))
  const c = claim(last)
  if (c) {
    // f=O(g) は、右から左へは読めない
    if (!/[oO]\(|\{(Theta|Omega|omega)\} *\(/.test(c.right)) put(c.op === '=' || c.op === '≠' ? '両辺の入れ替え' : '不等号の向き', glue(c, `${c.right}${FLIP[c.op]}${c.left}`))
    put('かっこの追加', glue(c, `(${c.left})${c.op}(${c.right})`))
    if (!NOT_NUMBER.test(c.left + c.right) && !/^\(.*,.*\)$/.test(c.left + c.right)) put('移項', glue(c, `(${c.left})-(${c.right})${c.op}0`))
    for (const side of ['left', 'right']) {
      const sum = terms(c[side])
      if (sum) put('項の順番', glue(c, side === 'left' ? `${sum.reverse().join('+')}${c.op}${c.right}` : `${c.left}${c.op}${sum.reverse().join('+')}`))
      const product = !/\(\d+( \d+)+\)/.test(c[side]) && !/\^\(T\)|[∧]|vec_H|∈ *G\b|[⊗∘]|\^\(-1\)\(|[A-Zd]/.test(all) && factors(c[side], calls)
      if (product) put('因数の順番', glue(c, side === 'left' ? `${product.reverse().join('*')}${c.op}${c.right}` : `${c.left}${c.op}${product.reverse().join('*')}`))
    }
  }
  const slash = last.replace(/\(\(([a-z\d]|\d+)\)\/\(([a-z\d]|\d+)\)\)/g, '($1/$2)')
  put('分数と /', slash)
  // 束縛変数
  const bound = [...last.matchAll(/@(?:forall|exists|unique|int|sum|prod|lim|res|max|min)\(([a-zA-Z])(?=[,∈)])/g)].map((m) => m[1])
  const inAbove = new Set(letters(above.join(' ; ')).map(([, x]) => x))
  const fresh = (x, kin) => [...kin].find((y) => y !== x && !used.has(y) && !FIXED.has(y))
  const kinOf = (x) => KINS.filter((k) => k.includes(x)).join('')
  const seen = new Set()
  for (const x of bound) {
    if (seen.has(x) || FIXED.has(x) || inAbove.has(x)) continue
    seen.add(x)
    const y = fresh(x, kinOf(x))
    if (y) put('束縛変数の名前', rename(last, x, y))
    if (seen.size > 1) break
  }
  // 自由な文字（全部の行で一緒に）。座標の名前 x,y,z,t,r・決まった読みのある大文字は変えない
  let free = 0
  for (const x of used) {
    if (!'fgh'.includes(x) && calls.has(x)) continue
    // 計量の g・圧力の p（テンソルの行）
    if ('pq'.includes(x) && /\bH\b/.test(all)) continue
    if ('fghp'.includes(x) && /[RG]_\(|\b(mu|nu)\b|@bdiff|@backdiff/.test(all)) continue
    if (x === 'c' && /\^\(c\)/.test(all)) continue
    if (bound.includes(x) || FIXED.has(x) || 'xyztrwuvsnXYZ'.includes(x) || free > 1) continue
    const y = fresh(x, kinOf(x))
    // 行で決めていない F_n・C_n・p(n) は、決まった意味の数
    const decided = new RegExp(`(^| ; )\\$?${x}[^ ]*=`).test(all)
    if (new RegExp(`\\{(?:[^}]*_[^}]*)?${x}(?:_[^}]*)?\\}|\\{${x}\\}|@(?:prod|sum)set\\(${x}|⦃[^∣⦄]*\\b${x}\\b[^∣⦄]*⦄=`).test(all)) continue
    if (!y || ('FABpfq'.includes(x) && !decided && new RegExp(`${x}(_\\(|\\([a-z0-9]*n)`).test(all))) continue
    free++
    out.push(['自由な文字の名前', rows.map((r) => rename(r, x, y))])
  }
  // 前提の順番。1 つ前の行を使う定義（a=…; b=a+1）も、一覧の中の順番には意味が無い
  if (above.length > 1) out.push(['前提の順番', [...above].reverse().concat(last)])
  const spare = UNUSED.find((x) => !used.has(x))
  if (spare) {
    out.push(['関係の無い定義', [`${spare}(x)=x^(2)+3x`, ...rows]])
    out.push(['関係の無いスライダー', [`$${spare}=2`, ...rows]])
  }
  return out
}

/** 元の主張と同時には成り立たない書き換え */
export function against(rows) {
  const c = claim(rows.at(-1))
  if (!c || c.head.includes('@exists') || /@unique/.test(c.left) || /∈∅/.test(rows.at(-1))) return []
  const above = rows.slice(0, -1)
  const out = [['反対の関係', [...above, glue(c, `${c.left}${AGAINST[c.op]}${c.right}`)]]]
  if (c.op === '=' && !NOT_NUMBER.test(c.left + c.right) && !/^\(.*,.*\)$/.test(c.left + c.right)) {
    out.push(['右辺に 1 を足す', [...above, glue(c, `${c.left}=(${c.right})+1`)]])
  }
  return out
}

/** 元の答えの断りに書いてある読み方では、意味が変わる書き換え（四元数の積の順番・ブール代数の引き算・慣用の名前） */
const SPECIAL = [
  ['ブール代数', /移項|1 を足す/],
  ['四元数', /因数/],
  ['ポアソン括弧', /自由な文字/],
  ['フィボナッチ', /自由な文字/],
  ['基本量', /自由な文字/],
  ['計量', /自由な文字/],
  ['の原始関数と読みました', /自由な文字|1 を足す/],
  ['不定積分', /1 を足す/],
  ['置換積分', /1 を足す/],
  ['ℵ', /1 を足す/],
  ['順序数', /順番|1 を足す/],
  ['条件を満たす値が無い', /反対|1 を足す/],
  ['ルジャンドルの記号', /分数と/],
  ['素数', /自由な文字/],
  ['素数・互いに素な数の累乗の余り', /分数と|自由な文字/],
  ['大きさのどの関数', /入れ替え/],
  ['カタラン', /自由な文字/],
  ['を x で微分すると、被積分関数と同じ', /1 を足す/],
]

/** 真偽の段。「b = 0 のときだけ成り立つ（真）」は、方程式の解き方の答えで、真ではない */
const said = (a) => (/のときだけ成り立つ（真）/.test(a.kind) ? '図や値' : verdict(a))

/** 対の食い違いの種類。無ければ null */
export function clash(before, after, opposite) {
  if (opposite) return before === '真' && after === '真' ? '反対の主張も真' : null
  if (before === after) return null
  if (after === '真' || after === '偽') return '真偽が逆'
  return `${before} → ${after}`
}

const here = dirname(fileURLToPath(import.meta.url))

function main() {
  const root = resolve(here, '../../..')
  const args = process.argv.slice(2)
  const opt = (n, d) => (args.includes(n) ? args[args.indexOf(n) + 1] : d)
  const keep = resolve(opt('--out', join(root, 'core/target/rows')))
  const [jobs, secs] = [opt('--jobs', '4'), opt('--secs', '5')]
  const [part, parts] = opt('--part', '1/1').split('/').map(Number)
  mkdirSync(keep, { recursive: true })
  let bin = opt('--bin')
  if (!bin) {
    execFileSync('cargo', ['build', '--profile', 'fasttest', '--example', 'row_table'], { cwd: join(root, 'core'), stdio: 'inherit' })
    bin = join(root, `core/target/fasttest/examples/row_table${process.platform === 'win32' ? '.exe' : ''}`)
  }
  const flow = (name, rows) => {
    const [from, to] = [join(keep, `${name}.tsv`), join(keep, `${name}.out`)]
    writeFileSync(from, rows.map((r) => `${r.key}\t${r.how}\t${r.text}\n`).join(''))
    const r = spawnSync(bin, [from, to, '--jobs', jobs, '--secs', secs], { stdio: 'inherit' })
    if (r.status !== 0 || !existsSync(to)) throw Error(`${name} を流せない`)
    return parse(readFileSync(to, 'utf8'))
  }
  const table = join(keep, 'ways-rows.tsv')
  spawnSync(process.execPath, ['--experimental-strip-types', '--no-warnings', join(here, 'tables.mjs'), table, '--only', opt('--only', '.')], { stdio: 'inherit' })
  const want = new Map(readFileSync(`${table}.want`, 'utf8').split('\n').filter(Boolean).map((l) => [l.split('\t')[0], l.split('\t')]))
  const texts = new Set()
  const base = readFileSync(table, 'utf8').split('\n').filter(Boolean).map((l) => l.split('\t')).map(([key, how, text]) => ({ key, how, text }))
    .filter((r) => r.how !== '読めない' && !texts.has(r.text) && texts.add(r.text))
    .filter((_, k) => k % parts === part - 1)
  const first = flow('ways-base', base)
  const names = opt('--ways')?.split(',')
  const pairs = []
  for (const r of base) {
    const was = said(first.get(r.key))
    if (was !== '真' && was !== '偽') continue
    const rows = r.text.split(' ; ')
    const reading = first.get(r.key).kind
    const add = (list, opposite) => {
      for (const [way, next] of list) {
        const text = next.join(' ; ')
        if (text === r.text || (names && !names.includes(way)) || SPECIAL.some(([w, ways]) => reading.includes(w) && ways.test(way))) continue
        pairs.push({ ...r, was, way, opposite, before: r.text, text, key: `${pairs.length}` , from: r.key })
      }
    }
    add(same(rows), false)
    if (was === '真') add(against(rows), true)
  }
  const got = flow('ways-pairs', pairs)
  const found = []
  for (const p of pairs) {
    const a = got.get(p.key)
    const kind = clash(p.was, said(a), p.opposite)
    if (kind) found.push({ ...p, kind, a, b: first.get(p.from), at: want.get(p.from) })
  }
  const order = (k) => ['真偽が逆', '反対の主張も真'].indexOf(k) + 1 || 9
  found.sort((a, b) => order(a.kind) - order(b.kind) || a.kind.localeCompare(b.kind))
  const count = (f) => [...Map.groupBy(found, f)].map(([k, v]) => `${k} ${v.length}`).join('・')
  const short = (t) => (t.length > 260 ? `${t.slice(0, 260)}…` : t)
  const told = found.map((f) => `- [${f.kind}] ${f.way} ${f.at[1]}［答え ${f.at[2]}］\n  - 元: ${f.before}\n    - ${short(f.b.kind)}\n  - 後: ${f.text}\n    - ${f.a.end} ${short(f.a.kind)}`)
  writeFileSync(join(keep, 'ways.md'), `${told.join('\n')}\n`)
  writeFileSync(join(keep, 'ways.json'), JSON.stringify(found))
  console.log(`行 ${base.length}・対 ${pairs.length}・食い違い ${found.length}\n${count((f) => f.kind)}\n${count((f) => `${f.way}（${f.kind}）`)}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main()
