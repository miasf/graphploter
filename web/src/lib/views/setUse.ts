// 数 2 つの組の定義 A = (0, 1) を、シートの中の使われ方から開区間と読むか（文書 33 の TI1）。
// 教科書は「A = (0, 1) とする。x ∈ A なら…」のように、点と開区間を同じ字で書き、どちらかは使う所で決まる。
// 集合としてしか使えない所（∈ の右・∩・∪・∖・⊂・閉包や上界の命令の中）で使い、点としての計算（A + B・A ∈ S）には使っていなければ区間

/** 1 つの集合を受け取る命令。`\lb`・`\sup` などの前置きの形も、かっこの形も */
const SET_COMMANDS = new Set(['cl', 'int', 'ext', 'bd', 'ub', 'lb', 'sup', 'inf', 'maximal', 'minimal', 'diam', 'conv'].map((n) => `op:${n}`).concat('\\sup', '\\inf'))
/** 両側が集合の記号 */
const BETWEEN_SETS = new Set(['\\cap', '\\cup', '\\setminus', '\\smallsetminus', '\\subset', '\\subseteq', '\\subsetneq', '\\supset', '\\supseteq', '\\supsetneq'])
/** 点・ベクトルの計算の記号 */
const ARITHMETIC = new Set(['+', '-', '\\cdot'])

const TOKEN = /\\(?:operatorname\*?|mathrm|mathop|text)\s*\{\s*([A-Za-z]+)\s*\}|\\[A-Za-z]+|\\.|[A-Za-z](?:_(?:\{\w+\}|\w))?|\d+(?:\.\d+)?|\S/gs

/** LaTeX を字句に分ける（空白・大きさの指定は捨てる。`A_{1}` は 1 つの名前、`\operatorname{cl}` は `op:cl`） */
function tokens(latex: string): string[] {
  const out: string[] = []
  for (const m of latex.matchAll(TOKEN)) {
    if (/^\\(?:left|right|[bB]igg?[lr]?|quad|qquad|limits|displaystyle|[,;:! ])$/.test(m[0])) continue
    out.push(m[1] !== undefined ? (m[1].length > 1 ? `op:${m[1]}` : m[1]) : m[0].replace(/^([A-Za-z])_\{?(\w+)\}?$/, '$1_$2'))
  }
  return out
}

/** 定義の行 `A=…` の左辺の名前（字句の形）。名前 1 つでなければ null */
export function pairName(latex: string): string | null {
  const t = tokens(latex)
  return t[1] === '=' && /^[A-Za-z](?:_\w+)?$/.test(t[0]) ? t[0] : null
}

/** 字句の k 番目の名前（族の 1 つ `I_{n+1}`・`I(2)` なら e 番目まで）の使われ方: 集合・点・どちらとも言えない（f(A) など） */
function useAt(t: string[], k: number, e = k): 'set' | 'point' | null {
  // かっこ・添字のかっこの外の記号
  let [i, j] = [k - 1, e + 1]
  while ((t[i] === '(' && t[j] === ')') || (t[i] === '{' && t[j] === '}')) [i, j] = [i - 1, j + 1]
  const [before, after] = [t[i], t[j]]
  if (after === '\\in' || after === '\\notin') return 'point'
  if (before === '\\in' || before === '\\notin' || BETWEEN_SETS.has(before) || BETWEEN_SETS.has(after)) return 'set'
  // 平行移動して入る点 A ⊖ B（小文字の x ⊖ y は、自分で決めた演算の点）と、全体を添えた補集合 A^{c_X}・\complement_X A
  if ((before === '\\ominus' || after === '\\ominus') && /^[A-Z]/.test(t[k])) return 'set'
  if (t[e + 1] === '^' && (/^c_/.test(t[e + 2] ?? '') || (t[e + 2] === '{' && /^c(?:_|$)/.test(t[e + 3] ?? '')))) return 'set'
  if (/\\complement(?:_(?:[A-Z]|\{[^{}]*\}|\{\\mathbb\{?[A-Z]\}?\}|\\mathbb\{?[A-Z]\}?))?$/.test(t.slice(0, i + 1).join(''))) return 'set'
  if (SET_COMMANDS.has(before) || (before === '\\partial' && after !== '/')) return 'set'
  // 長さ λ(A)・補集合 A^c・指示関数 1_A・積分する範囲 ∫_A
  if (before === '\\lambda' && t[k - 1] === '(') return 'set'
  if (t[e + 1] === '^' && (t[e + 2] === 'c' || (t[e + 2] === '{' && t[e + 3] === 'c' && t[e + 4] === '}'))) return 'set'
  if (before === '_' && (t[i - 1] === '\\int' || (t[i - 1] === '}' && t[i - 2] === '1') || t[i - 1] === '\\chi')) return 'set'
  // 数と集合の距離 dist(0, A)
  if (t[e + 1] === ')' && t[k - 1] === ',') {
    let open = k - 2
    while (/^[\d.-]/.test(t[open] ?? '')) open--
    if (open < k - 2 && t[open] === '(' && t[open - 1] === 'op:dist') return 'set'
  }
  if (ARITHMETIC.has(before) || ARITHMETIC.has(after)) return 'point'
  return null
}

