// 空間と写像の書き方（文書 37 の LN5）のうち、今までの変換が別の意味に読むか、読めなかったものだけ。latex.ts の行の変換（convertRow）が使う。
// ふつうの命令の形に書き直すだけで、空間かどうかの読み分けと計算は、計算エンジン（core/src/space.rs）がする
//
// | 書き方 | 書き直した形 |
// |---|---|
// | \mathbb R[t]_{\le n}・\mathbb R[t]_{<n} | \operatorname{polys}(\mathbb R,t,n)・\operatorname{polys}(\mathbb R,t,(n)-1) |
// | [T]_{\mathcal C\leftarrow\mathcal B}・[T]_{\mathcal B}^{\mathcal C} | \operatorname{repr}(T,\mathcal B,\mathcal C) |
// | [v]_{\mathcal B} | \operatorname{repr}(v,\mathcal B) |
// | [D]_4・[DM-MD]_{4}（作用素の行列の左上。文書 37 の LN7） | \operatorname{repr}(D,4) |
// | \dim_{\mathbb R}・\operatorname{span}_{\mathbb F_5} | \dim \operatorname{scalars}(\mathbb R)・\operatorname{scalars}(\mathbb F_5)\operatorname{span} |

const FIELD = String.raw`\\mathbb\s*(?:\{\s*[RQCF]\s*\}|[RQCF])(?:\s*_\s*(?:\{\s*\d+\s*\}|\d))?`
const OPEN = String.raw`(?:\\left\s*)?(?:\[|\\lbrack(?![A-Za-z]))`
const CLOSE = String.raw`(?:\\right\s*)?(?:\]|\\rbrack(?![A-Za-z]))`
const LESS = String.raw`(\\(?:le|leq|leqslant|leqq|lt)(?![A-Za-z])|<)`
const AFTER = new RegExp(String.raw`(${FIELD})\s*${OPEN}\s*([a-zA-Z])\s*${CLOSE}\s*_\s*\{\s*${LESS}\s*([^{}]+?)\s*\}`, 'g')
const BEFORE = new RegExp(String.raw`(${FIELD})\s*_\s*\{\s*${LESS}\s*([^{}]+?)\s*\}\s*${OPEN}\s*([a-zA-Z])\s*${CLOSE}`, 'g')
const OVER_DIM = new RegExp(String.raw`(\\dim(?![A-Za-z])|\\operatorname\s*\{\s*dim\s*\})\s*_\s*(?:\{\s*(${FIELD})\s*\}|(${FIELD}))`, 'g')
const OVER_SPAN = new RegExp(String.raw`(\\operatorname\s*\{\s*span\s*\}|\\mathrm\s*\{\s*span\s*\}|\\span(?![A-Za-z]))\s*_\s*(?:\{\s*(${FIELD})\s*\}|(${FIELD}))`, 'g')

/** `{…}` か 1 字（命令は、`\mathcal B` の引数まで）の添字。無ければ null */
function script(s: string, at: number): { text: string; end: number } | null {
  while (s[at] === ' ') at++
  if (s[at] === '{') {
    let depth = 0
    for (let k = at; k < s.length; k++) {
      if (s[k] === '\\') k++
      else if (s[k] === '{') depth++
      else if (s[k] === '}' && --depth === 0) return { text: s.slice(at + 1, k).trim(), end: k + 1 }
    }
    return null
  }
  const m = /^(?:\\math(?:cal|scr)\s*(?:\{\s*[A-Z]\s*\}|[A-Z])|\\[A-Za-z]+|[^\s\\{}])/.exec(s.slice(at))
  return m ? { text: m[0], end: at + m[0].length } : null
}

