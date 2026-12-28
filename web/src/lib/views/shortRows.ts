// 名前は付かないが、細かい記法の行の読み方を決める行（読む側は core/src/textbook/short_rows）。使う行にだけ、定義の行と一緒に渡す:
//
// - 2 つの番号の漸化式の行と、その初めの値 c_{i+1,j+1}=…・c_{i,0}=1・S(n,0)=0 (n≥1)・∀i,j≥0 を付けた形（同じ名前の項を使う行へ）
// - たたみ込みを決める行 (x*y)_n=Σ_m x_m y_{n-m}（x*y を使う行へ）
// - 曲線の上の積分 ∮_C dz/(z-a) の a の条件 |a|<1（同じ文字の積分の行へ）

const NAME = String.raw`(?:[A-Za-z]|\{\w+\})`
/** 番号 1 つ: 0・i・n+1 */
const INDEX = String.raw`\s*(?:\d+|[a-z]\s*(?:[+-]\s*\d+)?)\s*`
/** 行の頭の、番号 2 つの項の等式 */
const TWO = new RegExp(String.raw`^\s*(${NAME})\s*(_?)\(${INDEX},${INDEX}\)\s*=(?!=)`)
/** 頭に ∀i,j≥0 の付いた漸化式・初めの値の、∀ の並び（番号の範囲は整数だけ） */
const EVERY = /^(?:\s*@forall\([a-z]\s*∈\s*\(?ℤ?ℕ?(?:∩\[-?\d+,∞\))?\)?\)\s*)+/
/** たたみ込みを決める行 */
const PRODUCT = new RegExp(String.raw`^\s*@falling\(\s*(${NAME})\s*[*⊛]\s*(${NAME})\s*,\s*[a-z]\s*\)\s*=\s*@sum`)
/** 1 つの文字の大きさの条件 */
const SIZE = new RegExp(String.raw`^\s*(?:[\d.]+\s*<=?\s*)?abs\(\s*(${NAME})\s*(?:[+-]\s*[\d.i]+\s*)?\)\s*[<>]=?\s*[\d.]+\s*$`)

const escaped = (name: string) => name.replace(/[{}]/g, (c) => `\\${c}`)
/** 名前 `name` の項 c_(…) か S(…) が文にあるか */
const term = (name: string) => new RegExp(String.raw`(?<![A-Za-z_@{])${escaped(name)}\s*_?\(`)

/** 番号 2 つの項の等式の行なら、その名前 */
function table(row: string): string | null {
  const source = row.replace(EVERY, '')
  const m = TWO.exec(source)
  if (!m || /[⦃∣⇒⇔∈→]/.test(source)) return null
  // 引数の書き方 f(a,b)=… は、ふつうの関数の定義・値の行かもしれない。0・1 などの番号があるか、右辺が自分を使うときだけ
  const [head] = /^[^=]*/.exec(source)!
  const right = source.slice(head.length)
  return m[2] === '_' || /\(\s*\d+\s*,|,\s*\d+\s*\)/.test(head) || term(m[1]).test(right) ? m[1] : null
}

/** ほかの行の読み方を決める行か */
export function isShortRow(source: string | null): boolean {
  return source !== null && !source.includes('\n') && (table(source) !== null || PRODUCT.test(source) || SIZE.test(source))
}

/** 行 `at` に渡す行の番号（rows は計算エンジンの式の文。使わない行は null） */
export function shortRowsFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null) return []
  const out: number[] = []
  // 漸化式（右辺が自分を使う行）のある名前だけ
  const recurring = new Set(rows.flatMap((r) => {
    const n = r === null || r.includes('\n') ? null : table(r)
    const plain = r?.replace(EVERY, '') ?? ''
    return n !== null && term(n).test(plain.slice(plain.indexOf('='))) ? [n] : []
  }))
  rows.forEach((r, k) => {
    if (r === null || k === at || r.includes('\n')) return
    const name = table(r)
    if (name !== null && recurring.has(name) && term(name).test(own)) out.push(k)
    const pair = PRODUCT.exec(r)
    if (pair && new RegExp(String.raw`${escaped(pair[1])}\s*[*⊛]\s*${escaped(pair[2])}`).test(own)) out.push(k)
    const letter = SIZE.exec(r)?.[1]
    if (letter !== undefined && own.includes('@intset(') && new RegExp(String.raw`(?<![A-Za-z_@{])${escaped(letter)}(?![A-Za-z}])`).test(own)) out.push(k)
  })
  return out
}
