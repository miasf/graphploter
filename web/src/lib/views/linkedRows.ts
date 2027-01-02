// どの行が、下の行の条件か: 行の形によらない 1 つの決まり（premiseRows.ts が、分野ごとの決まりの後に使う）
//
//   1. 渡す先は、真偽を答える行（等式・不等式・所属・言葉の文）。名前を決める行と、グラフの行には渡さない
//   2. 渡すのは、上の行のうち、名前を決めるのでもグラフでもない文
//   3. 2 つの行が、座標 x・y・z・w でない名前（文字・ベクトル・関数・数列・集合）でつながるとき。つながった行の名前も、次の行をつなぐ
//
// 名前を決める行は定義として、スライダーの行は値として渡っているので、ここでは見ない。
// 座標だけでつながる行（x+y=3 と x²+y²=5）は、並べて描いた別々の図形なので渡さない。ただし x,y∈G と群・環の元に宣言した x・y は、座標でない

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const GREEK = 'varepsilon|epsilon|alpha|beta|gamma|delta|zeta|eta|theta|kappa|lambda|mu|nu|xi|rho|sigma|tau|varphi|phi|chi|psi|omega|Gamma|Delta|Theta|Lambda|Sigma|Phi|Psi|Omega'
const FUNCTIONS = 'arcsinh|arccosh|arctanh|arcsin|arccos|arctan|sinh|cosh|tanh|sech|csch|coth|sin|cos|tan|cot|sec|csc|sqrt|surd|root|abs|conj|sign|sgn|log|ln|exp|max|min|sup|inf|gcd|lcm|mod|floor|ceil|erfc|erf|zeta|isprime|nCr|nPr|count|Re|Im|pi|legendreSymbol|jacobi[SCD]N'
/** 名前でない語: 命令・組み込みの関数・定数・{Cov} のような作用の名前 */
const WORDS = new RegExp(String.raw`@[A-Za-z]+|(?<![A-Za-z{_])(?:[EV](?=\s*\[)|P(?=\s*\())|(?<![A-Za-z{])(?:${FUNCTIONS})(?![a-z])|\{(?!(?:${GREEK})\}|(?:vec|bar|hat|tilde|cal|frak|bb|bf|dot)_)[A-Za-z_]\w*\}|\{(?:bb|vec)_[FPHSNZQRC]\}|[ℝℂℤℕℚ]`, 'g')
const NAME = new RegExp(String.raw`\{(?:${GREEK}|\w+_\w+)\}|(?<![A-Za-z])(?:${GREEK})(?![a-z])|[A-Za-z](?:_\d+)?`, 'g')
/** その行の中だけの文字を決める所 @forall(x∈ℝ)・@sum(k,1,n)・@int(t,0,1)・@lim(x,a)・⦃x∣… */
const BOUND = /@(?:forall|exists|unique|sum|prod|int|lim|limsup|liminf|sumset|bigcup|bigcap|max|min|sup|inf)\(\s*([a-z](?:,[a-z](?=[,∈]))*)|⦃\(?([a-z](?:,[a-z])*)\)?∣/g

/** 行に出てくる、決まっているかもしれない名前。座標と e・i・零行列 O・単位行列 I は数えない */
export const namesOf = perText((source): ReadonlySet<string> => {
  const s = tight(source)
  const bound = new Set([...s.matchAll(BOUND)].flatMap((m) => (m[1] ?? m[2]).split(',')))
  // 特性関数 {chi_A} は集合 A の文
  const found = source.replace(/\{chi_([A-Z])\}/g, ' $1 ').replace(WORDS, ' ').match(NAME) ?? []
  return new Set([...(/(?<![A-Za-z])[a-z]∼[a-z](?![a-z(])|^∼は/.test(s) ? ['∼'] : []), ...found].map((n) => n.replace(/^\{(\w+)\}$/, '$1')).filter((n) => !/^(?:[xyzwei](?:_\d+)?|[OI])$/.test(n) && !bound.has(n)))
})

/** 名前を決める行 a=…・f(x)=…・a_(n)=…・P(x):⇔… の、その名前と、右辺が使う名前（右辺に自分がある a=a² は、名前を決めない） */
export const definitionHead = perText((source): Readonly<{ name: string; uses: readonly string[] }> | null => {
  const s = tight(source)
  const m = new RegExp(String.raw`^(?:@arrow)?(\{\w+\}|(?:${GREEK})(?![a-z])|[A-Za-z]\d*)(?:_(?:\d+|\([^()]*\)))?(?:\([^()=]*\))?(?::?=|:?⇔|:)(?!=)([^=]*)`).exec(s)
  if (m === null) return null
  // 引数が数だけの f(0)=1 は値の条件、引数が大文字の rho(X,Y)=1 は確率変数・集合の量の条件
  if (/^(?:\{\w+\}|[A-Za-z]+\d*)\((?:-?[\d./()]+|[^()]*[+\-*/^][^()]*|[A-Z](?:[,;∣][A-Z])*)\)=/.test(s)) return null
  const name = m[1].replace(/^\{(\w+)\}$/, '$1')
  const inside = new Set(/^[^=(]*\(([a-z](?:,[a-z])*)\)/.exec(s)?.[1].split(',') ?? [])
  const uses = [...namesOf(m[2])].filter((n) => !inside.has(n))
  return uses.includes(name) ? null : { name, uses }
})
export const definedName = (source: string) => definitionHead(source)?.name ?? null

/** 真偽を答える文か */
const states = perText((source) => !source.includes('\n') && /[=<>≤≥≠∈∉⊂⊆⊃⊇∣∤⟂⇒⇔≅∼]|[はが]|@tends\(/.test(source))
/** グラフの行 y=…・r=2cosθ と、座標だけの式（極座標の円 r²=4 も） */
const drawn = perText((source) => {
  const names = namesOf(source)
  return /^[xyzwr](?:\([^()=]*\))?=[^=]*$/.test(tight(source)) || names.size === 0 || (source.includes('=') && !/[<>≤≥]/.test(source) && names.has('r') && [...names].every((n) => n === 'r' || n === 'theta'))
})
/** 条件の行がつなぐ名前。番号の文字（S_{ij}=S_{ji} の i・j、F_{n+1}F_{n-1}=… の n）は、その行の中だけの文字 */
const givenNames = perText((source): readonly string[] => {
  const indices = new Set([...tight(source).matchAll(/_\(([^()]*)\)/g)].flatMap((m) => m[1].match(/[a-z]/g) ?? []))
  return [...namesOf(source)].filter((n) => !indices.has(n))
})
/** 文字に数を入れる行 a=4・a_1=1/2 */
const VALUE = /^(?:[A-Za-z]|\{\w+\}|[a-z]{2,7})(?:_\d+|_\(\d+\))?=[-\d./()+*^]*(?:pi|sqrt\([\d./]+\))?[-\d./()]*$/

/** 範囲だけの行 0≤u≤a（図の媒介変数の範囲かもしれない。渡すことはあっても、受け取らない） */
const between = perText((source) => /^[^<>≤≥=∈]+(?:<=?|≤)(?:[a-z]|\{\w+\})(?:<=?|≤)[^<>≤≥=∈]+$/.test(tight(source)))

/** 値でも、グラフでも、分布を決める行 X∼N(0,1) でもない文か */
const plain = perText((source) => states(source) && !/^[^∼=]*[A-Z)][^∼=]*∼/.test(tight(source)) && !drawn(source) && !VALUE.test(tight(source)))
/** 集合の演算を 3 つ以上書いた文は、条件でなく、それだけで調べる主張（(A∪B)^c=A^c∪B^c。core の views/any_letters/premises.rs の premise と同じ） */
const formula = perText((source) => {
  const s = tight(source).replaceAll('^(-1)', '')
  return 2 * (s.match(/[∪∩∖△∘ᶜ]|\^\(c\)|@cl|@interior/g) ?? []).length + (s.match(/(?<![A-Za-z])[fgh]\((?=[A-Z])/g) ?? []).length > 4
})
/** 自分で決めた演算の行は、公理の行としてまとめて渡っている（operationAxioms.ts） */
const OPERATION = /[⋆∗⊛⊠⊞⊙]/
/** ほかの行の条件になりうる文か */
export const isLinkedRow = (source: string) => plain(source) && !OPERATION.test(source) && definedName(source) === null && !formula(source)

/** 一覧の中で値・中身の決まった名前: スライダーと、決まった名前だけで書いた定義 A={1,2}・f(x)=x^2 の左辺（f(x)=ax+b は、a が決まっていなければ決まらない） */
function settledIn(rows: readonly (string | null)[], values: ReadonlySet<string>): ReadonlySet<string> {
  // 写像 D:V→V, p↦p' の行が決めた名前は、どの行列でもの文字でない（行き先だけの f:X→Y は、f を決めない）
  const known = new Set([...values, ...rows.flatMap((r) => (r === null ? [] : (/^@arrow([A-Za-z])=⦃\(/.exec(tight(r))?.[1] ?? [])))])
  const heads = rows.flatMap((r) => (r === null || r.includes('\n') ? [] : (definitionHead(r) ?? [])))
  for (let grown = true; grown; ) {
    const more = heads.filter((h) => !known.has(h.name) && h.uses.every((n) => known.has(n)))
    more.forEach((h) => known.add(h.name))
    grown = more.length > 0
  }
  return known
}

/** 群・環・集合の元に宣言した座標の字 x,y∈G・z∈S_3 */
const elements = perText((source): readonly string[] => /^([xyzw](?:,[xyzw])*)∈(?:[A-Z]|[SADVQ]_\(?\d+\)?|\(?ℤ\/\d+ℤ\)?(?:\^\(×\))?)$/.exec(tight(source))?.[1].split(',') ?? [])
export const coordinates = perText((source): readonly string[] => source.replace(WORDS, ' ').match(/(?<![a-z]{2})[xyzw](?![a-z]{2})/g) ?? [])

/** 行 `at` に渡す、上の行の番号。`values` は値の決まっている名前（スライダー） */
export function linkedRowsFor(rows: readonly (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  // 連立の微分方程式 B'=A の行は、系の 1 行で、条件を使う文ではない
  if (own !== null && /^[A-Z]'=/.test(tight(own))) return []
  const above = rows.slice(0, at)
  const element = new Set(above.flatMap((r) => (r === null ? [] : elements(r))))
  const used = own === null ? [] : coordinates(own).filter((c) => element.has(c))
  if (own === null || !(plain(own) || (used.length > 0 && states(own))) || between(own)) return []
  if (used.length === 0 && !above.some((r) => r !== null && isLinkedRow(r))) return []
  // 名前を決める形 B=C・m_2=-1/m_1 も、その名前が上の文にもう出ていれば、確かめる文
  const name = definedName(own)
  if (name !== null && !above.some((r) => r !== null && isLinkedRow(r) && namesOf(r).has(name))) return []
  const known = settledIn(rows.map((r, k) => (k === at ? null : r)), values)
  // スライダーの文字ではつながない（値は計算エンジンが入れる。a=1 の下の b>a と b²>a² は、b でつながる）。
  // ベクトル・行列・集合の文は、計算エンジンが文字のまま読むので、スライダーの文字があれば渡さない
  const mixed = (names: Iterable<string>) => [...names].some((n) => values.has(n)) && [...names].some((n) => /^(?:vec_|[A-Z])/.test(n))
  if (mixed(namesOf(own))) return []
  const reach = new Set([...namesOf(own), ...used].filter((n) => !values.has(n)))
  // 定義 T(z)=(z-a)/(1-az) を通して使う a も
  const through = () => rows.forEach((r, k) => {
    const d = r === null || k === at ? null : definitionHead(r)
    if (d !== null && reach.has(d.name)) d.uses.forEach((n) => !values.has(n) && reach.add(n))
  })
  through()
  const out: number[] = []
  for (let grown = true; grown; ) {
    grown = false
    above.forEach((r, k) => {
      const mine = r === null || out.includes(k) ? [] : coordinates(r).filter((c) => element.has(c))
      if (r === null || out.includes(k) || !(isLinkedRow(r) || (mine.length > 0 && states(r)))) return
      if (mixed(givenNames(r))) return
      const all = [...givenNames(r), ...mine].filter((n) => !values.has(n))
      const open = all.filter((n) => !known.has(n))
      // 決まっていない名前でつなぐ。決まった名前だけの文は、ℤ/10ℤ の中の集合と読ませる H⊆G のような包含だけ
      const by = open.length > 0 ? open : /^[A-Z][⊂⊆][A-Z]$/.test(tight(r)) ? all : []
      if (!by.some((n) => reach.has(n))) return
      out.push(k)
      by.forEach((n) => reach.add(n))
      through()
      grown = true
    })
  }
  return out.sort((a, b) => a - b)
}
