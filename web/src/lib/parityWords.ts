// 奇数・偶数・素数の条件を言葉で書いた所 `i\text{ odd}`・`n\text{ は偶数}`・`n:\text{even}` を、`\operatorname{mod}(i,2)=1` に直す。
//
// 場合分けの条件・集合の条件・Σ の添字・文のどこでも同じ。整数でない数は、奇数でも偶数でもない（mod(2.5, 2) = 0.5）。
// 言葉の前の式は、いちばん近い区切り（& ・コンマ・∣・「かつ」など）から言葉まで。間に等号・不等号があれば、何が奇数かが決まらないので直さない

type Token = string

const SPACES = new Set(['\\,', '\\;', '\\:', '\\ ', '\\!', '~', '\\thinspace', '\\medspace', '\\thickspace', '\\enspace', '\\negthinspace'])
const TEXT = new Set(['\\text', '\\textrm', '\\mathrm', '\\textnormal', '\\mbox', '\\operatorname'])
/** 言葉の前の式の始まりになる区切り */
const STARTS = new Set([',', ';', '&', '\\\\', '\\mid', '\\quad', '\\qquad', '\\land', '\\lor', '\\wedge', '\\vee', '\\lnot', '\\neg', '\\Rightarrow', '\\implies', '\\Longrightarrow', '\\Leftrightarrow', '\\iff', '\\Longleftrightarrow', '\\middle'])
/** あれば、式でない */
const RELATIONS = new Set(['=', '<', '>', '\\le', '\\leq', '\\leqq', '\\leqslant', '\\ge', '\\geq', '\\geqq', '\\geqslant', '\\ne', '\\neq', '\\lt', '\\gt', '\\equiv', '\\in', '\\notin', '\\ni', '\\subset', '\\subseteq', '\\forall', '\\exists', '\\to', '\\mapsto', '\\sim', '\\approx', '\\cup', '\\cap', '\\setminus'])
const CLOSES = new Set([')', ']', '}', '\\}', '\\rbrace', '\\rbrack', '\\end'])
const OPENS = new Set(['(', '[', '{', '\\{', '\\lbrace', '\\lbrack', '\\begin'])

/** 言葉の、2 で割った余り。前に文字まで書いた言葉 `\text{if n is odd}` なら、その文字も。奇数・偶数の言葉でなければ null */
function parity(word: string): { rest: '0' | '1'; letter: string; prime?: true } | null {
  const prime = /^([A-Za-z])?(?:は|が)?素数(でない|ではない)?(?:のとき|の場合|の時|なら|ならば|である|です)?[、。]?$/.exec(word) ?? /^(?:if|when|for)?([A-Za-z])?(?:is|:)?(not)?(?:a)?prime(?:number)?[.,]?$/.exec(word)
  if (prime) return { rest: prime[2] ? '0' : '1', letter: prime[1] ?? '', prime: true }
  const en = /^(?:if|when|for)?([A-Za-z])?(?:is|:)?(?:an?)?(odd|even)(?:number|integer)?[.,]?$/.exec(word)
  if (en) return { rest: en[2] === 'odd' ? '1' : '0', letter: en[1] ?? '' }
  const ja = /^([A-Za-z])?(?:は|が)?(奇数|偶数)(?:のとき|の場合|の時|なら|ならば|である|です)?[、。]?$/.exec(word)
  return ja ? { rest: ja[2] === '奇数' ? '1' : '0', letter: ja[1] ?? '' } : null
}

/** 言葉のすぐ前（to の手前）の式の始まり。式が無い・式でなければ -1 */
function expressionStart(toks: Token[], to: number): number {
  let depth = 0
  let k = to - 1
  for (; k >= 0; k--) {
    const t = toks[k]
    if (CLOSES.has(t)) {
      depth++
      continue
    }
    if (OPENS.has(t)) {
      // 指示関数の括弧 [k\text{ 偶数}] は、latex.ts の iversonCondition が読む
      if (depth === 0 && (t === '[' || t === '\\lbrack')) return -1
      if (depth === 0) break
      depth--
      // 前の言葉 \text{if } までが区切り
      if (depth === 0 && t === '{' && TEXT.has(toks[k - 1]) && toks[k - 1] !== '\\operatorname') {
        while (toks[k] !== '}') k++
        break
      }
      continue
    }
    if (depth > 0) continue
    if (STARTS.has(t)) break
    if (RELATIONS.has(t)) return -1
  }
  let from = k + 1
  while (from < to && (SPACES.has(toks[from]) || toks[from].trim() === '')) from++
  const own = toks.slice(from, to)
  // 点・組は、奇数・偶数にならない
  return own.some((t) => /^[A-Za-z0-9]$/.test(t) || (t.startsWith('\\') && !SPACES.has(t))) ? from : -1
}

/** 奇数・偶数の言葉を余りの等式に直した字句（言葉が無ければ、渡した並びのまま） */
export function parityConditions(toks: Token[]): Token[] {
  if (!toks.some((t) => TEXT.has(t))) return toks
  let out: Token[] = []
  let changed = false
  for (let k = 0; k < toks.length; k++) {
    const end = TEXT.has(toks[k]) && toks[k + 1] === '{' ? toks.indexOf('}', k + 2) : -1
    const found = end < 0 ? null : parity(toks.slice(k + 2, end).filter((t) => !SPACES.has(t) && t.trim() !== '').join(''))
    // \operatorname{isprime}(q) は関数の名前
    if (!found || (found.prime && toks[k] === '\\operatorname')) {
      out.push(toks[k])
      continue
    }
    let to = out.length
    // 空き・コロン `n:\text{odd}`
    while (to > 0 && (SPACES.has(out[to - 1]) || out[to - 1] === ':' || out[to - 1] === '\\colon' || out[to - 1] === '\\quad')) to--
    const from = found.letter ? -1 : expressionStart(out, to)
    // 文字まで言葉の中に書いた形は、場合分けの条件の欄だけ
    const inside = found.letter !== '' && out[to - 1] === '&'
    if (from < 0 && !inside) {
      out.push(toks[k])
      continue
    }
    const of = inside ? [found.letter] : out.slice(from, to)
    const call = found.prime ? [...'isprime', '}', '(', ...of, ')'] : ['m', 'o', 'd', '}', '(', ...of, ',', '2', ')']
    out = [...out.slice(0, inside ? to : from), '\\operatorname', '{', ...call, '=', found.rest]
    k = end
    changed = true
  }
  return changed ? out : toks
}
