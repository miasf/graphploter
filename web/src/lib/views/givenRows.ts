// 整数・素数の文と、決めていない群・グラフの文に、上の行の条件を渡す（読む側は core/src/textbook/whole_claims.rs・any_group.rs・group_theorems.rs・graph_counts.rs）
//
// | 行 | 渡す行 |
// |---|---|
// | mod((a^(p))-(a),p)=0 | p∈{vec_P}・isprime (p)=1・a∈ℤ・p>2・gcd (a,p)=1・p∤a（文字でつながる上の行） |
// | (ab)^(n)=a^(n)b^(n) | a,b∈G・ab=ba・G は群 |
// | abs(H)∣abs(G) | H<=G・[G:H]=2・f:G→K |
// | abs(E)=abs(V)-1 | T は木 |
// | (a+b)^(2)=a^(2)+2ab+b^(2) | R は可換環・a,b∈R（core/src/textbook/any_ring.rs） |
// | @sum(k,1,n) a_(k)=((a(1-r^(n)))/(1-r)) | r≠1（番号つきの項のある行へ、文字の条件。core/src/textbook/indexed_claims.rs） |
//
// どれも名前を決める行ではないので、定義としては渡らない。G=S_3 のように名前を決めた行があれば、その名前の条件は渡さない（今までの道が読む）

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const PRIMES = String.raw`\{(?:vec|bb)_P\}`
const GROUPS = String.raw`(?:[GHKLMN]|\{Gamma\})`
const RANGED = new RegExp(String.raw`^[A-Za-z](?:,[A-Za-z])*∈(?:ℤ|ℕ|ℚ|${PRIMES}|\{(?:vec|bb)_F\}_\([a-z]\)(?:\^\([×∗]\))?)$|^isprime\([a-z]\)=1(?:∧isprime\([a-z]\)=1)*$|^[a-z](?:[,、][a-z])*は(?:相?異なる)?(?:奇?素数|自然数|正の整数|整数)$|^(?:[a-z],)*mod\([a-z],2\)=[01]$`)
const MEMBER = new RegExp(String.raw`^[a-z](?:,[a-z])*∈(?:${GROUPS}|R)$`)
const SAID = new RegExp(String.raw`^${GROUPS}は有?限?(?:アーベル|可換|巡回)?群$`)
const RING = /^[A-Z]は(?:単位的|可換)?(?:環|整域|斜体|体)$/
/** どの群の元かを書き添えた置換 σ=(1 2 3)∈S_3 */
const PLACED = /^([a-z]+)=[\d()]+∈S_\(?\d+\)?$/
const GRAPH = /^[A-Z]は(?:木|連結な?平面的?な?グラフ)$/
const UNDER = new RegExp(String.raw`(?:^|∧|,)${GROUPS}(?:<=|⊴)${GROUPS}(?=$|∧|,|<=|⊴)`)
const MAP = new RegExp(String.raw`^[a-z]:${GROUPS}→${GROUPS}$`)
/** どの元でも成り立つという条件 @forall(a∈G) …・交換する元 ab=ba */
const LAW = new RegExp(String.raw`^@(?:forall|exists)\([a-z]∈${GROUPS}\)|^([a-z])([a-z])=\2\1$`)
/** 整数の言葉のある関係: 合同式・割り切る・最大公約数・数論の関数・イデアル */
const whole = (s: string) => /(?<![A-Za-z])mod\(\(|[∣∤]|(?<![A-Za-z])(?:gcd|lcm|phi|sigma|tau|mu)\(|ℤ|%%/.test(s)

type Kind = 'range' | 'group' | 'graph' | 'relation'
/** 条件になる行の種類と、使う文字 */
const condition = perText((source): Readonly<{ kind: Kind; letters: readonly string[] }> | null => {
  const s = tight(source)
  if (RANGED.test(s)) return { kind: 'range', letters: lettersOf(s.replace(new RegExp(PRIMES), '').replace(/isprime|\{(?:vec|bb)_F\}/g, '')) }
  // 「R は整域」の下の ab=0⇒a=0∨b=0 は、a,b∈R の行が無くても、その環の元の文
  if (RING.test(s)) return { kind: 'group', letters: [s[0], 'a', 'b', 'c'] }
  const placed = PLACED.exec(s)
  if (placed !== null) return { kind: 'group', letters: [placed[1]] }
  if (LAW.test(s) || MEMBER.test(s) || SAID.test(s) || UNDER.test(s) || MAP.test(s)) return { kind: 'group', letters: lettersOf(s) }
  if (GRAPH.test(s)) return { kind: 'graph', letters: ['V', 'E', 'F'] }
  if (/[⦃⟦…;'@ℝℂ]/.test(s.replace(/@(?:forall|exists)\([a-z]∈[GHKLMN]\)/g, '')) || !/[=<>≤≥≠∣∤]/.test(s)) return null
  const letters = lettersOf(s)
  // 座標の式・1 つの名前を決める行 m=… は、条件ではない
  const named = /^([A-Za-z]|\{[a-z]+\})(?:_?\d+|_\([^()]*\))?=(.*)$/.exec(s)
  // ほかの数列の等式 F_{n+1}F_{n−1}−F_n²=(−1)^n は、番号の文字が同じでも条件ではない
  if (/[^<>]=/.test(s) && /(?<!\})_\(/.test(s) && !/^\{/.test(s)) return null
  // α=pα+q のように、右辺にも自分がある行は、値の条件
  const itself = named !== null && /^[a-z]$|^\{/.test(named[1]) && named[2].includes(named[1]) && !s.includes('_(')
  if (letters.length === 0 || named !== null && !itself && !/^[a-z]=e$/.test(s) || /^[A-Za-z]\([a-z,]*\)=/.test(s) && !s.startsWith('mod')) return null
  return { kind: 'relation', letters }
})

/** 1 文字の名前（関数の名前・e・i・添字のほか） */
function lettersOf(s: string): string[] {
  const permutation = s.match(/(?<![A-Za-z{])(?:sigma|tau|rho|pi)(?![a-z(])/g) ?? []
  const greek = s.match(/\{(?:alpha|beta|gamma|lambda|mu|theta|omega)\}/g) ?? []
  const plain = s
    .replace(/@ker|@\w+/g, ' ')
    .replace(/\{[^{}]*\}/g, ' ')
    .replace(/(?<![A-Za-z])(?:mod|gcd|lcm|abs|isprime|nCr|floor|ceil|phi|sigma|tau|mu|sqrt|surd|ord|legendreSymbol)(?![A-Za-z])/g, ' ')
  return [...new Set([...permutation, ...greek, ...(plain.match(/[A-Za-z]/g) ?? [])])].filter((c) => c !== 'e' && c !== 'i')
}

/** その名前を決めている行 G=… か */
const defines = (row: string, name: string) => tight(row).startsWith(`${name}=`) || tight(row).startsWith(`${name}:=`)

/** 条件を受け取る主張の行か（素数かどうか・ℤ/nℤ が体かどうかも） */
const CLAIM = new RegExp(String.raw`[=<>≤≥≠∣∤≅⊴⇒]|∈${PRIMES}$|^ℤ/[a-z]ℤは|^[a-z](?:,[a-z])*∈R$`)
/** 群 G の部分群の行 H≤G か（H・G の大小の条件ではない） */
export const isSubgroupRow = (source: string | null) => source !== null && /^[HKLMN](?:<=[HKLMN])?<=G$/.test(tight(source))
/** 座標の文字のある式（図になる行）か */
const drawn = (s: string) => lettersOf(s).some((c) => 'xyzw'.includes(c))

/** ほかの行の条件になりうる行か */
export const isGivenRow = (source: string | null) => source !== null && !source.includes('\n') && ['range', 'group', 'graph'].includes(condition(source)?.kind ?? '')

/** 行 `at` に渡す条件の行の番号。`values` は値の決まっている名前（スライダー） */
export function givenRowsFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || !CLAIM.test(tight(own))) return []
  const mine = condition(own)
  if (mine !== null && mine.kind === 'range') return []
  const above = rows.slice(0, at).map((r) => (r === null || r.includes('\n') ? null : condition(r)))
  // 番号つきの項のある行には、文字の条件だけを
  const indexed = tight(own).includes('_(') && !own.includes('@diff(') && !above.some((c) => c !== null && c.kind !== 'relation')
  const residue = own.includes('%%')
  if (!indexed && !residue && !above.some((c) => c !== null && c.kind !== 'relation') && !((whole(tight(own)) || !drawn(tight(own))) && above.some((c, k) => c !== null && whole(tight(rows[k]!))))) return []
  const decided = (n: string) => values.has(n) || rows.some((r, k) => k !== at && r !== null && /^[A-Z]$/.test(n) && defines(r, n))
  const letters = new Set(lettersOf(tight(own)).filter((n) => !decided(n)))
  const out: number[] = []
  for (let grown = true; grown; ) {
    grown = false
    above.forEach((c, k) => {
      if (c === null || out.includes(k) || c.letters.some(decided) || !c.letters.some((n) => letters.has(n))) return
      out.push(k)
      c.letters.forEach((n) => letters.add(n))
      grown = true
    })
  }
  // 種類を決める行か、整数の関係につながらなければ、ほかの道の条件
  const typed = indexed || residue && out.length > 0 || out.some((k) => above[k]!.kind !== 'relation') || (whole(tight(own)) || !drawn(tight(own))) && out.some((k) => whole(tight(rows[k]!)))
  return typed ? out.sort((a, b) => a - b) : []
}
