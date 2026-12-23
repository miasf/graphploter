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

/** 字句の k 番目の名前の使われ方: 集合・点・どちらとも言えない（f(A) など） */
function useAt(t: string[], k: number): 'set' | 'point' | null {
  // かっこ・添字のかっこの外の記号
  let [i, j] = [k - 1, k + 1]
  while ((t[i] === '(' && t[j] === ')') || (t[i] === '{' && t[j] === '}')) [i, j] = [i - 1, j + 1]
  const [before, after] = [t[i], t[j]]
  if (after === '\\in' || after === '\\notin') return 'point'
  if (before === '\\in' || before === '\\notin' || BETWEEN_SETS.has(before) || BETWEEN_SETS.has(after)) return 'set'
  if (SET_COMMANDS.has(before) || (before === '\\partial' && after !== '/')) return 'set'
  // 長さ λ(A)・補集合 A^c・指示関数 1_A・積分する範囲 ∫_A
  if (before === '\\lambda' && t[k - 1] === '(') return 'set'
  if (t[k + 1] === '^' && (t[k + 2] === 'c' || (t[k + 2] === '{' && t[k + 3] === 'c' && t[k + 4] === '}'))) return 'set'
  if (before === '_' && (t[i - 1] === '\\int' || (t[i - 1] === '}' && t[i - 2] === '1') || t[i - 1] === '\\chi')) return 'set'
  // 数と集合の距離 dist(0, A)
  if (t[k + 1] === ')' && t[k - 1] === ',') {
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