/** 基底の名前: 筆記体の大文字か、（矢印の左右では）1 文字の名前 */
const SCRIPT_NAME = /^\\math(?:cal|scr)\s*(?:\{\s*[A-Z]\s*\}|[A-Z])\s*(?:'|_\s*(?:\{\s*\w+\s*\}|\w))?$/
const NAME = /^(?:\\math(?:cal|scr)\s*(?:\{\s*[A-Z]\s*\}|[A-Z])|[A-Z])\s*(?:'|_\s*(?:\{\s*\w+\s*\}|\w))?$/

/** 作用素の式 `D`・`DM-MD`・`S\circ T`（大文字と ∘・+・−・累乗だけ） */
const OPERATOR = /^(?:\\left\s*)?[A-Z](?:[A-Z\s+\-]|\\circ(?![A-Za-z])|\\Delta(?![A-Za-z])|\^\s*(?:\d|\{\s*\d+\s*\}))*$/

/** 基底の添字の付いた角括弧 `[T]_{\mathcal C\leftarrow\mathcal B}` を `\operatorname{repr}(…)` に */
function representations(s: string): string {
  if (!/\\math(?:cal|scr)|\\(?:left|long|Left)?(?:arrow|gets)|\\gets|[A-Z\d}]\s*(?:\\right\s*)?(?:\]|\\rbrack(?![A-Za-z]))\s*_\s*(?:\d|\{\s*\d+\s*\})/.test(s)) return s
  for (let k = 0; k < s.length; k++) {
    const close = /^(?:\\right\s*)?(?:\]|\\rbrack(?![A-Za-z]))\s*_/.exec(s.slice(k))
    if (!close) {
      if (s[k] === '\\') k++
      continue
    }
    const low = script(s, k + close[0].length)
    if (!low) continue
    const arrow = low.text.split(/\\(?:leftarrow|longleftarrow|gets)(?![A-Za-z])/).map((t) => t.trim())
    const high = arrow.length === 1 && /^\s*\^/.test(s.slice(low.end)) ? script(s, s.indexOf('^', low.end) + 1) : null
    const names = arrow.length === 2 && arrow.every((t) => NAME.test(t)) ? [arrow[1], arrow[0]] : arrow.length === 1 && SCRIPT_NAME.test(low.text) ? (high && NAME.test(high.text) ? [low.text, high.text] : [low.text]) : null
    // [D]_4: 上の端の無い数の添字（評価の角括弧 [F]_0^1 ではない）
    const size = !names && /^\d+$/.test(low.text) && !/^\s*\^/.test(s.slice(low.end)) ? low.text : null
    if (!names && !size) continue
    // 対になる開く角括弧
    let depth = 0
    let from = -1
    for (let j = k - 1; j >= 0; j--) {
      if (s[j] === ']' || s.startsWith('\\rbrack', j)) depth++
      else if (s[j] === '[' || s.startsWith('\\lbrack', j)) {
        if (depth-- === 0) {
          from = j
          break
        }
      }
    }
    if (from < 0) continue
    const inner = s.slice(from + (s[from] === '[' ? 1 : 7), k).trim()
    const head = s.slice(0, from).replace(/\\left\s*$/, '')
    if (size && !OPERATOR.test(inner)) continue
    const end = names?.length === 2 && high ? high.end : low.end
    const put = `\\operatorname{repr}\\left(${[inner, ...(names ?? [size])].join(',')}\\right)`
    return representations(`${head}${put}${s.slice(end)}`)
  }
  return s
}

/** 行の中の書き方だけを直す（当てはまるものが無ければ、そのまま） */
export function spaceNotation(latex: string): string {
  if (!/\\mathbb|\\math(?:cal|scr)|arrow|\\gets|(?:\]|\\rbrack(?![A-Za-z]))\s*_\s*(?:\d|\{\s*\d)/.test(latex)) return latex
  const top = (less: string, n: string) => (less === '<' || less === '\\lt' ? `(${n})-1` : n)
  const over = (_: string, head: string, a?: string, b?: string) => `${head}\\operatorname{scalars}\\left(${a ?? b}\\right)`
  return representations(
    latex
      .replace(AFTER, (_, k, t, less, n) => `\\operatorname{polys}\\left(${k},${t},${top(less, n)}\\right)`)
      .replace(BEFORE, (_, k, less, n, t) => `\\operatorname{polys}\\left(${k},${t},${top(less, n)}\\right)`)
      .replace(OVER_DIM, over)
      .replace(OVER_SPAN, (_, head, a, b) => `\\operatorname{scalars}\\left(${a ?? b}\\right)${head}`),
  )
}

/** 括弧の外で `at` に当たる所で切る（長さは `at` が返す。0 なら切らない） */
function cut(s: string, at: (rest: string) => number, limit = Infinity): string[] {
  const out: string[] = []
  let depth = 0
  let from = 0
  for (let k = 0; k < s.length; k++) {
    if (depth === 0 && out.length < limit) {
      const n = at(s.slice(k))
      if (n > 0) {
        out.push(s.slice(from, k))
        from = k + n
        k = from - 1
        continue
      }
    }
    if (s[k] === '\\') {
      const word = /^\\([A-Za-z]+|.)/.exec(s.slice(k))?.[1] ?? ''
      if (word === '{' || word === 'lbrace' || word === 'begin') depth++
      else if (word === '}' || word === 'rbrace' || word === 'end') depth--
      k += word.length
    } else if ('([{'.includes(s[k])) depth++
    else if (')]}'.includes(s[k])) depth--
  }
  out.push(s.slice(from))
  return out
}

