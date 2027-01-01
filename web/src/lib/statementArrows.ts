// 文と文をつなぐ矢印 \to・\rightarrow・\leftrightarrow と \equiv を、⇒・⇔ にする（propositionArrows.ts が最後に呼ぶ）。
//
// | 行 | 読み |
// |---|---|
// | \forall x\forall y(x<y\to\exists z\,x<z<y)・x>2\to x>1 | 両側が文なので「ならば」 |
// | \forall x(P(x)\to Q(x))・\neg\forall xP(x)\leftrightarrow\exists x\neg P(x) | 述語も文 |
// | a_n\to0・x_n\to a\Rightarrow f(x_n)\to f(a)・\lim_{x\to0}・f:X\to Y | 片側が文でないので、極限・写像のまま |
//
// 範囲も区切りも無い \forall yP(x,y)・\forall x\neg P(x) は、変数の後ろに空白を補う（数式欄は空白を書き出さない）

const TOKEN = /\\(?:[A-Za-z]+|[^A-Za-z])|\s+|[\s\S]/g
const ONE_WAY = new Set(['\\to', '\\rightarrow', '\\longrightarrow'])
const BOTH_WAYS = new Set(['\\leftrightarrow', '\\longleftrightarrow', '\\equiv'])
const QUANTIFIERS = new Set(['\\forall', '\\exists', '\\nexists'])
const SPACE = /^(?:\s+|\\[,;:! ]|\\q?quad|\\left|\\right|\\[bB]ig[lrg]?)$/
const OPEN = new Set(['(', '[', '{', '\\{'])
const CLOSE = new Set([')', ']', '}', '\\}'])
const SIGNS = new Set([
  '=', '<', '>', '\\lt', '\\gt', '\\le', '\\leq', '\\leqq', '\\leqslant', '\\ge', '\\geq', '\\geqq', '\\geqslant', '\\ne', '\\neq', '\\in', '\\notin',
  '\\subset', '\\subseteq', '\\subsetneq', '\\supset', '\\supseteq', '\\mid', '\\nmid', '\\sim', '\\equiv',
])
const JOINS = new Set(['\\land', '\\wedge', '\\lor', '\\vee'])
const STRONG = new Set(['\\Rightarrow', '\\implies', '\\Longrightarrow', '\\Leftarrow', '\\impliedby', '\\iff', '\\Leftrightarrow', '\\Longleftrightarrow', ',', ';'])

const plain = (toks: string[]) => toks.filter((t) => !SPACE.test(t))

/** 深さ 0 の `at` で分ける */
function split(toks: string[], at: (t: string) => boolean): string[][] {
  const out: string[][] = [[]]
  let depth = 0
  for (const t of toks) {
    if (OPEN.has(t)) depth++
    else if (CLOSE.has(t)) depth--
    if (depth === 0 && at(t)) out.push([])
    else out[out.length - 1].push(t)
  }
  return out
}

/** `toks[0]` の括弧の、閉じの番号 */
function closing(toks: string[]): number {
  let depth = 0
  for (let k = 0; k < toks.length; k++) {
    if (OPEN.has(toks[k])) depth++
    else if (CLOSE.has(toks[k]) && --depth === 0) return k
  }
  return -1
}

/** 述語 P(x)・Q(x,y) だけか */
const predicate = (t: string[]) => t.length > 3 && /^[A-Z]$/.test(t[0]) && t[1] === '(' && closing(t.slice(1)) === t.length - 2 && t.slice(2, -1).every((c) => /^[a-z\d,]$|^\\[a-z]+$/.test(c))

/** 文か。`letters` なら、命題の文字 p・Q だけでもよい */
function stated(all: string[], letters: boolean): boolean {
  let t = plain(all)
  while (t[0] === '\\neg' || t[0] === '\\lnot') t = t.slice(1)
  if (t.length === 0) return false
  // 言葉の文 n\text{ は偶数}
  if (t.indexOf('\\text') > 0 && /[はが]/.test(t.slice(t.indexOf('\\text')).join(''))) return true
  if (QUANTIFIERS.has(t[0])) {
    // ∀ の中身が文か。範囲 x\in A・\varepsilon>0 の終わりは決めずに、変数の後ろに文があるかを見る
    const rest = t.slice(t[1] === '!' ? 3 : 2)
    return rest.some((x, k) => SIGNS.has(x) || QUANTIFIERS.has(x) || predicate(rest.slice(k, k + 2 + Math.max(0, closing(rest.slice(k + 1))))))
  }
  if (t[0] === '(' && closing(t) === t.length - 1) {
    const inner = split(t.slice(1, -1), (x) => JOINS.has(x) || STRONG.has(x) || ONE_WAY.has(x) || BOTH_WAYS.has(x))
    return inner.every((p) => stated(p, true))
  }
  const joined = split(t, (x) => JOINS.has(x))
  if (joined.length > 1) return joined.every((p) => stated(p, true))
  const signs = split(t, (x) => SIGNS.has(x))
  if (signs.length > 1) return signs.every((p) => p.length > 0)
  return predicate(t) || (letters && t.length === 1 && /^[pqrsPQRS]$/.test(t[0]))
}

