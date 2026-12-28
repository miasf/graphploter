// 式で書かない演算の行を、計算エンジン用の文の形だけで見分ける。
// - 公理だけの演算（文書 43 の OP6）: (a⋆b)⋆c=a⋆(b⋆c)・∀a∈G a⋆e=a・a⋆b=a⋆c⇒b=c・a⋄(b⋆c)=(a⋄b)⋆(a⋄c)
// - 値を 1 つずつ書いた演算（OP3 の文字の元）: G={e,a} と e⋆a=a・a⋆a=e の行、左上に記号を書いた演算表
// 決めるのは計算エンジン（core/src/structure/axiom_rows.rs・theory.rs・core/src/operations/entries.rs）。ここは、何行も集まって 1 つの演算を決めるので、
// - 隠した行・まだ計算していない行も、ほかの行へ渡す
// - 並びの順（初めの行・新しい定数の出る行が公理）が要るので、自分の行も入れて渡す
// ために、行の名前（演算の記号）を返す。形の決まりは計算エンジンの読み手と同じにする

import { operationDefinition } from './operationText.ts'

const GREEK = 'alpha|beta|gamma|delta|varepsilon|epsilon|lambda|mu|sigma|tau|phi|psi'
const ANY_SIGN = String.raw`(?:[⋆⊞⊠⋄⊖⊗⊓⊔•⊛⊕⊙△∘⊘]|\{[A-Za-z]+\})(?:_\(\w+\))?|[-+*×/]_\(\w+\)`
const LETTER = String.raw`(?:${GREEK}|[a-z])(?:_\(?[A-Za-z0-9]+\)?)?`
const NAME = String.raw`(?:${LETTER}|[01](?![\d.])(?:_\(?[A-Za-z0-9]+\)?)?)`
const TOKEN = new RegExp(
  String.raw`\s*(?:@(forall|exists)\(\s*(${LETTER})\s*(?:∈\s*([A-Z]\w*)\s*)?\)|(\^\(\s*[-−]\s*1\s*\))|\^\(\s*(${ANY_SIGN})\s*(?:[1-9]|1[0-2])\s*\)|(${ANY_SIGN})|(${NAME})|([()=,∧⇒⇔−-]))\s*`,
  'y',
)
const CONSTANT = /^(?:[01e](?:_.*)?|varepsilon|epsilon)$/
const COORDINATES = new Set(['x', 'y', 'z'])
/** 宣言が無くてもほかの意味のある記号は、式の無い宣言 ⊕:R×R→R があるときだけ。⊔・⊓ は、2 つとも使う一覧だけ */
const ABSTRACT = /^(?:[⋆⋄⊞⊠⊘]|\{[A-Za-z]+\})/

interface Law {
  signs: Set<string>
  /** 束縛していない文字 */
  letters: Set<string>
  /** ∀a∈G の G */
  carriers: Set<string>
  inverse: boolean
  strong: boolean
}

type Token = { kind: 'quantifier'; name: string; set?: string } | { kind: 'inverse' } | { kind: 'power' | 'sign' | 'name' | 'mark'; text: string }

function tokens(text: string): Token[] | null {
  const out: Token[] = []
  let at = 0
  while (at < text.length) {
    TOKEN.lastIndex = at
    const m = TOKEN.exec(text)
    if (!m) return null
    at = TOKEN.lastIndex
    const [, quantifier, bound, set, inverse, power, sign, name, mark] = m
    if (quantifier !== undefined) out.push({ kind: 'quantifier', name: bound, set })
    else if (inverse !== undefined) out.push({ kind: 'inverse' })
    else if (power !== undefined) out.push({ kind: 'power', text: power })
    else if (sign !== undefined) out.push({ kind: 'sign', text: sign })
    else if (name !== undefined) out.push({ kind: 'name', text: name })
    else out.push({ kind: 'mark', text: mark })
  }
  return out
}

/** 文の読み手（axiom_rows.rs の Reader と同じ文法。形が合うかと、出てくる名前だけを見る） */
class Reader {
  private k = 0
  private scope: string[] = []
  private ops = 0
  private most = 0
  private every = new Set<string>()
  readonly law: Law = { signs: new Set(), letters: new Set(), carriers: new Set(), inverse: false, strong: false }

  private readonly toks: Token[]

  constructor(toks: Token[]) {
    this.toks = toks
  }

  private mark(...texts: string[]): boolean {
    const t = this.toks[this.k]
    if (t?.kind !== 'mark' || !texts.includes(t.text)) return false
    this.k++
    return true
  }

  private factor(): boolean {
    if (this.mark('-', '−')) {
      this.law.inverse = true
      return this.factor()
    }
    if (this.mark('(')) {
      if (!this.expression() || !this.mark(')')) return false
    } else {
      const t = this.toks[this.k]
      if (t?.kind !== 'name') return false
      this.k++
      this.every.add(t.text)
      if (!this.scope.includes(t.text) && !CONSTANT.test(t.text)) this.law.letters.add(t.text)
    }
    for (let t = this.toks[this.k]; t?.kind === 'inverse' || t?.kind === 'power'; t = this.toks[++this.k]) {
      if (t.kind === 'inverse') this.law.inverse = true
      else {
        this.law.signs.add(t.text)
        this.ops++
      }
    }
    return true
  }

