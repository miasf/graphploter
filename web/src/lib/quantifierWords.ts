/**
 * 言葉で書いた文を、記号の文に: `\text{任意の }x\in\mathbb R\text{ に対して }x^2\ge0` → `\forall x\in\mathbb R,\ x^2\ge0`、
 * `\text{ある }x\in\mathbb R\text{ が存在して }x^2=2` → `\exists x\in\mathbb R,\ x^2=2`、`\text{ならば}` → `\Rightarrow`。
 * 英語（for all・there exists … such that・implies）と、`\text` に入れずに打った日本語も同じ。決まった言葉だけを読み、ほかの文はそのまま残す
 */

type Kind = 'all' | 'some' | 'after' | 'exists' | 'none' | 'given' | 'such' | 'implies' | 'iff' | 'with' | 'same' | 'noun'

const JAPANESE: [Kind, string][] = [
  ['all', '(?:任意の|すべての|全ての|全部の|どんな|あらゆる|いかなる|各)'],
  ['none', '(?:が|は)?存在しない'],
  ['exists', '(?:が存在する|は存在する|が存在します|がある)'],
  ['after', '(?:に対して(?:も|は|常に|つねに)?|に対し|について(?:も|は)?|につき|において|が存在して|が存在し|があって|で|をとると|を取ると)'],
  ['given', '(?:となる|を満たす|をみたす|である)(?:ような)?'],
  ['some', '(?:ある|適当な)'],
  ['implies', '(?:ならば|であれば)'],
  ['iff', '(?:と同値)'],
  ['with', 'と'],
  ['same', '(?:は|が)(?:互いに)?同値(?:である|です)?'],
]
const ENGLISH: [Kind, string][] = [
  ['all', 'for\\s*(?:all|any|every|each)'],
  ['some', '(?:there\\s*(?:exists?|is|are)|for\\s*some)(?:\\s*an?)?'],
  ['such', '(?:such\\s*that|s\\.?\\s*t\\.?|with|satisfying)'],
  ['implies', 'implies'],
  ['iff', '(?:iff|if\\s*and\\s*only\\s*if)'],
]

/** 「任意の実数 x」の「実数」。文字の後へ付ける条件に */
const NOUNS: [string, string][] = [
  ['正の実数|正の数|positive\\s*(?:real\\s*)?numbers?', '>0'],
  ['負の実数|負の数|negative\\s*(?:real\\s*)?numbers?', '<0'],
  ['実数|(?:real\\s*numbers?|reals?)', '\\in\\mathbb R'],
  ['有理数|rational\\s*numbers?', '\\in\\mathbb Q'],
  ['自然数|正の整数|natural\\s*numbers?|positive\\s*integers?', '\\in\\mathbb N'],
  ['整数|integers?', '\\in\\mathbb Z'],
  ['素数|primes?|prime\\s*numbers?', '\\in\\mathbb P'],
  ['複素数|complex\\s*numbers?', '\\in\\mathbb C'],
]

const MARK = '[\\s、。,]*'
const BOXED = new RegExp(`\\\\(?:text|textrm|textnormal|mbox|mathrm)\\s*\\{(?:[^{}])*\\}`, 'g')
/** 日本語の続き（読点も中に含む）。`\text` に入れずに打った言葉を、この単位で読む */
const RAW = /[\u3040-\u30ff\u4e00-\u9fff](?:[\s、。]*[\u3040-\u30ff\u4e00-\u9fff])*/g
const EACH = [...JAPANESE.map(([kind, w]) => [kind, new RegExp(`^${MARK}${w}`)] as const), ...ENGLISH.map(([kind, w]) => [kind, new RegExp(`^${MARK}${w}(?![A-Za-z])`, 'i')] as const)]

/** 言葉の並び（「に対して、ある」は 2 つ）の種類。決まった言葉だけでできていなければ null */
function kindsOf(words: string): [Kind, string][] | null {
  let rest = words.replace(/~|\\[ ,;:]/g, ' ')
  const out: [Kind, string][] = []
  while (!new RegExp(`^${MARK}$`).test(rest)) {
    // いちばん長く読める言葉を採る（「ある」と「があって」、「である」と「であれば」）
    let best: [Kind, number, string?] | null = null
    for (const [kind, re] of EACH) {
      const m = re.exec(rest)
      if (m && m[0].length > (best?.[1] ?? 0)) best = [kind, m[0].length]
    }
    for (const [w, condition] of NOUNS) {
      const m = new RegExp(`^${MARK}(?:${w})(?![A-Za-z])`, 'i').exec(rest)
      if (m && m[0].length > (best?.[1] ?? 0)) best = ['noun', m[0].length, condition]
    }
    if (best === null) return null
    out.push([best[0], best[2] ?? ''])
    rest = rest.slice(best[1])
  }
  return out.length ? out : null
}

