// 分布を決めていない確率変数の公式の行に渡す、上の条件の行（読む側は core/src/textbook/chance/claims.rs。premiseRows.ts が呼ぶ）
//
// | 条件の行 | 使う行の例 |
// |---|---|
// | X>=0・a>0 | P(X≥a)≤E[X]/a・sigma(aX)=a sigma(X) |
// | E[X]=mu・V[X]=sigma^2 | P(abs(X-mu)≥k sigma)≤1/k^2 |
// | {Cov}(X,Y)=0・E[XY]=E[X]E[Y] | V[X+Y]=V[X]+V[Y] |
// | P(A∩B)=P(A)P(B)・P(A∣B)=P(A)・E[X∣Y]=E[X] | P(A∩B^c)=P(A)P(B^c)・{Cov}(X,Y)=0 |
//
// 母数・個数が文字のままの分布の行（X∼N(mu,sigma^2)・X_1,…,X_(n)∼…）と、そこから作った量・データの量の名前を決めた行
// （conj(X)=…・S_(n)=…・s_(x)^(2)=…・y_(i)=ax_(i)+b）も、使う行に渡す（[sourceRowsFor]）。値が決まらないので、計算エンジンは定義と答えない。
// E[X]=3 のように値を与えた行は、計算エンジンが定義と答えるので、ここを通らずに渡る

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const HEAD = String.raw`(?:(?<![A-Za-z{@_])[EV]|@mean|@var|\{?(?:Var|Cov|Corr|cov)\}?|(?<![A-Za-z{@_])(?:rho|sigma)|\{(?:rho|sigma|Pr)\}|@prob|(?<![A-Za-z{@_])P)`
/** 大文字の入った頭 E[X]・sigma(aX)・@prob(…) のある、関係の行 */
const CLAIM = new RegExp(String.raw`${HEAD}[\[(][^=]*[A-Z]`)
/** 確率・平均・標準偏差などの公式の行か */
export const chanceClaim = perText((source) => {
  const t = tight(source)
  return !source.includes('\n') && /[=<>≤≥]/.test(t) && !t.includes('∼') && CLAIM.test(t)
})

const LETTER = String.raw`(?:[A-Za-z](?:_?\d+)?|\{\w+\}|mu|sigma|theta|rho|phi|tau)`
const VARIABLE = String.raw`[A-DF-OQ-UW-Z](?:_\d+)?`
/** 符号 X>=0・a>0・k>=1・0<a */
const SIGN = new RegExp(String.raw`^(?:${LETTER}(?:[<>]=?|[≤≥])[\d.]+|[\d.]+(?:[<>]=?|[≤≥])${LETTER}|${LETTER}<${LETTER})$`)
/** 平均・分散などに付けた名前 E[X]=mu・V[X]=sigma^(2)・m=E[X] */
const NAMED = new RegExp(String.raw`^(?:(?:[EV]|\{Var\}|sigma|\{sigma\})[\[(]${VARIABLE}[\])]=${LETTER}(?:\^\(2\))?|${LETTER}(?:\^\(2\))?=(?:[EV]|\{Var\}|sigma|\{sigma\})[\[(]${VARIABLE}[\])])$`)
/** 無相関・独立の等式 {Cov}(X,Y)=0・E[XY]=E[X]E[Y]・P(A∩B)=P(A)P(B) */
const PRODUCT = new RegExp(String.raw`^(?:(?:\{Cov\}|\{Corr\}|rho|\{rho\})\(${VARIABLE},${VARIABLE}\)=0|E\[${VARIABLE}${VARIABLE}\]=E\[${VARIABLE}\]E\[${VARIABLE}\]|P\(${VARIABLE}∩${VARIABLE}\)=P\(${VARIABLE}\)P\(${VARIABLE}\))$`)
/** 条件を付けても変わらない P(A∣B)=P(A)・E[X∣Y]=E[X]、番号によらない平均 E[X_(i)]=mu */
const SAME = new RegExp(String.raw`^(?:P\((${VARIABLE})∣${VARIABLE}\)=P\(\1\)|E\[(${VARIABLE})∣${VARIABLE}\]=E\[\2\]|[EV]\[[A-Z]_\([a-z]\)\]=${LETTER}(?:\^\(2\))?)$`)
/** 全体を覆う {Omega}=A_1∪A_2 */
const COVER = new RegExp(String.raw`^\{Omega\}=${VARIABLE}(?:∪${VARIABLE})+$`)

/** 値の範囲の宣言 X∈{0,1}（読めない条件のある行に、計算エンジンは「偽」と言わない） */
const MEMBER = new RegExp(String.raw`^${VARIABLE}(?:,${VARIABLE})*∈`)

/** ほかの公式の行の条件になりうる行か */
export const chancePremise = perText((source) => {
  const t = tight(source)
  return !source.includes('\n') && (SIGN.test(t) || NAMED.test(t) || PRODUCT.test(t) || SAME.test(t) || COVER.test(t) || MEMBER.test(t))
})

const WORD = /\{\w+\}|(?:mu|sigma|theta|rho|phi|tau)(?![a-z])|[A-Z](?:_\d+)?|[a-z]/g
/** 行の中の文字（頭の E・V・P は除く） */
const letters = perText((source): readonly string[] => [...new Set((tight(source).replace(new RegExp(String.raw`${HEAD}(?=[\[(])`, 'g'), ' ').replace(/@\w+|abs|sqrt|ln|exp/g, ' ').match(WORD) ?? []).map((w) => w.replace(/[{}]/g, '')))])

