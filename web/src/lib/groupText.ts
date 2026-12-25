// 有限の群の行（文書 42 の ST5。計算エンジンの core/src/groups.rs）の、写像の宣言の文と、行が決める名前。

const ARROW = String.raw`\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])`
const SPACE = String.raw`(?:\s|\\[,;:! ])*`
/** 写像の名前: 英字 1 つか、ギリシャ文字 */
const NAME = String.raw`([A-Za-z]|\\(?:varphi|phi|psi|chi|rho|sigma|tau|pi|theta|eta|lambda|mu|alpha|beta|gamma|delta)(?![A-Za-z]))`
const MAP = new RegExp(String.raw`^${SPACE}${NAME}${SPACE}(?::|\\colon(?![A-Za-z]))(.+?)${ARROW}(.+)$`, 's')

/** 有限の群の書き方か（名前だけの G は `letter`） */
const RESIDUES = /\/\s*(?:\(?\s*\w+\s*\)?|\{\s*\w+\s*\})\s*\\(?:mathbb\s*\{?\s*Z|Z(?![A-Za-z]))/
const group = (t: string) => RESIDUES.test(t) || /^[\s{]*(?:S|A|D|Q|V|\\mathfrak\s*\{?S\}?)_(?:\w|\{\w+\})/.test(t) || /^\s*(?:\\left)?\\\{\s*(?:\\pm\s*1|1\s*,\s*-\s*1|-\s*1\s*,\s*1)\s*(?:\\right)?\\\}\s*$/.test(t)
const letter = (t: string) => /^\s*[A-Z](?:_(?:\w|\{\w+\}))?\s*$/.test(t)
const trim = (t: string) => t.replace(new RegExp(String.raw`^${SPACE}|${SPACE}$`, 'g'), '')

/**
 * 有限の群の間の写像の宣言 `f:\mathbb Z/6\mathbb Z\to\mathbb Z/6\mathbb Z` → `@groupmap(f;ℤ/6ℤ;ℤ/6ℤ)`。
 * 名前がギリシャ文字か、置換の群が出てくるなら、`, x\mapsto 式` の付いた行も → `@groupmap(f;A;B;x;式)`（ほかは今までの矢印の行のまま）。ちがえば null
 */
export function groupMapRow(latex: string, convert: (latex: string) => string): string | null {
  const m = MAP.exec(latex)
  if (!m) return null
  const name = m[1]
  const maps = /^(.*?),((?:(?!\\(?:long)?mapsto).)*)\\(?:long)?mapsto(?![A-Za-z])(.+)$/s.exec(m[3])
  const [from, to] = [trim(m[2]), trim(maps ? maps[1] : m[3])]
  const fits = (t: string) => group(t) || letter(t)
  if (!fits(from) || !fits(to)) return null
  const greek = name.startsWith('\\')
  // 英字の名前と、群の名前だけの宣言は、今までの文 f:G→K のまま
  if (!greek && letter(from) && letter(to)) return null
  if (maps && !greek && !/[SADQV]_/.test(from + to)) return null
  const text = (t: string) => convert(t).trim()
  const head = `@groupmap(${text(name)};${text(from)};${text(to)}`
  if (!maps) return `${head})`
  const vars = trim(maps[2]).replace(/^(?:\\left)?\(|(?:\\right)?\)$/g, '')
  return `${head};${vars.split(',').map(text).join(',')};${text(trim(maps[3]))})`
}

const LETTER = String.raw`([A-Z])(?:_(\d+))?`
const SIDE = String.raw`(?:[A-Z](?:_\d+)?|\{frak_S\}_\d+|[SAD]_\(\w\)|ℤ\/\w+ℤ|\(ℤ\/\w+ℤ\)\^\(×\))`
const INSIDE = new RegExp(String.raw`^${LETTER}\s*(?:<=|⊆|⊴)\s*${SIDE}$`)
/** 群の言葉で決めた名前 H=⟨4⟩・N=[G,G]・K=ker f・Q=G/N・G=D_4 */
const MADE = new RegExp(
  String.raw`^([A-Za-z]|\{\w+\}|sigma|tau|rho|phi)(?:_(\d+))?\s*=\s*(?:@gen\(|@dot\(|@ker\s|Im\s|\{(?:Sub|Orb|Stab|Fix|ord)(?:_\w+)?\}\s*\(|Z\(\s*${SIDE}\s*\)|[CN]_\(\w+\)\(|\[\s*${SIDE}\s*[,:]\s*${SIDE}\s*\]|(?:[ADS]_(?:\d+|\(\w\))|Q_8|V_4)\s*(?:$|[×/])|ℤ\/\w+ℤ\s*[×/]\s*${SIDE}|\(ℤ\/\w+ℤ\)\^\(×\)|\(?⦃[^⦄]*\(\d+(?: \d+)+\))`,
)

/** 行が決める名前（core/src/groups.rs の `defines` と同じ字）。群の行でなければ null */
export function groupDefinition(text: string): string | null {
  const t = text.trim()
  const inside = INSIDE.exec(t)
  if (inside) return `${inside[1]}${inside[2] ?? ''}≤`
  // 名前だけの宣言 f:G→K は、G・K が群かどうかを計算エンジンが決めてから
  const map = /^@groupmap\(\{?(\w+)\}?\s*;/.exec(t)
  if (map) return `${map[1]}→`
  if (/^@op\(sign;/.test(t)) return 'sgn→'
  if (/^[^=]+↷[^=]+$/.test(t)) return '↷'
  // 作用の決め方 g·x = …（右辺に g と x の両方があるもの）
  const rule = /^(?:([a-z])|\{?(sigma|tau|rho)\}?)\s*\*\s*(?:([a-zA-Z])|\(([^()]*)\))\s*=(.+)$/s.exec(t)
  if (rule) {
    const [g, x] = [rule[1] ?? rule[2], rule[3] ?? rule[4].split(',')[0].trim()]
    return rule[5].includes(g) && rule[5].includes(x) ? `${g}·` : null
  }
  const made = MADE.exec(t)
  return made && !/^[xyzw]$/.test(made[1]) ? made[1].replace(/[{}]/g, '') + (made[2] ?? '') : null
}