type Piece = { text: string; kind: Kind | null; noun?: string }

/** 言葉と式に分ける */
function pieces(latex: string): Piece[] {
  const out: Piece[] = []
  let from = 0
  const math = (text: string) => {
    let at = 0
    for (const m of text.matchAll(RAW)) {
      const kinds = kindsOf(m[0])
      if (kinds === null) continue
      out.push({ text: text.slice(at, m.index), kind: null }, ...kinds.map(([kind, noun]) => ({ text: m[0], kind, noun })))
      at = m.index + m[0].length
    }
    out.push({ text: text.slice(at), kind: null })
  }
  for (const m of latex.matchAll(BOXED)) {
    const kinds = kindsOf(m[0].slice(m[0].indexOf('{') + 1, -1))
    if (kinds === null) continue
    math(latex.slice(from, m.index))
    out.push(...kinds.map(([kind, noun]) => ({ text: m[0], kind, noun })))
    from = m.index + m[0].length
  }
  math(latex.slice(from))
  return out
}

const EDGE = /^(?:\s|~|\\[ ,;:!]|\\q?quad(?![A-Za-z])|,|、)+|(?:\s|~|\\[ ,;:!]|\\q?quad(?![A-Za-z])|,|、)+$/g
const trimmed = (s: string) => s.replace(EDGE, '')

/** 括弧の外の、最初のカンマの位置（無ければ −1） */
function comma(s: string): number {
  let depth = 0
  for (let k = 0; k < s.length; k++) {
    if (s[k] === '\\' && !/[{}]/.test(s[k + 1] ?? '')) k += 1
    else if ('([{'.includes(s[k])) depth += 1
    else if (')]}'.includes(s[k])) depth -= 1
    else if (s[k] === ',' && depth === 0) return k
  }
  return -1
}

/** 括弧の開き閉じが、式の中でそろっているか（そろわない切れ目では書き直さない） */
function whole(s: string): boolean {
  let depth = 0
  for (const c of s.replace(/\\[{}]/g, (m) => m[1])) {
    if ('({'.includes(c)) depth += 1
    if (')}'.includes(c) && --depth < 0) return false
  }
  return depth === 0
}

