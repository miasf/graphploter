// 数の集合の商の書き方のうち、今までの変換が読めなかったものだけ（担当 nq1）。読み分けと計算は、計算エンジンの core/src/views/quotient/sheet.rs がする。
//
// | 書き方 | 計算エンジンの文 |
// |---|---|
// | f:\mathbb Z/7\mathbb Z\to\mathbb Z/7\mathbb Z,\ f([a])=[5a]・[a]\mapsto[5a] | @quotmap(f;ℤ/7ℤ;ℤ/7ℤ;[a];[5a]) |
// | 式の中の類 8[\frac38]_{\mathbb Q/\mathbb Z}・[3]_{12} | 8[((3)/(8))]_(ℚ/ℤ)・[3]_(12) |
// | \langle6,10,15\rangle_{\mathbb Z} | @zspan(6,10,15) |
// | \mathbb{CP}^1・\mathbb P^1(\mathbb C) | ℂP^(1) |
// | \varphi:\mathbb R\to(-1,1),\ \varphi(x)=\tanh x（ギリシャ文字の名前） | 英字の名前と同じ行 |

const SPACE = String.raw`(?:\s|\\[,;:! ]|\\q?quad(?![A-Za-z]))*`
const GREEK = String.raw`\\(?:varphi|phi|psi|chi|rho|sigma|tau|pi|theta|eta|lambda|mu|alpha|beta|gamma|delta|Phi|Psi|Theta|Lambda|Gamma|Delta)(?![A-Za-z])`
const HEAD = new RegExp(String.raw`^${SPACE}([A-Za-z]|${GREEK})${SPACE}(?::|\\colon(?![A-Za-z]))(.+)$`, 's')
const ARROW = /\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])/
const MAPS = /\\(?:long)?mapsto(?![A-Za-z])/

/** 括弧の外の `at`（初めの 1 つ。無ければ -1） */
function outside(s: string, at: RegExp): number {
  let depth = 0
  for (let k = 0; k < s.length; k++) {
    if (depth === 0) {
      const m = at.exec(s.slice(k))
      if (m && m.index === 0) return k
    }
    if (s[k] === '\\') {
      const word = /^\\([A-Za-z]+|.)/s.exec(s.slice(k))?.[1] ?? ''
      if (word === '{' || word === 'lbrace') depth++
      else if (word === '}' || word === 'rbrace') depth--
      k += word.length
    } else if ('([{'.includes(s[k])) depth++
    else if (')]}'.includes(s[k])) depth--
  }
  return -1
}

/** 開き括弧 `s[at]` に対応する閉じ括弧の位置（無ければ -1） */
function closing(s: string, at: number): number {
  let depth = 0
  for (let k = at; k < s.length; k++) {
    if (s[k] === '\\') {
      const word = /^\\([A-Za-z]+|.)/s.exec(s.slice(k))?.[1] ?? ''
      if (word === '{' || word === 'lbrace') depth++
      else if (word === '}' || word === 'rbrace') depth--
      k += word.length
    } else if ('([{'.includes(s[k])) depth++
    else if (')]}'.includes(s[k]) && --depth === 0) return k
  }
  return -1
}

