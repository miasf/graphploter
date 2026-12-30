// 名前は付かないが、細かい記法の行の読み方を決める行（読む側は core/src/textbook/short_rows）。使う行にだけ、定義の行と一緒に渡す:
//
// - 2 つの番号の漸化式の行と、その初めの値 c_{i+1,j+1}=…・c_{i,0}=1・S(n,0)=0 (n≥1)・∀i,j≥0 を付けた形（同じ名前の項を使う行へ）
// - たたみ込みを決める行 (x*y)_n=Σ_m x_m y_{n-m}（x*y を使う行へ）
// - 座標と同じ字の並び x=(0,1,0,0)（x_1・x_n・dft(x) を使う行と、そういう行 \hat x_k=Σx_n… で決めた名前を使う行へ）
// - 曲線の上の積分 ∮_C dz/(z-a) の a の条件 |a|<1（同じ文字の積分の行へ）

import { perText } from '../perText.ts'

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

/** 座標と同じ字の数の並び x=(0,1,0,0)・データ x=[1,2,3]（座標の字なので、定義としては渡らない） */
const LIST = /^\s*([xyz])\s*=\s*(?:\((?=[^()]*,)[^xyz=<>∈]*\)|\[(?=[^[\]]*,)[^xyz=<>∈[\]]*\])\s*$/
/** 並びの字 `v` を、番号の付いた項 x_1・x_(n) か、平均 x̄・変換・たたみ込みの相手として使うか */
const usesList = (text: string, v: string) =>
  new RegExp(String.raw`(?<![A-Za-z_@{])${v}\s*_|conj\(\s*${v}\s*\)`).test(text) || (/\{(?:i?dft|i?fft)\}|⊛|@cyclic|@falling\(/.test(text) && new RegExp(String.raw`(?<![A-Za-z_@{])${v}(?![A-Za-z_}])`).test(text))
/** 名前だけの行・番号の付いた行の、左辺の名前 */
const HEAD = new RegExp(String.raw`^\s*(${NAME})\s*(?:_?\([^()=]*\)\s*)?=(?!=)`)

/** 行 `own` が読むのに要る文: 自分と、使っている名前を決める行（そのまた先も） */
function chain(rows: readonly (string | null)[], own: string): string {
  let text = own
  const left = new Set(rows.filter((r): r is string => r !== null && !r.includes('\n') && r !== own))
  for (let grew = true; grew; ) {
    grew = false
    for (const r of left) {
      const name = HEAD.exec(r)?.[1]
      if (name === undefined || /^[xyz]$/.test(name) || !new RegExp(String.raw`(?<![A-Za-z_@{])${escaped(name)}`).test(text)) continue
      text += `\n${r}`
      left.delete(r)
      grew = true
    }
  }
  return text
}

const escaped = (name: string) => name.replace(/[{}]/g, (c) => `\\${c}`)
/** 名前 `name` の項 c_(…) か S(…) が文にあるか */
const term = (name: string) => new RegExp(String.raw`(?<![A-Za-z_@{])${escaped(name)}\s*_?\(`)

/** 番号 2 つの項の等式の行なら、その名前 */
const table = perText((row: string): string | null => {
  const source = row.replace(EVERY, '')
  const m = TWO.exec(source)
  if (!m || /[⦃∣⇒⇔∈→]/.test(source)) return null
  // 引数の書き方 f(a,b)=… は、ふつうの関数の定義・値の行かもしれない。0・1 などの番号があるか、右辺が自分を使うときだけ
  const [head] = /^[^=]*/.exec(source)!
  const right = source.slice(head.length)
  return m[2] === '_' || /\(\s*\d+\s*,|,\s*\d+\s*\)/.test(head) || term(m[1]).test(right) ? m[1] : null
})

/** ほかの行の読み方を決める行か */
export function isShortRow(source: string | null): boolean {
  return source !== null && !source.includes('\n') && (table(source) !== null || PRODUCT.test(source) || SIZE.test(source) || LIST.test(source))
}

const listOf = perText((r) => LIST.exec(r)?.[1])
const pairOf = perText((r) => PRODUCT.exec(r))
const sizeOf = perText((r) => SIZE.exec(r)?.[1])
/** 右辺が自分を使う行なら、その名前 */
const recurs = perText((r) => {
  const n = r.includes('\n') ? null : table(r)
  const plain = r.replace(EVERY, '')
  return n !== null && term(n).test(plain.slice(plain.indexOf('='))) ? n : null
})

/** 行 `at` に渡す行の番号（rows は計算エンジンの式の文。使わない行は null） */
export function shortRowsFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null) return []
  const out: number[] = []
  const wanted = rows.some((r) => r !== null && listOf(r) !== undefined) ? chain(rows, own) : ''
  const sized = SIZE.exec(own)?.[1]
  // 漸化式（右辺が自分を使う行）のある名前だけ
  const recurring = new Set(rows.flatMap((r) => (r === null ? [] : recurs(r) ?? [])))
  rows.forEach((r, k) => {
    if (r === null || k === at || r.includes('\n')) return
    const name = table(r)
    if (name !== null && recurring.has(name) && term(name).test(own)) out.push(k)
    const list = listOf(r)
    if (list !== undefined && !LIST.test(own) && usesList(wanted, list)) out.push(k)
    // 条件の行 |a|<1 には、その文字を使う積分の行（使われているかを言うため）
    if (sized !== undefined && r.includes('@intset(') && new RegExp(String.raw`(?<![A-Za-z_@{])${escaped(sized)}(?![A-Za-z}])`).test(r)) out.push(k)
    const pair = pairOf(r)
    if (pair && new RegExp(String.raw`${escaped(pair[1])}\s*[*⊛]\s*${escaped(pair[2])}`).test(own)) out.push(k)
    const letter = sizeOf(r)
    if (letter !== undefined && own.includes('@intset(') && new RegExp(String.raw`(?<![A-Za-z_@{])${escaped(letter)}(?![A-Za-z}])`).test(own)) out.push(k)
  })
  return out
}