/** 「任意の」「ある」「を満たす」の後の「実数」を、次の文字の条件に（`x,y` → `x,y\\in\\mathbb R`）。ほかの所の名詞は読まない */
function withNouns(list: Piece[]): Piece[] | null {
  const out: Piece[] = []
  for (let k = 0; k < list.length; k++) {
    if (list[k].kind !== 'noun') {
      out.push(list[k])
      continue
    }
    const before = out.filter((p) => p.kind !== null || trimmed(p.text)).at(-1)?.kind
    const m = /^((?:\s|~|\\[ ,;:!])*)((?:[A-Za-z]|\\[a-z]+)(?:_(?:\w|\{\w+\}))?(?:\s*,\s*(?:[A-Za-z]|\\[a-z]+)(?:_(?:\w|\{\w+\}))?(?![\w^(=<>+*/\\-]))*)/.exec(list[k + 1]?.text ?? '')
    if (!before || !['all', 'some', 'given'].includes(before) || !m || list[k + 1].kind !== null) return null
    out.push({ text: `${m[2]}${list[k].noun}${list[k + 1].text.slice(m[0].length)}`, kind: null })
    k += 1
  }
  return out
}

/** 「x→a のとき f→L」の、矢印の両側 */
const WHEN = /\\(?:text|textrm|mbox)\s*\{\s*(?:の(?:とき|時)|(?:なら|ならば))[\s、,]*\}|の(?:とき|時)[、,]?/

export function quantifierWords(latex: string): string {
  if (/\\begin(?![A-Za-z])/.test(latex)) return latex
  const when = WHEN.exec(latex)
  if (when) {
    const [near, end] = [latex.slice(0, when.index), latex.slice(when.index + when[0].length)].map(trimmed)
    const arrow = /\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])/
    if (arrow.test(near!) && arrow.test(end!) && whole(near!) && whole(end!)) return `${end}\\ (${near})`
    if (!arrow.test(near!) && !arrow.test(end!) && near && end && whole(near) && whole(end) && /の/.test(when[0])) return quantifierWords(`${near}\\Rightarrow ${end}`)
  }
  if (!/[\u3040-\u30ff\u4e00-\u9fff]|\\(?:text|textrm|textnormal|mbox|mathrm)/.test(latex)) return latex
  // 「if A then B」
  const then = /^\s*\\(?:text|textrm|mbox)\s*\{\s*if\s*\}([\s\S]+?)\\(?:text|textrm|mbox)\s*\{\s*,?\s*then\s*\}([\s\S]+)$/i.exec(latex)
  if (then && whole(then[1]) && whole(then[2])) return quantifierWords(`${trimmed(then[1])}\\Rightarrow ${trimmed(then[2])}`)
  const list = withNouns(pieces(latex))
  if (list === null) return latex
  const has = (...kinds: Kind[]) => list.some((p) => p.kind !== null && kinds.includes(p.kind))
  if (!has('all', 'some', 'implies', 'iff', 'exists', 'none', 'such', 'after', 'same')) return latex
  // 「x^2=2 を満たす x∈ℝ が存在する」: 条件が前
  const words = list.filter((p) => p.kind !== null)
  if (words.length === 2 && words[0].kind === 'given' && (words[1].kind === 'exists' || words[1].kind === 'none')) {
    const parts = list.filter((p) => p.kind === null).map((p) => trimmed(p.text)).filter(Boolean)
    if (parts.length === 2 && parts.every(whole)) return `\\${words[1].kind === 'none' ? 'nexists' : 'exists'} ${parts[1]}\\ (${parts[0]})`
    return latex
  }
  // 「A と B は同値」
  if (words.length === 2 && words[0].kind === 'with' && words[1].kind === 'same') {
    const parts = list.filter((p) => p.kind === null).map((p) => trimmed(p.text)).filter(Boolean)
    return parts.length === 2 && parts.every(whole) ? `${parts[0]}\\iff ${parts[1]}` : latex
  }
  // 「x^2≥0 for all x∈ℝ」: 量化が後ろ
  if (words.length === 1 && (words[0].kind === 'all' || words[0].kind === 'some')) {
    const at = list.indexOf(words[0])
    const [before, after] = [list.slice(0, at), list.slice(at + 1)].map((v) => trimmed(v.map((p) => p.text).join('')))
    if (before && after && whole(before) && whole(after) && !/\\Rightarrow|\\iff|\\implies|\\forall|\\exists/.test(before)) {
      return `\\${words[0].kind === 'all' ? 'forall' : 'exists'} ${after}\\ (${before})`
    }
  }
  let out = ''
  let open: 'all' | 'some' | null = null
  for (let k = 0; k < list.length; k++) {
    const { text, kind } = list[k]
    const last = () => out.replace(/(?:\s|~|\\[ ,;:!]|,|、)+$/, '')
    switch (kind) {
      case null:
        // 記号で書いた量化の後の「s.t.」も受ける
        if (/\\forall(?![A-Za-z])/.test(text)) open = 'all'
        if (/\\exists(?![A-Za-z])/.test(text)) open = 'some'
        out += /[,、]\\ $/.test(out) ? text.replace(/^(?:\s|~|\\[ ,;:!]|,|、)+/, '') : text
        break
      case 'all':
      case 'some':
        open = kind
        out += `\\${kind === 'all' ? 'forall' : 'exists'} `
        break
      case 'after':
        if (open === null) return latex
        out = `${last()},\\ `
        break
      case 'such': {
        if (open === null) return latex
        const next = list[k + 1]?.text ?? ''
        const end = open === 'all' ? comma(next) : -1
        if (open === 'all') {
          // ∀x s.t. 条件, 文 → ∀x (条件), 文
          if (end < 0) return latex
          out = `${last()}\\ (${trimmed(next.slice(0, end))}),\\ `
          list[k + 1] = { text: next.slice(end + 1), kind: null }
        } else out = `${last()},\\ `
        break
      }
      case 'implies':
        out += '\\Rightarrow '
        break
      case 'iff':
        out += '\\iff '
        break
      default:
        return latex
    }
  }
  return out
}

