/**
 * 外積代数の行（文書 40）のうち、ほかの行が使うもの: 行ごとの名前。計算の前・隠したまま開いた行でも、計算エンジンに定義の行として渡すため。
 * 計算エンジンの読み（core/src/exterior/read.rs の `multiplier`・`definition`・`rules`）と同じ見分けを、字の形だけでする。
 *
 * | 行 | 名前 |
 * |---|---|
 * | `T(e_1)∧T(e_2)=D(T) e_1∧e_2` | D（倍率を決める行） |
 * | `T(e_1)=3e_1+e_2`・`T(e_2)=…` | T（何行かで 1 つ） |
 * | `g(u∧v)=f(u,v)` | g |
 * | `e_(i)^(2)=0`・`e_(i)e_(j)=-e_(j)e_(i)` | e（積の決まり。何行かで 1 つ） |
 * | `V=ℝ^(4)`・`V=ℝ^(n)`（外積の行があるとき） | V |
 * | `B={Lambda}^(2)A`・`C=A^(@gauss(2))`（外積の行がある一覧で） | B・C（ほかの行には行列として渡る） |
 * | `e^(i)(e_(j))=@cdiff(ij)` | e（ほかの行の e^1 を、双対の基底と読む） |
 * | `{alpha}=2e^(1)-e^(3)`（双対の基底の行 `e^(i)(e_(j))=…` がある一覧で） | alpha |
 * | `{xi}=2e_1∧e_3`・`V={vec_F}_2^(3)`・`I={ideal}(…)`・`E=T(V)/I` | 左辺 |
 */
const NAME = String.raw`(?:[A-Za-z](?:_?\d+)?|\{\w+\}(?:_\d+)?)`
const UNIT = String.raw`(?:e_?\d+|\{vec_e\}_?\d+)`

const plain = (name: string) => name.replace(/^\{(\w+)\}/, '$1').replace(/_(?=\d+$)/, '')

/** 括弧の外の `=` が 1 つの行の、左右 */
function sides(text: string): [string, string] | null {
  let depth = 0
  let at = -1
  for (let i = 0; i < text.length; i++) {
    if ('([⟦⦃'.includes(text[i])) depth++
    else if (')]⟧⦄'.includes(text[i])) depth--
    else if (depth === 0 && '<>≤≥≠∈∉'.includes(text[i])) return null
    else if (depth === 0 && text[i] === '=') {
      if (at >= 0) return null
      at = i
    }
  }
  return at < 0 ? null : [text.slice(0, at).trim(), text.slice(at + 1).trim()]
}

/** 4 次元以上か、次元が文字の空間の名前 `V=ℝ^(4)`・`V=ℝ^(n)`。外積の行があるときだけ、空間として読む */
const SPACE = /^\s*[ℝℚℂ]\s*\^\s*\(?\s*(?:[4-9]|\d{2,}|[a-z])\s*\)?\s*$/

/** 空間の名前の行を読むために一緒に渡す、外積の行（計算エンジンは、ほかに外積の行があるかで読みを決める）。無ければ null */
export function exteriorContext(sources: readonly (string | null)[]): string | null {
  return sources.find((s) => s !== null && (/\{Lambda\}|@wedgepow/.test(s) || (s.includes('∧') && !/[<>≤≥]/.test(s) && new RegExp(`@forall|${UNIT}`).test(s)))) ?? null
}