/** 計算エンジンの文が、空間の形か（ℝⁿ・多項式・行列・大文字の名前） */
const SPACE_TEXT = /^(?:\{polys\}|\{scalars\}|\{vec_F\}|M_|@span|@ker|Im(?![A-Za-z])|[ℝℂℚ](?:\s*\^\([^()]*\))?(?:\s*\/.+)?$|[A-Z](?:_?\w+)?(?:\s*\/.+)?$)/u
/** 商空間 V/U の文か */
const quotient = (text: string) => text.includes('/')

/** 商空間の元の書き方 `[v]`・`[(x,y)]`・`\\overline{(x,y)}`・`v+W` の、代表の元（ほかの式は、そのまま） */
function representative(latex: string): string {
  const s = strip(latex)
  const m = /^(?:\\left\s*)?(?:\[|\\lbrack(?![A-Za-z]))(.*?)(?:\\right\s*)?(?:\]|\\rbrack)$/s.exec(s) ?? /^\\overline\s*\{(.*)\}$/s.exec(s) ?? /^(.*?)\s*\+\s*(?:[A-Z](?:_(?:\w|\{\w+\}))?|\\ker(?![A-Za-z])\s*[A-Z])$/s.exec(s)
  return m ? strip(m[1]) : s
}

const gap = String.raw`(?:\s|\\[,;:! ]|\\q?quad(?![A-Za-z]))*`
const length = (re: RegExp) => (rest: string) => re.exec(rest)?.[0].length ?? 0
const TO = length(/^\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])/)
const MAPS = length(/^\\(?:mapsto|longmapsto)(?![A-Za-z])/)
const COMMA = length(new RegExp(`^${gap},${gap}`))
const strip = (s: string) => s.replace(new RegExp(`^${gap}|${gap}$`, 'g'), '')

/** 丸括弧 1 組の中の文字の並び `(x,y,z)`、または 1 文字。ほかは null */
function letters(s: string): string[] | null {
  // 縦のベクトル \begin{pmatrix}x\\y\end{pmatrix}
  const column = /^\\begin\s*\{([pb])matrix\}(.*)\\end\s*\{\1matrix\}$/s.exec(s)
  if (column) return column[2].includes('&') ? null : letters(`(${column[2].split(/\\\\/).map((t) => t.trim()).filter(Boolean).join(',')})`)
  const m = /^(?:\\left\s*)?\(([^()]*?)(?:\\right\s*)?\)$/.exec(s)
  const names = (m ? m[1] : s).split(',').map((t) => t.trim())
  return names.every((t) => /^[A-Za-z](?:_(?:\d|\{\d+\}))?$/.test(t)) && new Set(names).size === names.length ? names : null
}

/**
 * 今までの変換が読めなかった行のうち、空間の間の写像 `T:A\to B,\ x\mapsto 式`（組 (x,y,z)・多項式・行列の空間。`T(x,y,z)=式` でも、式が無くても）→
 * `@spacemap(T;A;B;x,y,z;式)` と、空間を動く文 `\forall p,q\in V\,(…)` → `@spaceall(p,q;V;…)`。どちらでもなければ null
 */
