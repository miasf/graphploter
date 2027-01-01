// 確率で決めた分布の行 P(X=1)=1/3・P(X=0)=P(X=2)=1/3（core/src/generic/laws.rs）・P(X=0,Y=1)=1/8（core/src/views/random/sheet.rs）と、
// 与えた確率で決まる事象の行 P(A)=0.02・P(B∣A)=0.8（core/src/views/random/events.rs）: 何行も集まって 1 つのことを決めるので、行ごとの名前を文の形だけで見分ける。

const LAW = /^(?:@prob\(@cases\(1,([A-Z]\w*)=[^=<>,;@]+;0\)\)=)+[^=<>≤≥≠@]+$/
/** 2 つ以上の乱数の値の組の確率（右辺は数だけ） */
const PAIR = /^@prob\(@cases\(1,(?:\([A-Z]\w*=[-+*/^().\d]+\)∧)+\([A-Z]\w*=[-+*/^().\d]+\);0\)\)=[-+*/^().\d]+$/
/** 1 行に並べた表 P(X=1)=1/5, P(X=2)=4/5 */
const LISTED = /^@prob\(@cases\(1,([A-Z]\w*)=[-+*/^().\d]+;0\)\)=[-+*/^().\d]+(?:,@prob\(@cases\(1,\1=[-+*/^().\d]+;0\)\)=[-+*/^().\d]+)+$/
/** 定常分布の行 π=(…)（行列か、2 つ以上の成分の組） */
function piVector(text: string): boolean {
  if (/^pi=⟦.+⟧$/.test(text)) return true
  if (!/^pi=\(.+\)$/.test(text)) return false
  let depth = 0
  let comma = false
  for (const c of text.slice(4, -1)) {
    depth += c === '(' ? 1 : c === ')' ? -1 : 0
    if (depth < 0) return false
    comma ||= c === ',' && depth === 0
  }
  return comma
}
/** 平均・分散だけを与えた行 E[X]=3・V[X]=4・Cov(X,Y)=1 の、初めの乱数の名前 */
const MOMENT = /^(?:E|V|\{Var\}|\{Cov\}|\{Corr\}|rho|\{rho\}|sigma|\{vec_E\}|\{vec_V\})[[(][^=\])A-Z]*([A-Z](?:_\(?\d+\)?)?)[^=]*[\])]=[-+*/^().\d]+$/
/** 平均・分散・共分散・相関・標準偏差の値を 1 つ与えた行か（同じ確率変数の E[X]=2 と V[X]=1 は、どちらも使う） */
export const givesMoment = (source: string) => MOMENT.test(source.replace(/\s+/g, ''))
/** 標本平均の定義 X̄=… */
const BAR = /^conj\(([A-Z])\)=/
/** 事象 1 つの名前 A・H_1 */
const EVENT = String.raw`[A-Z](?:_\(?\w+\)?)?`
/** 事象の確率 = 値（値に、事象の名前・関係は無い）。P(A)=P(B)=0.5 のように続けてもよい */
const CHANCE = /^(?:(?:P|\{Pr\}|\{vec_P\})\(([^=<>;@]*)\)=)+([^=<>≤≥≠@|]+)$/
/** 事象の式に出てくる字句（全部除いて何も残らなければ、事象の式） */
const PARTS = new RegExp(String.raw`conj\(|${EVENT}|\^\([cC]\)|['ᶜ()¬∩∪∧∨∖,∣]`, 'g')
/** 独立・排反の行 A⟂B・A∩B=∅ */
const APART = new RegExp(`^(${EVENT})(?:⟂(${EVENT})|∩(${EVENT})=∅)$`)

/** 事象の確率の行の、中身の並び（ちがう行は null） */
function chances(text: string): string[] | null {
  const m = CHANCE.exec(text)
  if (!m || /[A-Z]/.test(m[2]!)) return null
  const inner = [...text.matchAll(/(?:P|\{Pr\}|\{vec_P\})\(((?:[^()=]|\([^()=]*\))*)\)=/g)].map((x) => x[1]!)
  return inner.length > 0 && inner.every((t) => /[A-Z]/.test(t) && t.replace(PARTS, '') === '') ? inner : null
}

/** 事象の確率の行に付ける名前。2 行以上か、条件つき・積の確率があるときだけ（P(A)=0.02 の 1 行だけなら、関数 P の定義） */
function eventNames(texts: readonly (string | null)[]): (string | null)[] {
  const found = texts.map((t) => (t === null ? null : chances(t)))
  const all = found.flatMap((f) => f ?? [])
  const none = texts.map(() => null)
  if (all.length < 2 && !all.some((t) => /[∣∩∪∧∨∖,]/.test(t))) return none
  const names = new Set(all.flatMap((t) => t.match(new RegExp(EVENT, 'g')) ?? []))
  // 集合・乱数・関数として、ほかの行が決めている名前があれば、今までの読み
  const settled = texts.some((t, k) => {
    if (t === null || found[k]) return false
    const head = /^([A-Z](?:_\(?\w+\)?)?)(?:\([^()]*\))?(?:=|∼|∈)/.exec(t)?.[1]
    return head !== undefined && (head === 'P' || names.has(head))
  })
  if (settled) return none
  return found.map((f, k) => {
    if (f) return 'P'
    const m = APART.exec(texts[k] ?? '')
    return m && names.has(m[1]!) && names.has((m[2] ?? m[3])!) ? 'P' : null
  })
}

/** 行ごとの、分布を決めている乱数の名前（事象の確率の行は P。ちがう行は null）。X∼… の行があれば、P(X=1)=1/3 は確かめる等式 */
export function lawNames(sources: readonly (string | null)[]): (string | null)[] {
  const declared = new Set(sources.flatMap((s) => (s?.includes('∼') ? s.split('∼')[0].split(',').map((n) => n.trim()) : [])))
  const events = eventNames(sources.map((s) => (s && !s.includes('@prob') ? s.replace(/\s+/g, '') : s === null ? null : s)))
  // 分布・確率・密度の行のある乱数の E[X]=3 は、確かめる等式
  const settled = (n: string) => {
    const base = n.replace(/_.*/, '')
    const law = new RegExp(`^(?:[fpF]_\\(?[A-Z,]*${base}|${base}(?:\\([^()]*\\))?=)`)
    return [...declared].some((d) => d.replace(/_.*/, '') === base) || sources.some((s) => s !== null && (law.test(s.replace(/\s+/g, '')) || (s.includes('@prob(') && s.includes(base))))
  }
  return sources.map((s, k) => {
    if (events[k]) return events[k]!
    const flat = s?.replace(/\s+/g, '') ?? ''
    const bar = BAR.exec(flat)?.[1]
    if (bar) return bar
    const moment = MOMENT.exec(flat)?.[1]
    if (moment && !settled(moment)) return moment
    if (s && piVector(s.replace(/\s+/g, ''))) return 'pi'
    if (!s?.includes('@prob(')) return null
    const text = s.replace(/\s+/g, '')
    if (PAIR.test(text)) {
      const names = [...text.matchAll(/\(([A-Z]\w*)=/g)].map((m) => m[1]!)
      return names.some((n) => declared.has(n)) ? null : names[0]!
    }
    const listed = LISTED.exec(text)?.[1]
    if (listed) return declared.has(listed) ? null : listed
    const name = LAW.exec(text)?.[1]
    if (!name || declared.has(name)) return null
    return [...text.matchAll(/@cases\(1,(\w+)=/g)].every((m) => m[1] === name) ? name : null
  })
}