/** `taken` は、スライダーか、値の行（行列・ベクトル）が決めた名前。ちがう行は null */
export function exteriorNames(sources: readonly (string | null)[], taken: ReadonlySet<string>): (string | null)[] {
  if (!sources.some((s) => s !== null && /[∧⊗]|\{Lambda\}|\(\s*e_|\{vec_e\}|\{vec_F\}_|\{ideal\}|e_\(/.test(s))) return sources.map(() => null)
  const rows = sources.map((s) => (s === null ? null : sides(s)))
  /** 1 つの文字の関数 `D(a)=…` の、名前 → 文字 */
  const functions = new Map<string, string>()
  for (const r of rows) {
    const m = r && new RegExp(`^(${NAME})\\s*\\(\\s*(${NAME})\\s*\\)$`).exec(r[0])
    if (m && !functions.has(plain(m[1]))) functions.set(plain(m[1]), plain(m[2]))
  }
  const multipliers = new Set<string>()
  const context = exteriorContext(sources) !== null
  /** 双対の基底の行 e^i(e_j)=δ_ij があるか */
  const paired = (s: string | null) => s !== null && /^\s*e\s*\^\s*\(\s*\w+\s*\)\s*\(\s*e_/.test(s)
  const dual = sources.some(paired)
  return rows.map((r, k) => {
    if (r === null) return null
    // 双対の基底の行は、ほかの行の e^1 の読みを決める
    if (paired(sources[k])) return 'e'
    // 共役の書き方で届く \bar f の、関数の名前の字は見ない
    const text = (sources[k] ?? '').replace(/conj\s*\(/g, '(')
    // 倍率を決める行
    // （`f(x)=x∧x` は、いつもの関数の定義）
    if (/∧|\{Lambda\}/.test(text) && !/[⦃@]/.test(text) && !new RegExp(`^${NAME}\\s*\\(\\s*${NAME}(?:\\s*,\\s*${NAME})*\\s*\\)$`).test(r[0])) {
      for (const m of text.matchAll(new RegExp(`(${NAME})\\s*\\(\\s*(${NAME})\\s*\\)`, 'g'))) {
        const [d, t] = [plain(m[1]), plain(m[2])]
        const count = (n: string) => [...text.matchAll(new RegExp(NAME, 'g'))].filter((x) => plain(x[0]) === n).length
        const own = functions.get(d)
        if (d === t || taken.has(d) || /^(?:T|x|y|z|Lambda|e\d*)$/.test(d) || /^e\d+$/.test(t) || count(d) !== 1 || count(t) < 2) continue
        // `D(a)=2a` で決めた関数は別。`D(T)=ad-bc` は、値を確かめる行
        if (own !== undefined && own !== t && !functions.has(own) && !taken.has(own)) continue
        // 倍率を決めるのは初めの 1 行
        if (multipliers.has(d)) return null
        multipliers.add(d)
        return d
      }
    }
    // 基本のベクトルの行き先
    const image = new RegExp(`^(${NAME})\\s*\\(\\s*${UNIT}\\s*\\)$`).exec(r[0])
    if (image && !taken.has(plain(image[1])) && !/^-?[\d.]+$/.test(r[1])) return plain(image[1])
    // 交代な写像から決まる写像
    const induced = new RegExp(`^(${NAME})\\s*\\(\\s*${NAME}(?:\\s*∧\\s*${NAME})+\\s*\\)$`).exec(r[0])
    if (induced && /\(/.test(r[1])) return plain(induced[1])
    // 積の決まり
    if (/^[\s\de_()ijkl^+\-*]+$/.test(text.replace(/=/g, '')) && /e_\(|e_\d/.test(r[0]) && /\)\s*e_|\d\s*e_\d|\^\(\d+\)/.test(text)) return 'e'
    // 描けない次元の空間
    if (context && SPACE.test(r[1]) && /^[A-Z]$/.test(r[0])) return r[0]
    // 外積の元・空間・イデアル
    const value = new RegExp(`^(${NAME})$`).exec(r[0])
    if (value && !/^(?:x|y|z)$/.test(value[1]) && /(?:^|[^A-Za-z{_])e_\d|\{vec_e\}|\{vec_F\}_|\{ideal\}|\{freealgebra\}|T\([A-Z]\)\/|\{Lambda\}\s*\^|[A-Z]\s*\^\s*\(\s*@gauss\(/.test(r[1])) return plain(value[1])
    if (value && dual && !/^(?:x|y|z)$/.test(value[1]) && /(?:^|[^A-Za-z{_])e\s*\^\s*\(\s*[1-9]\d*\s*\)/.test(r[1])) return plain(value[1])
    return null
  })
}
