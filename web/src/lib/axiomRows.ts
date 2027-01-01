// 性質だけで決めた写像（文書 35 の DT3。core/src/axioms.rs）の行を、計算エンジン用の文の形だけで見分ける。
// D(au+bv,w)=aD(u,w)+bD(v,w)・D(u,v)=-D(v,u)・D(e_1,e_2)=1 は、何行も集まって 1 つの D を決める。だから、
// - 隠した行・まだ計算していない行も、ほかの行へ「定義の行」として渡す
// - 「D は式 1 ですでに定義されている」を出さない（同じ名前の行が並ぶのがふつう）
// 決めるのは計算エンジン。ここで多めに渡しても、計算エンジンは性質の行でなければ使わない。

import { ENGINE_NAMES } from './autoNames.ts'

/** 名前の呼び出し `D(`・`aD(`（a と D の積）・`f_1(`・`{phi}(`（前が @ なら命令。番号の付いた成分 `T_(ijk)` は呼び出しでない） */
const CALL = /(?<![A-Za-z@{_])(?:([A-Za-z]+)(?:_?(\d+))?|\{(\w+)\})\s*\(/g
/** 続けて書いて 1 つの名前の文字（計算エンジンの `written`）。ほかの続いた文字は、1 文字ずつの積 */
const LONG = new Set(['theta', 'phi', 'rho', 'sigma', 'tau', 'mu', 'nu', 'psi'])
const FUNCTIONS = new Set(ENGINE_NAMES)
/** 座標の名前は、写像の名前にしない */
const COORDINATES = new Set(['x', 'y', 'z'])

/** 頭の `@forall(…)` を外した文 */
function withoutForall(text: string): string {
  let t = text.trim()
  while (t.startsWith('@forall(')) {
    let depth = 0
    let k = t.indexOf('(')
    for (; k < t.length; k++) {
      if (t[k] === '(') depth++
      else if (t[k] === ')' && --depth === 0) break
    }
    t = t.slice(k + 1).replace(/^[\s,]+/, '')
  }
  return t
}

/** 括弧の外の `=` が 1 つだけの等式なら、左右 */
function sides(text: string): [string, string] | null {
  let depth = 0
  let at = -1
  for (let k = 0; k < text.length; k++) {
    const c = text[k]
    if ('([⟦⦃'.includes(c)) depth++
    else if (')]⟧⦄'.includes(c)) depth--
    else if (depth === 0 && c === '=') {
      if (at >= 0 || '<>'.includes(text[k - 1] ?? '')) return null
      at = k
    } else if (depth === 0 && /[<>≠∈∉⇔⇒⇐∧∨¬∼,]/.test(c)) return null
  }
  return at < 0 ? null : [text.slice(0, at), text.slice(at + 1)]
}

interface Call {
  name: string
  args: string
}

/** 写像の宣言 `f:X→Y`・`f_1:[0,1]→ℝ` */
const MAP = /^\s*(?:([A-Za-z])_?(\d*)|\{(\w+)\})\s*:(?!⇔)[^=⇔↦]*→[^=⇔↦]*$/

/** 値を並べた行 `f(1)=0,f(2)=1`（引数は文字 1 つでないもの）の名前。ちがえば null */
function valueList(text: string): string | null {
  const parts: string[] = []
  let depth = 0
  let from = 0
  for (let k = 0; k <= text.length; k++) {
    const c = text[k]
    if (c !== undefined && '([⟦⦃'.includes(c)) depth++
    else if (c !== undefined && ')]⟧⦄'.includes(c)) depth--
    if (c === undefined || (c === ',' && depth === 0)) {
      parts.push(text.slice(from, k).trim())
      from = k + 1
    }
  }
  const names = parts.map((p) => /^(?:([A-Za-z])_?(\d*)|\{(\w+)\})\((?![A-Za-z]\))[^=]*\)=[^=]+$/.exec(p)).map((m) => (m ? (m[3] ?? m[1] + m[2]) : null))
  return names.every((n) => n !== null && n === names[0]) ? names[0] : null
}

/** 写像の宣言の行 `f:X→Y`（文書 42 の ST3）が決める名前。ちがえば null */
export function declaredMap(text: string | null): string | null {
  // 終域が ℝ の f:X→ℝ は、大きさの形 @mapdecl(f;X;1) で届く（X は集合の名前）
  const m = text === null ? null : (MAP.exec(text) ?? /^\s*@mapdecl\((?:([A-Za-z])_?(\d*)|\{(\w+)\});\s*[A-Z]\s*;\s*\d+\s*\)\s*$/.exec(text))
  return m ? (m[3] ?? m[1] + m[2]) : null
}

/**
 * 宣言した写像の名前 → 決まりの行 `f(x)=…`・`f(1)=2` の文をつないだもの。宣言より後に決まりを書いても、
 * 宣言の行を計算し直せるように（決まりの無いうちに計算した宣言の行は、f を使ったとは答えない）
 */
export function mapRules(sources: readonly (string | null)[]): Record<string, string> {
  const out: Record<string, string> = {}
  for (const s of sources) {
    const name = declaredMap(s)
    if (name !== null) out[name] = ''
  }
  for (const s of sources) {
    const m = /^\s*(?:([A-Za-z])_?(\d*)|\{(\w+)\})\s*\([^=]*\)\s*=/.exec(s ?? '')
    const name = m && (m[3] ?? m[1] + m[2])
    if (name && name in out) out[name] += `${s}\n`
  }
  return out
}

/** 文の中の呼び出しと、その引数の文 */
function calls(text: string): Call[] {
  return [...text.matchAll(CALL)].flatMap((m) => {
    const word = m[1] ?? ''
    if (word.length > 1 && !LONG.has(word) && FUNCTIONS.has(word)) return []
    const letter = LONG.has(word) ? word : word.slice(-1)
    const from = m.index + m[0].length
    let depth = 1
    let k = from
    for (; k < text.length && depth > 0; k++) depth += text[k] === '(' ? 1 : text[k] === ')' ? -1 : 0
    return { name: m[3] ?? letter + (m[2] ?? ''), args: text.slice(from, k - 1) }
  })
}

const PLAIN = /^(?:[A-Za-z](?:_?\d+)?|\{\w+\}(?:_\d+)?)$/
const UNIT = /^(?:e_?\d+|\{vec_e\}_?\d+)$/

/**
 * 行ごとの、性質の行が決める写像の名前（ちがう行は null）。`sources` は計算エンジン用の文（変換できない行は null）。
 * `taken` は、ほかの行かスライダーが決めた名前
 */
export function axiomNames(sources: readonly (string | null)[], taken: ReadonlySet<string>): (string | null)[] {
  // 早い帰り道: 等式の無い一覧
  const declaredMaps = new Set<string>()
  const rows = sources.map((s) => {
    if (s === null) return null
    const declared = /^@mapdecl\((?:([A-Za-z])_?(\d*)|\{(\w+)\});/.exec(s.trim())
    if (declared) return { name: declared[3] ?? declared[1] + declared[2] }
    // 集合の間の写像の宣言 f:X→Y（文書 42 の ST3）は、f を使うほかの行（逆像・合成）も読む
    const map = MAP.exec(s)
    if (map) {
      const name = map[3] ?? map[1] + map[2]
      declaredMaps.add(name)
      return { name }
    }
    if (!s.includes('=') || !s.includes('(')) return null
    // 像が交わらない f(A)∩f(B)=∅ は、f の性質でなく、集合 A・B の文
    if (/^[A-Za-z]\([A-Z]\)∩[A-Za-z]\([A-Z]\)=∅$/.test(s.replace(/\s+/g, ''))) return null
    // 値を並べた行 f(1)=0,f(2)=1（写像の表。宣言があるときだけ使う）
    const table = valueList(s)
    const parts = sides(withoutForall(s))
    if (parts === null) return table === null ? null : { left: [], right: [], head: '', table }
    const [left, right] = parts.map(calls)
    return left.length + right.length === 0 ? null : { left, right, head: parts[0].trim(), table }
  })
  /** 式で決めた行 `D(u,v)=u_1v_2-…`（引数が違う文字で、右辺に自分がいない）の名前 */
  const formulas = new Set<string>()
  const candidates = new Set<string>()
  for (const r of rows) {
    if (r === null || r.name !== undefined) continue
    const all = [...r.left, ...r.right]
    const first = r.left[0]
    const own = first && /^(?:[A-Za-z](?:_?\d+)?|[a-z]{2,}|\{\w+\})\s*\(/.test(r.head) && r.head.endsWith(')') && r.left.length === 1
    if (own && !r.right.some((c) => c.name === first.name)) {
      const list = first.args.split(',').map((a) => a.trim())
      if (list.every((a) => PLAIN.test(a) && !UNIT.test(a) && !taken.has(a.replace(/[_{}]/g, ''))) && new Set(list).size === list.length) {
        formulas.add(first.name)
        continue
      }
    }
    for (const c of all) {
      const list = c.args.split(',').map((a) => a.trim())
      const twice = new Set(list).size < list.length
      if (twice || all.filter((d) => d.name === c.name).length > 1) candidates.add(c.name)
    }
  }
  // 位数 ord と、整数の条件 gcd(m,n)=1 の下の φ・σ・τ・μ は、決めていない写像でなく、決まった関数
  const whole = sources.some((s) => s !== null && /^\s*gcd\s*\([^()]*\)\s*=\s*1\s*$|^[^=]*∈\s*(?:ℕ|ℤ|\{(?:vec|bb)_P\})\s*$|^\s*isprime/.test(s))
  const known = (n: string) => n === 'ord' || (whole && /^(?:phi|sigma|tau|mu)$/.test(n))
  const open = (n: string) => candidates.has(n) && !formulas.has(n) && !taken.has(n) && !COORDINATES.has(n) && !known(n)
  return rows.map((r) => {
    if (r === null) return null
    if (r.name !== undefined) return r.name
    if (r.table && declaredMaps.has(r.table) && !formulas.has(r.table)) return r.table
    return r.left.find((c) => open(c.name))?.name ?? null
  })
}