/** 数の集合とその商・射影空間・S^1 の文か（ベクトル空間の商 ℝ^2/W・置換の群は、ちがう） */
function space(text: string): boolean {
  const t = text.replace(/\s+/g, '')
  return t === 'S^(1)' || (/^\(*[ℝℂℤℚ]/.test(t) && !/[=∈∣⇔]/.test(t) && !/\/.*[A-Z]/.test(t))
}

const divided = (text: string) => /\/|ℂP\^|^\s*S\^\(1\)\s*$/.test(text)

/** `\mathbb{CP}`・`\mathbb P^n(\mathbb C)` を `\mathbb{C}P` に */
export function projective(latex: string): string {
  return latex
    .replace(/\\mathbb\s*\{\s*CP\s*\}/g, '\\mathbb{C}P')
    .replace(/\\mathbb\s*(?:\{\s*P\s*\}|P(?![A-Za-z]))\s*\^\s*(\{\s*\d+\s*\}|\d)\s*(?:\\left\s*)?\(\s*\\mathbb\s*(?:\{\s*C\s*\}|C)\s*(?:\\right\s*)?\)/g, '\\mathbb{C}P^$1')
}

/** 引数の角括弧 `[x,y]`・`[(x,y)]`・`[z:w]`・`x` の文 */
function argument(latex: string, convert: (t: string) => string): string | null {
  const t = latex.trim().replace(/^\\left\s*/, '').replace(/\\right\s*(?=[\])]$)/, '').trim()
  if (/^\[/.test(t) && closing(t, 0) === t.length - 1) return `[${convert(t.slice(1, -1)).trim()}]`
  const one = /^\(/.test(t) && closing(t, 0) === t.length - 1 ? t.slice(1, -1) : t
  return /^(?:[A-Za-z]|\\[A-Za-z]+)(?:\s*,\s*(?:[A-Za-z]|\\[A-Za-z]+))*$/.test(one.trim()) ? convert(t).trim() : null
}

/**
 * 商の間の写像の宣言と規則の行 → `@quotmap(名前;始まり;行き先;引数;値)`。
 * 始まりか行き先が数の集合の商（か $S^1$・射影空間）のときだけ。角括弧の無い `x\mapsto2x` の、有限の群どうしは今までの道（null）
 */
export function quotientMapRow(latex: string, convert: (t: string) => string, named = false): string | null {
  if (!ARROW.test(latex) || !(named || /\\mathbb|S\s*\^/.test(latex))) return null
  const head = HEAD.exec(latex)
  if (!head) return null
  const [name, rest] = [head[1], head[2]]
  const arrow = outside(rest, ARROW)
  if (arrow < 0) return null
  const after = rest.slice(arrow).replace(ARROW, '')
  const comma = outside(after, /^,/)
  if (comma < 0) return null
  const rule = after.slice(comma + 1).replace(new RegExp(`^${SPACE}`), '').replace(new RegExp(`${SPACE}$`), '')
  let from: string
  let to: string
  try {
    ;[from, to] = [convert(rest.slice(0, arrow)).trim(), convert(after.slice(0, comma)).trim()]
  } catch {
    return null
  }
  // 名前つきの商 T=ℝ/ℤ の間の写像は、ほかに読み方の無いときだけ（何の名前かは、計算エンジンが一覧から決める）
  const known = (t: string) => space(t) || (named && /^[A-Z]$/.test(t))
  if (!known(from) || !known(to) || !(divided(from) || divided(to) || (named && /\[/.test(rule)))) return null
  const maps = outside(rule, MAPS)
  let args: string | null
  let body: string
  if (maps >= 0) {
    const left = rule.slice(0, maps)
    const finite = (t: string) => /^[ℤ\d()^×/\s]+$|^ℤ\/\w+ℤ$/.test(t)
    if (!/\[/.test(rule) && finite(from) && finite(to)) return null
    args = argument(left, convert)
    body = rule.slice(maps).replace(MAPS, '')
  } else {
    const own = rule.startsWith(name) ? rule.slice(name.length).replace(/^\s*(?:\\left\s*)?/, '') : ''
    if (!own.startsWith('(')) return null
    const end = closing(own, 0)
    const tail = own.slice(end + 1).trim()
    if (end < 0 || !tail.startsWith('=')) return null
    args = argument(own.slice(1, end).replace(/\\right\s*$/, ''), convert)
    body = tail.slice(1)
  }
  if (args === null || body.trim() === '') return null
  return `@quotmap(${convert(name).trim()};${from};${to};${args};${convert(body).trim()})`
}

/** 2 つの商が同じ形か `\\mathbb R^2/\\mathbb Z^2\\cong S^1\\times S^1`: 両側を別々に変換する（並べると、冪 ℤ^2 が直積に開いて割る所が変わるため）。商でなければ null */
export function alikeRow(latex: string, convert: (t: string) => string): string | null {
  const at = outside(latex, /\\cong(?![A-Za-z])/)
  if (at < 0) return null
  const [left, right] = [latex.slice(0, at), latex.slice(at).replace(/\\cong(?![A-Za-z])/, '')]
  if (outside(right, /\\cong(?![A-Za-z])/) >= 0) return null
  try {
    const [a, b] = [convert(left).trim(), convert(right).trim()]
    const shape = (t: string) => space(t) || /^S\^\(\d\)(?:×S\^\(\d\))?$/.test(t.replace(/\s+/g, ''))
    return shape(a) && shape(b) && /[ℝℂS]/.test(a + b) && (/\//.test(a + b) || /ℂP/.test(a + b)) ? `${a}≅${b}` : null
  } catch {
    return null
  }
}

const LEFT = /(?:\\left\s*)?(?:\[|\\lbrack(?![A-Za-z]))/y

/** 下付きの商のある類を、いったん 1 つの文字に替える */
function classes(latex: string, convert: (t: string) => string, kept: string[]): string {
  let out = ''
  let k = 0
  while (k < latex.length) {
    LEFT.lastIndex = k
    const open = LEFT.exec(latex)
    if (!open || open.index !== k) {
      const word = latex[k] === '\\' ? (/^\\(?:[A-Za-z]+|.)/s.exec(latex.slice(k))?.[0] ?? '\\') : latex[k]
      out += word
      k += word.length
      continue
    }
    const inside = k + open[0].length
    const plain = `[${latex.slice(inside).replace(/\\rbrack(?![A-Za-z])/g, ']')}`
    const end = closing(plain, 0)
    const inner = end < 0 ? '' : plain.slice(1, end).replace(/\\right\s*$/, '')
    const low = end < 0 ? null : /^\s*_\s*/.exec(plain.slice(end + 1))
    let done = false
    if (low && inner.trim() !== '' && !/\\rbrack/.test(latex)) {
      const at = end + 1 + low[0].length
      const stop = plain[at] === '{' ? closing(plain, at) : at
      const sub = plain[at] === '{' ? plain.slice(at + 1, stop) : plain[at]
      // 文字の式 1 つだけの行 [x^2]_3 は、評価の角括弧の上端の書き忘れかもしれないので、今までどおり断って案内する（法 0 も）
      const lone = latex.slice(0, k).trim() === '' && plain.slice(stop + 1).trim() === '' && /[A-Za-z]/.test(inner.replace(/\\[A-Za-z]+/g, ''))
      const number = /^\s*0*[1-9]\d*\s*$/.test(sub) && !lone
      // 評価の角括弧 [F]_0^1 と区別する: 同じ法の、上付きの無い類がほかにあるときだけ、数の上付きをべきと読む
      const raised = number && /^\s*\^\s*(?:\{\s*)?\d/.test(plain.slice(stop + 1))
      const same = new RegExp(String.raw`\]\s*_\s*(?:\{\s*)?${sub.trim()}(?!\d)(?:\s*\})?(?!\s*[\^\d}])`)
      if (stop > 0 && (number || /\\mathbb/.test(sub)) && !(raised && !same.test(latex))) {
        const text = convert(sub).trim()
        if (number || (space(text) && divided(text))) {
          kept.push(`[${convert(inner).trim()}]_(${text})`)
          out += ` Q_{${9070 + kept.length}} `
          k = inside + stop
          done = true
        }
      }
    }
    if (!done) {
      out += open[0]
      k = inside
    }
  }
  return out
}

/** ほかの変換で読めなかった行の、商の書き方を直して読む（直す所が無ければ null） */
export function quotientNotation(latex: string, convert: (t: string) => string): string | null {
  const map = quotientMapRow(latex, convert, true)
  if (map !== null) return map
  const kept: string[] = []
  let now = latex
  now = now.replace(/(?:\\left\s*)?\\langle(?![A-Za-z])((?:(?!\\langle|\\rangle).)*?)(?:\\right\s*)?\\rangle\s*_\s*(?:\{\s*\\mathbb\s*(?:\{\s*Z\s*\}|Z)\s*\}|\\mathbb\s*(?:\{\s*Z\s*\}|Z))/gs, (_, inner: string) => `\\operatorname{zspan}\\left(${inner}\\right)`)
  now = classes(now, convert, kept)
  // ギリシャ文字の名前の写像の行は、英字の名前の行と同じ
  const greek = new RegExp(String.raw`^${SPACE}(${GREEK})${SPACE}(?=(?::|\\colon(?![A-Za-z])))`).exec(now)
  if (greek && ARROW.test(now)) {
    const letter = [...'fghFGHuvUV'].find((c) => !new RegExp(`(?<!\\\\[A-Za-z]*)${c}`).test(now))
    if (letter) {
      const own = convert(greek[1]).trim()
      const text = convert(now.slice(greek[0].length).replace(/^/, letter).split(greek[1]).join(` ${letter} `).replace(new RegExp(`^\\s*${letter}\\s*`), letter))
      const name = /^\{/.test(own) || own.length === 1 ? own : `{${own}}`
      return text.replace(new RegExp(`(?<![A-Za-z{])${letter}(?![A-Za-z}])`, 'g'), name)
    }
  }
  if (now === latex) return null
  const text = convert(now).replace(/\{zspan\}\s*\(/g, '@zspan(')
  return text.replace(/ *Q_(?:(9[0-9]{3})|[(](9[0-9]{3})[)]) */g, (_, a?: string, b?: string) => ` ${kept[Number(a ?? b) - 9071]} `).trim()
}

/** 写像の宣言の行 `@quotmap(f;…)` が決める名前（計算エンジンの文から） */
export function quotientDefinition(text: string): string | null {
  return /^@quotmap\(\s*\{?(\w+)\}?\s*;/.exec(text.trim())?.[1] ?? null
}

/** 商の写像の規則の行 F([x,y])=…（1 つの類の `f([a])=…` は views/quotientRows.ts の DESCENT） */
const RULE = /^\s*(?:[A-Za-z]|\{\w+\}|phi|psi|theta|rho|sigma|tau)\s*\(\s*\[[^\]=]*\]\s*\)\s*=[^=]+$/
/** 組の類の演算の決まり [(a,b)]+[(c,d)]=[(a+c,b+d)] */
const LAW = /^[\s+\-*·()/]*(?:@gauss\(\([a-z],[a-z]\)\)[\s+\-*·()/]*){1,2}=\s*@gauss\(\([^=]*\)\)\s*$/

/** 名前は付かないが、ほかの行の [a]・f([a]) の読み方を決める行か（計算エンジンの文から） */
export function settlesClasses(text: string): boolean {
  return RULE.test(text) || LAW.test(text) || (divided(text) && space(text) && !/^\s*S/.test(text))
}
