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
 * | `{alpha}=2e^(1)-e^(3)`（双対の基底を使う一覧で。[`dualNames`]） | alpha |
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
  const direct = sources.find((s) => s !== null && (/\{Lambda\}|@wedgepow/.test(s) || (s.includes('∧') && !/[<>≤≥]/.test(s) && new RegExp(`@forall|${UNIT}`).test(s))))
  if (direct) return direct
  // `u=3e_1+e_2` のように基本のベクトルで決めた名前どうしの u∧v（u の行だけでは e_1 が読めない）
  const vectors = new Set(sources.flatMap((s) => { const r = s === null || s.includes('∧') ? null : sides(s); return r && new RegExp(`^${NAME}$`).test(r[0]) && new RegExp(UNIT).test(r[1]) ? [plain(r[0])] : [] }))
  if (vectors.size === 0) return null
  return sources.find((s) => s !== null && s.includes('∧') && !/[<>≤≥⦃@]/.test(s) && [...s.matchAll(new RegExp(NAME, 'g'))].some((m) => vectors.has(plain(m[0])))) ?? null
}

/** 双対の基底の行 $e^i(e_j)=\delta_{ij}$（太字・内積の書き方も） */
export const DUAL_RULE = 'e^(i)(e_(j))=@cdiff(ij)'
const paired = (s: string) => /^(?:e|\{vec_e\})\^\(\w+\)\((?:e|\{vec_e\})_/.test(s) || /^@dot\((?:e|\{vec_e\})\^\(\w+\),(?:e|\{vec_e\})_/.test(s)

/** $\alpha=2e^1-e^3$ の形（数の倍の $e^k$ の和と外積だけ）の行の、名前。ふつうは自然対数の底の式なので、[`dualNames`] の証拠があるときだけ双対の元 */
function covector(s: string): string | null {
  const m = new RegExp(`^(${NAME})=(.+?)(?:∈.*\\^\\(∗\\))?$`).exec(s)
  if (!m || /^[xyz]$/.test(m[1])) return null
  const rest = m[2].replace(/e\^\([1-9]\d*\)/g, 'E')
  return /E/.test(rest) && /^[\d.E+\-*∧()/]+$/.test(rest) ? plain(m[1]) : null
}

/**
 * 双対の基底 $e^i$ を使う一覧か。使うなら、双対の元を決める行の名前（`2e^1-e^3` が数の $2e-e^3$ でなくなる行）。使わなければ null。
 * 行の順によらない（$\alpha=2e^1-e^3$ を先に書き、$\delta_{ij}$ の行を後から足しても同じ）。計算エンジンの `grades::dual_context` と同じ見分け:
 *
 * - `e^i(e_j)=δ_ij` の行がある
 * - `e^1∈V^*`・`α∈V^*`・`α=2e^1-e^3∈V^*` の行がある
 * - `α=2e^1-e^3` の α を、`α(e_1)`・`α∧β`（β も同じ形）と使う行がある
 */
export function dualNames(sources: readonly (string | null)[]): string[] | null {
  const rows = sources.map((s) => (s ?? '').replace(/\s+/g, ''))
  if (!rows.some((s) => /e\}?\^\(/.test(s))) return null
  const own = rows.flatMap((s) => covector(s) ?? [])
  const has = (n: string) => own.includes(plain(n))
  const evidence = (s: string) => {
    if (paired(s)) return true
    if (/e\^\([1-9]\d*\).*[∈⊂⊆].*\^\(∗\)$/.test(s)) return true
    const member = new RegExp(`^(${NAME})∈.*\\^\\(∗\\)$`).exec(s)
    if (member && has(member[1])) return true
    return [...s.matchAll(new RegExp(`(${NAME})\\((?:e|\\{vec_e\\})_`, 'g'))].some((m) => has(m[1])) || [...s.matchAll(new RegExp(`(?=(${NAME})∧(${NAME}))`, 'g'))].some((m) => has(m[1]) && has(m[2]))
  }
  return rows.some(evidence) ? own : null
}

/** 行に、双対の基底の決まりを一緒に渡すか（双対の元か、基本のベクトルを使う行） */
export function usesDual(source: string | null, names: readonly string[]): boolean {
  if (source === null) return false
  const s = source.replace(/\s+/g, '')
  if (covector(s) !== null || /e\^\([1-9]\d*\).*(?:∧|∗)|∧.*e\^\(/.test(s)) return true
  return [...s.matchAll(new RegExp(NAME, 'g'))].some((m) => names.includes(plain(m[0])))
}

/** `taken` は、スライダーか、値の行（行列・ベクトル）が決めた名前。ちがう行は null */
export function exteriorNames(sources: readonly (string | null)[], taken: ReadonlySet<string>, covectors: readonly string[] | null = dualNames(sources)): (string | null)[] {
  if (covectors === null && !sources.some((s) => s !== null && /[∧⊗]|\{Lambda\}|\(\s*e_|\{vec_e\}|\{vec_F\}_|\{ideal\}|e_\(/.test(s))) return sources.map(() => null)
  const rows = sources.map((s) => (s === null ? null : sides(s)))
  /** 1 つの文字の関数 `D(a)=…` の、名前 → 文字 */
  const functions = new Map<string, string>()
  for (const r of rows) {
    const m = r && new RegExp(`^(${NAME})\\s*\\(\\s*(${NAME})\\s*\\)$`).exec(r[0])
    if (m && !functions.has(plain(m[1]))) functions.set(plain(m[1]), plain(m[2]))
  }
  const multipliers = new Set<string>()
  const context = exteriorContext(sources) !== null
  return rows.map((r, k) => {
    if (r === null) return null
    // 双対の基底の行は、ほかの行の e^1 の読みを決める
    if (paired((sources[k] ?? '').replace(/\s+/g, ''))) return 'e'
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
    if (value && covectors !== null && !/^(?:x|y|z)$/.test(value[1]) && (covectors.includes(plain(value[1])) || /(?:^|[^A-Za-z{_])e\s*\^\s*\(\s*[1-9]\d*\s*\)/.test(r[1]))) return plain(value[1])
    return null
  })
}