export function spaceRow(latex: string, convert: (latex: string) => string): string | null {
  const s = strip(spaceNotation(latex))
  const forall = /^\\forall(?![A-Za-z])/.exec(s)
  if (forall) return statement(s, convert)
  const head = /^([A-Za-z](?:_(?:\w|\{\w+\}))?)\s*(?::|\\colon(?![A-Za-z]))/.exec(s)
  if (!head) return null
  const sides = cut(s.slice(head[0].length), TO, 1)
  if (sides.length !== 2) return null
  const [to, ...rest] = cut(sides[1], COMMA)
  const rule = rest.join(',')
  const name = convert(head[1]).trim()
  const spaces = [sides[0], to].map((t) => convert(strip(t)).trim())
  // 空間（か、空間の名前 1 つ）でない側があれば、今までの誤りの文のまま
  if (!spaces.every((t) => SPACE_TEXT.test(t))) return null
  // 規則の前のカンマが無い行・数から数への写像も、今までの案内のまま
  if (cut(sides[1], MAPS, 1).length > 1 && rest.length === 0 || spaces.every((t) => t === 'ℝ')) return null
  if (rest.length === 0) return `@spacemap(${name};${spaces.join(';')};;)`
  const maps = cut(rule, MAPS, 1)
  let vars: string[] | null = null
  let body = ''
  if (maps.length === 2) {
    vars = letters(quotient(spaces[0]) ? representative(maps[0]) : strip(maps[0]))
    body = maps[1]
  } else {
    // f([(x,y)])=… の角括弧は外す
    const plain = quotient(spaces[0]) ? rule.replace(/^([^=]*?\()\s*(?:\\left\s*)?\[\s*(?:\\left\s*)?\(?([^()[\]]*?)(?:\\right\s*)?\)?\s*(?:\\right\s*)?\](\s*(?:\\right\s*)?\)\s*=)/, '$1$2$3') : rule
    const call = new RegExp(String.raw`^${head[1].replace(/[{}]/g, '\\$&')}\s*((?:\\left\s*)?\([^()]*\))\s*=(.*)$`, 's').exec(strip(plain))
    vars = call ? letters(strip(call[1])) : null
    body = call ? call[2] : ''
  }
  if (!vars || !strip(body)) return null
  if (quotient(spaces[1])) body = representative(body)
  return `@spacemap(${name};${spaces.join(';')};${vars.map((v) => convert(v).trim()).join(',')};${convert(strip(body)).trim()})`
}