  private expression(): boolean {
    if (!this.factor()) return false
    for (let t = this.toks[this.k]; t?.kind === 'sign'; t = this.toks[this.k]) {
      this.k++
      this.law.signs.add(t.text)
      this.ops++
      if (!this.factor()) return false
    }
    return true
  }

  private unit(): boolean {
    if (this.toks[this.k]?.kind === 'quantifier') return this.formula()
    const t = this.toks[this.k]
    if (t?.kind === 'mark' && t.text === '(') {
      // 括弧の中が文か、式か
      let depth = 0
      for (let j = this.k; j < this.toks.length; j++) {
        const s = this.toks[j]
        if (s.kind !== 'mark') continue
        if (s.text === '(') depth++
        else if (s.text === ')' && --depth === 0) break
        else if (s.text === '=') {
          this.k++
          return this.formula() && this.mark(')')
        }
      }
    }
    const from = this.ops
    if (!this.expression() || !this.mark('=')) return false
    if (!this.expression()) return false
    this.most = Math.max(this.most, this.ops - from)
    while (this.mark('=')) if (!this.expression()) return false
    return true
  }

  private joined(): boolean {
    do if (!this.unit()) return false
    while (this.mark('∧', ','))
    return true
  }

  formula(): boolean {
    const t = this.toks[this.k]
    if (t?.kind === 'quantifier') {
      this.k++
      const before = this.scope.length
      this.scope.push(t.name)
      this.every.add(t.name)
      if (t.set !== undefined) this.law.carriers.add(t.set)
      while (this.mark(','));
      // ∀a,b,c (…) の最後の文字は、式の前に残って届く
      const [last, next] = [this.toks[this.k], this.toks[this.k + 1]]
      if (last?.kind === 'name' && (next?.kind === 'name' || (next?.kind === 'mark' && next.text === '('))) {
        this.scope.push(last.text)
        this.every.add(last.text)
        this.k++
      }
      const ok = this.formula()
      this.scope.length = before
      return ok
    }
    if (!this.joined()) return false
    if (this.mark('⇒')) return this.formula()
    return this.mark('⇔') ? this.joined() : true
  }

  read(): Law | null {
    if (!this.formula() || this.k !== this.toks.length) return null
    const law = this.law
    law.strong = this.ops > 0 && this.every.size > 0 && (this.most >= 3 || [...this.every].some((n) => !COORDINATES.has(n) && !CONSTANT.test(n)))
    return law.signs.size > 0 || (law.inverse && law.letters.size > 0) ? law : null
  }
}

/** 等式の行の、記号と文字。形が違えば null */
function read(source: string): Law | null {
  const text = source.trim().replace(/^@law\((?:axiom|ask)\)/, '').trim()
  if (!text.includes('=')) return null
  const toks = tokens(text)
  return toks === null ? null : new Reader(toks).read()
}

const page = (sign: string) => {
  const m = /^(.*?)(?:_\((\w+)\))?$/.exec(sign)!
  return (m[2] ?? '') + m[1].replace(/[{}]/g, '')
}

/** 公理の行にできる形か（⚙ の「公理にする」の印 `@law(…)` を付けてよいか） */
export const isOperationLaw = (source: string) => read(source) !== null

/** 式の無い宣言 `@op(⋆;A×A;A)` の記号 */
const bareSign = (source: string) => /^@op\(([^;]+);[^;]*;(?:[^()]|\([^()]*\))*\)\s*$/.exec(source.trim())?.[1] ?? null

const ITEM = String.raw`(?:[a-z](?:_?\d+)?|-?\d+(?:\.\d+)?)`
const ENTRY = new RegExp(String.raw`^\s*(${ITEM})\s*(${ANY_SIGN})\s*(${ITEM})\s*=\s*(${ITEM})\s*$`)
const LISTED = new RegExp(String.raw`^\s*([A-Z]\w*)\s*=\s*\(?\s*⦃\s*(${ITEM}(?:\s*,\s*${ITEM})*)\s*⦄\s*\)?\s*$`)
const TABLE = new RegExp(String.raw`^\s*(${ANY_SIGN})\s*=\s*@optable\(`)