/** 名前 `name` を、ほかの行 `rows` が集合としてだけ使っているか */
export function usedAsSet(name: string, rows: readonly string[]): boolean {
  let found = false
  for (const latex of rows) {
    if (!latex.includes(name[0])) continue
    const t = tokens(latex)
    for (let k = 0; k < t.length; k++) {
      if (t[k] !== name) continue
      const use = useAt(t, k)
      if (use === 'point') return false
      found ||= use === 'set'
    }
  }
  return found
}

/** 開きかっこ `open` に対応する閉じかっこの位置（無ければ -1） */
function closeOf(t: string[], open: number): number {
  const [a, b] = t[open] === '{' ? ['{', '}'] : ['(', ')']
  let depth = 0
  for (let k = open; k < t.length; k++) {
    if (t[k] === a) depth++
    if (t[k] === b && --depth === 0) return k
  }
  return -1
}

/** 数 2 つの組で決めた族の行 `I_n=(n,n^2)`・`F(t)=(t,t^2)` の、名前と書き方（`I_`・`F()`）。ほかの行なら null */
function pairFamily(t: string[]): string | null {
  const sub = /^([A-Za-z])_[a-z]$/.exec(t[0] ?? '')
  const eq = sub ? 1 : /^[A-Z]$/.test(t[0] ?? '') && t[1] === '(' ? closeOf(t, 1) + 1 : -1
  if (eq < 1 || t[eq] !== '=' || t[eq + 1] !== '(' || closeOf(t, eq + 1) !== t.length - 1) return null
  let [depth, commas] = [0, 0]
  for (const c of t.slice(eq + 1)) {
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    else if (c === ',' && depth === 1) commas++
  }
  return commas !== 1 ? null : sub ? `${sub[1]}_` : `${t[0]}()`
}

/** 字句の k 番目が族 `family` の 1 つ `I_2`・`I_{n+1}`・`F(2)` の始まりなら、その終わりの位置。違えば -1 */
function memberEnd(t: string[], k: number, family: string): number {
  const name = family[0]
  if (family.endsWith('()')) return t[k] === name && t[k + 1] === '(' ? closeOf(t, k + 1) : -1
  if (t[k].startsWith(`${name}_`)) return k
  return t[k] === name && t[k + 1] === '_' && t[k + 2] === '{' ? closeOf(t, k + 2) : -1
}

/** 字句の k 番目のすぐ前が、添字つきの `\bigcup_{n=1}^{3}`・`\bigcap_n` か */
function united(t: string[], k: number): boolean {
  let i = k - 1
  for (let n = 0; n < 2 && i > 0 && !t[i].startsWith('\\big'); n++) {
    if (t[i] === '}') {
      let depth = 0
      do depth += t[i] === '}' ? 1 : t[i] === '{' ? -1 : 0
      while (depth > 0 && --i > 0)
    }
    i--
    if (t[i] !== '_' && t[i] !== '^') return false
    i--
  }
  return t[i] === '\\bigcup' || t[i] === '\\bigcap'
}

/**
 * 点とも開区間とも読める族のうち、シートの行が集合としてだけ使っているもの（`I_`・`F()` の形）。
 * 計算エンジンには定義の行しか届かないので、`x\in I_2` の行があることを印 `@interval(I_)` で知らせる（$|I_2|$ を長さと読む。無ければ点の大きさ）
 */
export function intervalFamilies(rows: readonly string[]): string[] {
  // 打つたびに呼ばれるので、組の定義らしい行が無ければ字句に分けない
  if (!rows.some((r) => /^\s*[A-Za-z]\s*(?:_|\(|\\left\s*\().*=\s*(?:\\left\s*)?\(/s.test(r))) return []
  const lines = rows.map(tokens)
  const families = new Set(lines.flatMap((t) => pairFamily(t) ?? []))
  return [...families].filter((family) => {
    let found = false
    for (const t of lines) {
      if (pairFamily(t) === family) continue
      for (let k = 0; k < t.length; k++) {
        const end = memberEnd(t, k, family)
        if (end < 0) continue
        const use = united(t, k) ? 'set' : useAt(t, k, end)
        if (use === 'point') return false
        found ||= use === 'set'
      }
    }
    return found
  })
}