/** `\forall p,q\in V\ \forall c\in\mathbb R\ (…)` */
function statement(latex: string, convert: (latex: string) => string): string | null {
  const parts: string[] = []
  let s = latex
  for (;;) {
    const head = new RegExp(String.raw`^\\forall(?![A-Za-z])${gap}([A-Za-z](?:_\w)?(?:${gap},${gap}[A-Za-z](?:_\w)?)*)${gap}\\in(?![A-Za-z])`).exec(s)
    if (!head) return null
    const names = head[1].split(',').map(strip)
    const rest = s.slice(head[0].length)
    // 直交する行列の集まり O(n)・SO(n) は、部分空間でない（core/src/views/expansion/isotropy.rs が読む）
    if (/^\s*(?:S?O|\\(?:operatorname|mathrm)\s*\{\s*S?O\s*\})\s*(?:\\left\s*)?\(/.test(rest)) return null
    // 行列の群 GL_2(\mathbb R)・SL(2,\mathbb R) も部分空間でない（latex.ts の matrixGroupHead が読む）
    if (/^\s*(?:GL|SL|SO|O|\\(?:operatorname|mathrm)\s*\{\s*(?:GL|SL|SO|O)\s*\})\s*(?:_|(?:\\left\s*)?\()/.test(rest)) return null
    // 範囲の終わり: 次の ∀・コンマ・コロン・本文の括弧（\operatorname{polys}(…) の括弧は、範囲のもの）
    const space = /^\s*(?:\\operatorname\s*\{\w+\}\s*(?:\\left\s*)?\([^()]*\)|\\mathbb\s*(?:\{\s*\w\s*\}|\w)(?:\s*_\s*(?:\d|\{\d+\}))?(?:\s*\^\s*(?:\w|\{[^{}]*\}))?|M_\s*(?:\w|\{[^{}]*\})\s*(?:\\left\s*)?\([^()]*\)|[A-Z](?:_(?:\w|\{\w+\}))?)/.exec(rest)
    if (!space) return null
    parts.push(`${names.map((n) => convert(n).trim()).join(',')};${convert(strip(space[0])).trim()}`)
    s = strip(rest.slice(space[0].length).replace(new RegExp(`^${gap}[,:.]?`), ''))
    // 同じ ∀ の続き `p\in V,\ c\in\mathbb R\ (…)`
    if (/^[A-Za-z](?:_\w)?\s*\\in(?![A-Za-z])/.test(s) && /^[A-Za-z](?:_\w)?\s*\\in\s*(?:\\mathbb|\\operatorname|M_|[A-Z])[^=]*(?:\(|,|\\left)/.test(s)) s = `\\forall ${s}`
    if (!s.startsWith('\\forall')) break
  }
  if (!s) return null
  // 本文の全体を囲む括弧は外す
  const whole = /^(?:\\left\s*)?\((.*?)(?:\\right\s*)?\)$/s.exec(s)
  if (whole && cut(s, (r) => (/^[=<>,]/.test(r) ? 1 : 0)).length === 1) s = whole[1]
  return `@spaceall(${parts.join(';')};;${convert(strip(s)).trim()})`
}

/**
 * 1 文字のベクトルを渡す写像 `T:\mathbb R^2\to\mathbb R^3,\ v\mapsto Av` か。成分の数の違う直積になって、今までは読めなかった
 * （始域・終域のどちらかが $\mathbb R^n$、$n\ge2$）
 */
export function vectorMap(latex: string): boolean {
  if (!/\\(?:mapsto|longmapsto)(?![A-Za-z])/.test(latex)) return false
  const m = /^\s*[A-Za-z](?:_(?:\w|\{\w+\}))?\s*(?::|\\colon(?![A-Za-z]))(.*?)\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])(.*?),(?:\s|\\[,;:! ]|\\q?quad)*[A-Za-z]\s*\\(?:mapsto|longmapsto)/s.exec(latex)
  const power = /^(?:\s|\\[,;:! ])*\\mathbb\s*(?:\{\s*R\s*\}|R)\s*(?:\^\s*(?:\d|\{\s*\d+(?:\s*\\times\s*\d+)?\s*\}))?(?:\s|\\[,;:! ])*$/
  // 商空間 V/W から・V/W へ
  if (m && [m[1], m[2]].some((t) => /^(?:\s|\\[,;:! ])*(?:\\mathbb|[A-Z]).*\/\s*(?:[A-Z]|\\(?:ker|operatorname))/s.test(t))) return true
  const many = /\^\s*(?:[2-9]|\{\s*(?:[2-9]|\d\d|\d+\s*\\times))/
  return !!m && power.test(m[1]) && power.test(m[2]) && (many.test(m[1]) || many.test(m[2]))
}

const NAME_TEXT = String.raw`(?:([A-Za-z])(?:_?(\d+))?|(?:\{(\w+)\}|(theta|phi|psi|rho|sigma|tau|mu|nu)(?![A-Za-z]))(?:_(\d+))?)`
const COLUMN_HEAD = new RegExp(String.raw`^${NAME_TEXT}\s*⟦([^⟦⟧,]*;[^⟦⟧,]*)⟧\s*=(?!=)(.*)$`, 's')
const SPACE_MAP = new RegExp(String.raw`^@spacemap\(\s*${NAME_TEXT}\s*;`)
const SPACE_VALUE = new RegExp(String.raw`^${NAME_TEXT}\s*=\s*(?:@ker|@span|@class|Im(?![A-Za-z])|\{(?:polys|scalars|repr|Lambda)\}|\[\s*[A-Z][^\],]*\]|\S*\^\(-1\)\s*\(\()`)
/** 自分で決めた和・定数倍の行 `x⊕y=…`・`(x,y)⊕(u,v)=…`・`a⊙x=…` */
const OPERATION = /^(\([a-z](?:,\s*[a-z])*\)|[a-z])\s*([⊕⊙])\s*(\([a-z](?:,\s*[a-z])*\)|[a-z])\s*=(.*)$/s

/** 計算エンジンの文が、空間・写像を決める行なら、その名前（隠した行・まだ計算していない行を、定義としてほかの行へ渡すため）。ちがえば null */
export function spaceDefinition(text: string): string | null {
  const name = (m: RegExpExecArray) => (m[1] ?? m[3] ?? m[4]) + (m[2] ?? m[5] ?? '')
  const map = SPACE_MAP.exec(text)
  if (map) return name(map)
  const column = COLUMN_HEAD.exec(text)
  if (column) {
    // 違う文字だけの縦のベクトルで、右辺がその文字を使うもの（A⟦x;y⟧=⟦1;2⟧ は方程式）
    const letters = column[6].split(';').map((t) => t.trim())
    const plain = letters.every((t) => /^[A-Za-z](?:_?\d+)?$/.test(t)) && new Set(letters).size === letters.length
    return plain && letters.some((t) => column[7].includes(t)) ? name(column) : null
  }
  const operation = OPERATION.exec(text)
  if (operation) {
    const letters = `${operation[1]},${operation[3]}`.match(/[a-z]/g) ?? []
    return new Set(letters).size === letters.length && letters.some((t) => operation[4].includes(t)) ? operation[2] : null
  }
  const value = SPACE_VALUE.exec(text)
  // z = Im(…) は、高さの式
  return value && !/^[xyz]$/.test(name(value)) ? name(value) : null
}