/** 値を 1 つずつ書いた演算の行の、記号（ちがう行は null。entries.rs の open と同じ決まり） */
function entrySigns(sources: readonly (string | null)[]): (string | null)[] {
  const tables = sources.map((s) => (s === null ? null : (TABLE.exec(s)?.[1] ?? null)))
  const sets = sources.flatMap((s) => {
    const m = s === null ? null : LISTED.exec(s)
    return m ? [{ name: m[1], items: new Set(m[2].split(',').map((t) => t.trim())) }] : []
  })
  const rows = sources.map((s) => {
    if (s === null || !s.includes('=')) return null
    const parts = s.split(',').map((p) => ENTRY.exec(p))
    if (parts.some((m) => m === null || m[2] !== parts[0]![2])) return null
    return { sign: parts[0]![2], entries: parts.map((m) => [m![1], m![3], m![4]]) }
  })
  const out = [...tables]
  for (const sign of new Set(rows.flatMap((r) => (r ? [r.sign] : [])))) {
    if (tables.includes(sign)) continue
    const typed = sources.some((s) => s !== null && bareSign(s) === sign)
    if (!typed && !/^(?:[⋆⋄⊞⊠⊘⊖⊓⊔]|\{)|_\(/.test(sign)) continue
    const mine = rows.filter((r) => r?.sign === sign)
    const set = sets.find((s) => mine.every((r) => r!.entries.every(([a, b]) => s.items.has(a) && s.items.has(b))))
    if (!set) continue
    const count = mine.reduce((n, r) => n + r!.entries.length, 0)
    // 決まりの式 x⋆y=…（元でない文字）・元でない文字の公理があれば、値の行は文
    const blocked = sources.some((s, k) => {
      if (s === null || rows[k] || !s.includes(sign) || !s.includes('=') || bareSign(s) !== null) return false
      if (operationDefinition(s) === page(sign)) return true
      const law = s.startsWith('@') ? null : read(s)
      return law !== null && [...law.letters].some((n) => !set.items.has(n))
    })
    if (blocked || (count === 1 && operationDefinition(sources[rows.findIndex((r) => r?.sign === sign)]!) !== null)) continue
    rows.forEach((r, k) => {
      if (r?.sign === sign) out[k] = sign
    })
  }
  return out
}

/**
 * 行ごとの、公理だけの演算・値を並べた演算の記号（ちがう行は null）。`sources` は計算エンジン用の文（変換できない行は null）。
 * `taken` は、ほかの行かスライダーが決めた名前
 */
export function operationAxiomNames(sources: readonly (string | null)[], taken: ReadonlySet<string>): (string | null)[] {
  const entries = entrySigns(sources)
  const settled = new Set(entries.filter((s) => s !== null))
  const values = entries.map((s) => (s === null ? null : page(s)))
  const laws = sources.map((s, k) => (s === null || entries[k] !== null ? null : read(s)))
  if (!laws.some((l) => l?.strong)) return values
  // 式の無い宣言 @op(⋆;A×A;A) は、公理の行と一緒に使える
  const bare = new Set(sources.flatMap((s) => (s === null ? [] : [bareSign(s) ?? []].flat())))
  const declared = new Set(sources.flatMap((s) => (s === null || bareSign(s) !== null ? [] : [operationDefinition(s)])))
  const carriers = sources.filter((s): s is string => s !== null && /=\s*\(.*,/.test(s)).map((s) => s.replace(/ /g, ''))
  const defined = new Set(sources.flatMap((s) => (s === null ? [] : [/^\s*([A-Za-z]\w*)\s*=/.exec(s)?.[1] ?? []].flat())))
  const free = (l: Law) => [...l.letters, ...l.carriers].every((n) => !taken.has(n.replace(/[_()]/g, '')) && !taken.has(n)) && [...l.carriers].every((n) => !defined.has(n))
  const lattice = sources.some((s) => s !== null && s.includes('⊔') && s.includes('⊓')) && !sources.some((s) => s !== null && /,[⊔⊓]/.test(s))
  const open = (sign: string) =>
    (ABSTRACT.test(sign) || bare.has(sign) || (lattice && (sign === '⊔' || sign === '⊓'))) &&
    !settled.has(sign) &&
    !declared.has(page(sign)) &&
    !carriers.some((c) => c.includes(`,${sign}`) && !laws[sources.findIndex((s) => s?.replace(/ /g, '') === c)])
  // 一緒に出る演算（環の和と積など）は、1 つの集まり
  const group = new Map<string, string>()
  const usable = laws.map((l) => l !== null && free(l) && [...l.signs].every(open))
  laws.forEach((l, k) => {
    if (!usable[k]) return
    const signs = [...l!.signs]
    for (const s of signs) if (!group.has(s)) group.set(s, s)
    for (const s of signs.slice(1)) {
      const [a, b] = [group.get(signs[0])!, group.get(s)!]
      for (const [t, g] of group) if (g === b) group.set(t, a)
    }
  })
  const strong = new Set(laws.flatMap((l, k) => (usable[k] && l!.strong ? [...l!.signs].map((s) => group.get(s)!) : [])))
  const inverse = [...group].find(([s, g]) => strong.has(g) && laws.some((l, k) => usable[k] && l!.inverse && l!.signs.has(s)))?.[0]
  return laws.map((l, k) => {
    if (values[k] !== null) return values[k]
    if (!usable[k]) return null
    const [sign] = l!.signs
    if (sign !== undefined) return strong.has(group.get(sign)!) ? page(sign) : null
    return inverse === undefined ? null : page(inverse)
  })
}