/** 行 `at` に渡す条件の行の番号。上の行だけ。`values` は値の決まっている名前（スライダー） */
export function chancePremisesFor(rows: readonly (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || !chanceClaim(own)) return []
  const known = new Set(letters(own))
  const out: number[] = []
  for (let grown = true; grown; ) {
    grown = false
    rows.slice(0, at).forEach((r, k) => {
      if (r === null || out.includes(k) || !chancePremise(r)) return
      const by = letters(r)
      if (!COVER.test(tight(r)) && (!by.some((n) => known.has(n)) || by.some((n) => values.has(n)))) return
      out.push(k)
      by.forEach((n) => known.add(n))
      grown = true
    })
  }
  return out.sort((a, b) => a - b)
}

/** 分布の行 X∼…・X_1,…,X_(n)∼…・X_(k)∼… の、確率変数の字 */
const drawn = perText((source): readonly string[] | null => {
  const [left, right] = tight(source).split('∼')
  if (right === undefined || !/^(?:\{\w+\}|[A-Za-z]+)(?:\^\(2\))?\(/.test(right) || !/^[A-Z](?:_\d+|_\(\w\))?(?:,(?:…|[A-Z](?:_\d+|_\(\w\))?))*$/.test(left)) return null
  return [...new Set(left.match(/[A-Z]/g) ?? [])]
})

/** 名前を決めた行の、左辺の書き方（2 乗は除く）と右辺 */
const MADE = /^((?:[A-Za-z]|\{\w+\}|sigma|rho)(?:_\(\w+\)|_\w)?|conj\([A-Za-z]\)|[MG]_\([A-Z]\)\([a-z]\))(?:\^\(2\))?=([^=<>≤≥≠]+)$/
const made = perText((source): Readonly<{ name: string; by: string }> | null => {
  const m = source.includes('\n') ? null : MADE.exec(tight(source))
  return m === null ? null : { name: m[1], by: m[2] }
})
/** 分布の主張・収束の行（右が分布の名前） */
const lawful = (t: string) => /∼(?:\{\w+\}|[A-Za-z]+)(?:\^\(2\))?\(/.test(t) || t.includes('@converges(') || (t.includes('@lim(') && t.includes('@prob('))
/** 番号の付いたデータの量 @sum(i,1,n)(x_(i)-conj(x))・s_(xy) */
const SAMPLE = /@sum(?:set)?\(.*_\([a-z]\)|conj\([a-z]|(?<![A-Za-z{@_])[a-z]_\([a-z]+\)/

/** ほかの行に渡すことのある、分布の行・データから作った量の行か */
export const isSourceRow = (source: string) => drawn(source) !== null || (made(source) !== null && SAMPLE.test(tight(source)))

/** 行 `at` が使う、分布の行と、確率変数・データから作った量の行の番号（上の行だけ） */
export function sourceRowsFor(rows: readonly (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  let text = tight(own)
  // 分布の行そのものは、主張ではない
  if (drawn(own) !== null && !rows.slice(0, at).some((r) => r !== null && made(r)?.name === text.split('∼')[0])) return []
  const about = (r: string) => SAMPLE.test(tight(r)) || drawn(r) !== null
  if (!chanceClaim(own) && !lawful(text) && !(/[=<>≤≥]/.test(text) && rows.slice(0, at).some((r) => r !== null && about(r)))) return []
  const out: number[] = []
  const used = (name: string) => {
    if (values.has(name.replace(/[{}]/g, ''))) return false
    // y_(i)=… は y̅ と y_(i)、s_(x)^(2)=… は s_(x) を使う行に
    const plain = name.replace(/_\([a-z]\)$/, '')
    const escaped = (t: string) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    return new RegExp(String.raw`(?<![A-Za-z{@_])${escaped(name)}(?![A-Za-z_\d])`).test(text) || (plain !== name && new RegExp(String.raw`conj\(${escaped(plain)}\)|(?<![A-Za-z{@_])${escaped(plain)}_\(`).test(text))
  }
  for (let grown = true; grown; ) {
    grown = false
    rows.slice(0, at).forEach((r, k) => {
      if (r === null || out.includes(k)) return
      const letters = drawn(r)
      const row = letters === null ? made(r) : null
      // 名前を決めた行は、確率変数かデータから作ったものだけ
      const takes =
        letters !== null ? letters.some((n) => new RegExp(String.raw`(?<![A-Za-z{@])${n}(?![a-z(\[])`).test(text)) : row !== null && used(row.name) && (SAMPLE.test(row.by) || /[A-Z]/.test(row.by) || /\w_\(/.test(row.by))
      if (!takes) return
      out.push(k)
      if (row !== null) text += ` ${row.by}`
      grown = true
    })
  }
  return out.sort((a, b) => a - b)
}

/** ほかの行に渡すことのある行か（premiseRows.ts の一覧から使う） */
export const isChancePremise = (source: string) => chancePremise(source) || isSourceRow(source)
/** 行 `at` に渡す、条件の行・分布の行・量を決めた行の番号 */
export const chanceRowsFor = (rows: readonly (string | null)[], at: number, values: ReadonlySet<string>): number[] =>
  [...new Set([...(/[=<>≤≥≠]/.test(rows[at] ?? '') ? chancePremisesFor(rows, at, values) : []), ...sourceRowsFor(rows, at, values)])]