/** `\forall y` の変数のすぐ後ろに文が続くとき、空白を補う */
function spaced(toks: string[]): string[] {
  const out: string[] = []
  for (let k = 0; k < toks.length; k++) {
    out.push(toks[k])
    if (!QUANTIFIERS.has(toks[k])) continue
    let j = k + 1
    while (/^(?:\s+|!)$/.test(toks[j] ?? '')) out.push(toks[j++])
    const name = toks[j] ?? ''
    if (!/^[A-Za-z]$|^\\(?:alpha|beta|gamma|delta|varepsilon|epsilon|lambda|theta)$/.test(name)) { k = j - 1; continue }
    out.push(name)
    k = j
    const rest = toks.slice(j + 1).filter((t) => !/^(?:\s+|\\left|\\right)$/.test(t))
    // ∃z x<z<y は、変数を挟む不等式。∃ab>0 の b は、並べた変数かもしれない
    const own = rest.slice(1).includes(name) && (!/^(?:[<>=,]|\\(?:in|ne|neq|[lg]eq?))$/.test(rest[1] ?? '') || rest[2] === name)
    if (rest[0] === '\\neg' || rest[0] === '\\lnot' || (/^[A-Z]$/.test(rest[0] ?? '') && rest[1] === '(') || (/^[a-z\d|]$/.test(rest[0] ?? '') && own)) out.push('\\,')
  }
  return out
}

/** \text{int}(A)・\mathrm{cl}(A) の、内部・閉包の言葉 */
const topologyWords = (latex: string) => latex.replace(/\\(?:text|textrm|mathrm)\s*\{\s*(int|cl)\s*\}(?=\s*(?:\\left)?\()/g, '\\operatorname{$1}')

/** 1 点の集合の文 \{0\}\text{ は開集合} の波括弧は、小数部分でなく集合（計算エンジンの文） */
export const singleSet = (text: string) => text.replace(/^\s*@fracpart\(([^()]*)\)(?=\s*(?:は|が)\s*(?:(?:開|閉)集合|コンパクト|連結|有界))/, '⦃$1⦄')

/** 特性関数の等式の \mathbf 1_{A\cap B} は \chi_{A\cap B}（積分・和・期待値の行は、そのまま） */
function indicators(latex: string): string {
  if (!/\\math(?:bf|bb|bbm|ds)\s*\{?\s*1/.test(latex) || /\\(?:int|sum|lim|mu|operatorname|le|ge|mathbb\s*\{?E)(?![A-Za-z])|[EPVd]\s*[[(]/.test(latex)) return latex
  const one = String.raw`\\math(?:bf|bb|bbm|ds)\s*(?:\{\s*1\s*\}|1)\s*_\s*`
  const set = new RegExp(`${one}\\{([^{}]*(?:\\\\(?:cap|cup|setminus|triangle)(?![A-Za-z])|\\^\\s*c)[^{}]*)\\}`, 'g')
  const read = latex.replace(set, '\\chi_{$1}')
  return read === latex ? latex : read.replace(new RegExp(`${one}(?:\\{\\s*([A-Z])\\s*\\}|([A-Z]))`, 'g'), (_, a?: string, b?: string) => `\\chi_{${a ?? b}}`)
}

export function statementArrows(source: string): string {
  const latex = indicators(topologyWords(source))
  const quantified = /\\(?:forall|exists|nexists)(?![A-Za-z])/.test(latex)
  const arrows = /\\(?:to|(?:long)?rightarrow|(?:long)?leftrightarrow|equiv)(?![A-Za-z])/.test(latex)
  if (!quantified && !arrows) return latex
  // 写像の宣言・対応の式・命名は、矢印が写像
  const mapped = /\\(?:colon|mapsto)(?![A-Za-z])|:/.test(latex)
  const read = latex.match(TOKEN) ?? []
  const toks = quantified ? spaced(read) : read
  if (!arrows || mapped || /\\p?mod(?![A-Za-z])|\\bmod/.test(latex)) return toks.join('')
  const found = new Map<number, string>()
  for (let k = 0; k < toks.length; k++) {
    if (!ONE_WAY.has(toks[k]) && !BOTH_WAYS.has(toks[k])) continue
    const end = (t: string) => STRONG.has(t) || ONE_WAY.has(t) || (BOTH_WAYS.has(t) && t !== '\\equiv') || t === toks[k]
    let [from, to, depth] = [k, k + 1, 0]
    for (; from > 0; from--) {
      const t = toks[from - 1]
      if (depth === 0 && (OPEN.has(t) || end(t))) break
      depth += CLOSE.has(t) ? 1 : OPEN.has(t) ? -1 : 0
    }
    for (depth = 0; to < toks.length; to++) {
      const t = toks[to]
      if (depth === 0 && (CLOSE.has(t) || end(t))) break
      depth += OPEN.has(t) ? 1 : CLOSE.has(t) ? -1 : 0
    }
    const sides = [toks.slice(from, k), toks.slice(k + 1, to)]
    if (toks[k] === '\\equiv' && sides.some((s) => split(s, (x) => SIGNS.has(x)).length > 1) && !sides.some((s) => s.some((x) => QUANTIFIERS.has(x)))) continue
    if (!sides.some((s) => stated(s, false)) || !sides.every((s) => stated(s, true))) continue
    // 述語だけの両側 F(x)\to F(a) は、∀・∃・¬ のある行だけ
    if (!quantified && !/\\(?:neg|lnot)(?![A-Za-z])/.test(latex) && sides.every((s) => predicate(plain(s)))) continue
    found.set(k, ONE_WAY.has(toks[k]) ? '\\Rightarrow ' : '\\Leftrightarrow ')
  }
  return toks.map((t, k) => found.get(k) ?? t).join('')
}