const LETTER = '(?:[A-Za-z](?![A-Za-z(])(?:_\\(\\w+\\)|_\\w)?|\\{[a-z]+\\})'
const LETTERS = `${LETTER}(?:\\s*,\\s*${LETTER})+`
const BOUND = '(?:[^⇒∧∨,<>=()@∈]|\\([^()]*\\))+?'
const AFTER = '(?=[\\s)]*(?:⇒|∧|∨))'
const SHARED = new RegExp(`(^|[(⇒∧∨)]\\s*)(${LETTERS})\\s*(<=|>=|<|>)(${BOUND})${AFTER}`, 'g')
const BETWEEN = new RegExp(`(^|[(⇒∧∨)]\\s*)(${BOUND})(<=|<)\\s*(${LETTERS})\\s*(<=|<)(${BOUND})${AFTER}`, 'g')

/** 文の条件で、範囲をまとめて書いた文字 `x,y>0⇒…`・`0<x,y<1⇒…` を、1 つずつの条件に（変換した後の式で） */
export function sharedConditions(text: string): string {
  if (!text.includes('⇒')) return text
  const each = (letters: string, one: (v: string) => string) => letters.split(',').map((v) => one(v.trim())).join('∧')
  return text
    .replace(BETWEEN, (_, head: string, lo: string, r: string, v: string, q: string, hi: string) => head + each(v, (n) => `${lo.trim()}${r}${n}${q}${hi.trim()}`))
    .replace(SHARED, (_, head: string, v: string, r: string, bound: string) => head + each(v, (n) => `${n}${r}${bound.trim()}`))
}

const SUBJECT = '((?:[^⇒⇔∧∨¬,<>=()@∈は]|\\((?:[^()]|\\([^()]*\\))*\\))+?)'
const NUMBER_SETS: [string, string][] = [['無理数', '∉ℚ'], ['有理数', '∈ℚ'], ['整数', '∈ℤ'], ['自然数', '∈ℕ'], ['実数', '∈ℝ'], ['虚数', '∉ℝ']]
const END = '(ではない|でない|である|です)?(?=\\s*(?:$|[⇒⇔∧∨),]))'
const HEAD = '(^|[(⇒⇔∧∨¬]\\s*|@\\w+\\([^()]*(?:\\([^()]*\\)[^()]*)*\\)\\s*)'
const MEMBER = new RegExp(`${HEAD}${SUBJECT}\\s*は\\s*(${NUMBER_SETS.map(([w]) => w).join('|')})${END}`, 'g')
const MULTIPLE = new RegExp(`${HEAD}${SUBJECT}\\s*は\\s*${SUBJECT}\\s*の\\s*(倍数|約数)${END}`, 'g')
const COPRIME = new RegExp(`${HEAD}${SUBJECT}\\s*と\\s*${SUBJECT}\\s*は\\s*互いに素${END}`, 'g')
const grouped = (s: string) => (/[+\-∣]/.test(s.trim().replace(/\((?:[^()]|\([^()]*\))*\)/g, '').replace(/^-/, '')) ? `(${s.trim()})` : s.trim())

/** 数の性質を言葉で書いた所（変換した後の式で）: `sqrt(2) は無理数` → `sqrt(2)∉ℚ`、`12 は 4 の倍数` → `4∣12`、`a と b は互いに素` → `gcd(a,b)=1` */
export function numberWords(text: string): string {
  if (!text.includes('は')) return text
  // 「数列 {a_n} は…」「集合 A は…」の、種類を言う前置き
  text = text.replace(/^\s*(?:数列|点列|関数|写像|集合)\s*(?=[A-Za-z{@(])/, '').replace(/^\s*@fracpart\((\{?\w+\}?_\(\w+\))\)\s*(?=は)/, '$1 ')
  const no = (end: string | undefined) => end?.endsWith('ない') === true
  return text
    .replace(COPRIME, (_, h: string, a: string, b: string, end?: string) => `${h}gcd(${a.trim()},${b.trim()})${no(end) ? '≠' : '='}1`)
    .replace(MULTIPLE, (_, h: string, a: string, b: string, word: string, end?: string) => {
      const [d, n] = word === '倍数' ? [b, a] : [a, b]
      return `${h}${grouped(d)}${no(end) ? '∤' : '∣'}${grouped(n)}`
    })
    .replace(MEMBER, (_, h: string, a: string, word: string, end?: string) => {
      const set = NUMBER_SETS.find(([w]) => w === word)![1]
      return `${h}${a.trim()}${no(end) ? (set[0] === '∈' ? '∉' : '∈') + set.slice(1) : set}`
    })
}
