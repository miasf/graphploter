// 主張の行に渡す、条件の行のうち、文字の範囲・数列の条件・媒介変数の式（読む側は core の judge・textbook/above.rs・textbook/sequence_laws.rs・derivatives/parametric.rs）。
// どれも名前を決める行ではないので、定義としては渡らない
//
// | 行 | 渡す行 |
// |---|---|
// | a+1/a≥2・√a−√b<√(a−b) | a>0・a>b>0（値の決まっていない文字だけの大小） |
// | lim(a_n+b_n)=α+β | a_n→α・b_n→β・0≤a_n≤b_n（a_n の行が無いとき） |
// | ∫_{-a}^af(x)dx=0 | f(-x)=-f(x)・f(x+p)=f(x)・f(x)≤g(x)（f を決めた行が無いとき） |
// | ∫√((dx/dt)²+(dy/dt)²)dt=8a | x=a(t−sin t)・y=a(1−cos t) |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const GREEK = 'alpha|beta|gamma|delta|lambda|theta|phi|mu|nu|rho|sigma|tau|omega'
/** 座標・e・i・番号でない文字 */
const LETTER = new RegExp(`\\{(?:${GREEK})\\}|(?<![A-Za-z_{@])[a-dh-hjklmnp-v](?![A-Za-z_(])`, 'g')

/** 範囲の行 a>0・a>b>0・0<r<1・|r|<1・a≠1（コンマで並べてもよい）の文字 */
export const rangeLetters = perText((source): readonly string[] | null => {
  const s = tight(source)
  if (!/[<>≤≥≠]/.test(s) || /[=⇒⇔∧∨¬∈∣;@⦃⟦[…]/.test(s.replace(/[<>]=/g, '<'))) return null
  // どの辺も、文字 1 つ・|文字|・数
  const one = new RegExp(`^(?:-?(?:${LETTER.source})|abs\\((?:${LETTER.source})\\)|-?[\\d.()/*+{}pi∞-]+)$`)
  if (!s.split(/<=|>=|[<>≤≥≠,]/).every((side) => one.test(side))) return null
  const letters = s.match(LETTER) ?? []
  return letters.length > 0 ? [...new Set(letters.map((n) => n.replace(/[{}]/g, '')))] : null
})

/** 主張の行の文字（値の決まっていない 1 文字。ac+bd の ac は a と c の積） */
const letters = (source: string) => {
  const s = source.replace(/@[a-z]+|(?<![A-Za-z{])(?:sin|cos|tan|cot|sec|csc|arcsin|arccos|arctan|sinh|cosh|tanh|sqrt|surd|abs|log|ln|exp|max|min|floor|ceil|pi)(?![a-z])/g, ' ')
  return new Set([...(s.match(/(?<![A-Za-z])[a-z]+/g) ?? []).flatMap((run) => (new RegExp(`^(?:${GREEK})$`).test(run) ? [run] : [...run])), ...(s.match(/[MNKLRT]/g) ?? [])].filter((n) => !/^[xyzei]$/.test(n)))
}

/** 数列の名前 a_(n)・a_(n+1)・a_(k) */
const sequences = perText((source): readonly string[] => [...new Set([...tight(source).matchAll(/(?<![A-Za-z{])([a-zA-Z])_\((?:\d?[i-n]|[i-n][+-]\d+)\)/g)].map((m) => m[1]))])

/** 数列の条件の行: 極限・大小・「収束」などの言葉（a_(n)=… の定義・漸化式ではない） */
const sequenceRow = perText((source): boolean => {
  const s = tight(source)
  if (sequences(source).length === 0 || /[⇒⇔;⦃]/.test(s)) return false
  if (/^@tends\(|^@lim(?:sup|inf)?\(|は(?:収束|発散|有界|上に有界|下に有界|単調|絶対収束)/.test(s)) return true
  return /[<>≤≥≠]/.test(s) && !/@forall|@exists/.test(s)
})

/** 媒介変数の行 x=…t…・y=…t… */
const parametric = perText((source): string | null => /^\s*([xyz])\s*=(?=.*(?<![A-Za-z{@])t(?![A-Za-z]))[^=<>≤≥≠∈@;]+$/.exec(source)?.[1] ?? null)

/** 決めていない関数の条件の行 f(-x)=f(x)・f(x+p)=f(x)・f(x)≤g(x)（f(x)=… の定義ではない）の、関数の名前 */
const functionRow = perText((source): readonly string[] => {
  const t = tight(source)
  if (/[;@⦃⟦⇒⇔∧∨¬∈']/.test(t) || !/[=<>≤≥]/.test(t)) return []
  const names = [...new Set([...t.matchAll(/(?<![A-Za-z{@_])([fghFGH])\(/g)].map((m) => m[1]))]
  const head = /^[fghFGH]\(([^()=]*)\)=/.exec(t)
  // 引数が文字 1 つの f(x)=… は定義
  const plain = head !== null && /^[a-z](?:,[a-z])*$/.test(head[1])
  return plain || (head === null && !/[<>≤≥]/.test(t)) ? [] : names
})

/** 範囲・数列の条件・媒介変数の行か */
export const isRangePremise = (source: string | null) => source !== null && !source.includes('\n') && (rangeLetters(source) !== null || sequenceRow(source) || parametric(source) !== null || functionRow(source).length > 0)

/** 行 `at` に渡す、上の行の番号 */
export function rangeRowsFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  const s = tight(own)
  const out: number[] = []
  const above = (f: (row: string) => boolean) => rows.slice(0, at).forEach((r, k) => r !== null && !r.includes('\n') && !out.includes(k) && f(r) && out.push(k))
  // 文字の範囲。範囲だけの行どうしには渡さない
  // グラフの行 y=ax と、関数を決める行 f(x)=e^(-ax) は主張ではない
  const graph = /^(?:[yz](?:\([xyz,]+\))?|[a-zA-Z]\([xyzt](?:,[xyzt])*\))=[^=<>≤≥≠]*$/.test(s) && !s.includes('@')
  if (!graph && /[=<>≤≥≠]/.test(s) && rangeLetters(own) === null) {
    const used = letters(own)
    above((r) => {
      const by = rangeLetters(r)
      return by !== null && by.some((n) => used.has(n)) && !by.some((n) => values.has(n))
    })
  }
  const names = sequences(own)
  if (names.length > 0) {
    const defined = (n: string) => values.has(n) || [...values].some((v) => v.replace(/_?\d+$/, '') === n) || rows.some((r, k) => k !== at && r !== null && new RegExp(`^${n}_\\([^)]*\\)=`).test(tight(r)))
    if (!names.some(defined)) {
      // 0≤a_n≤b_n を渡すなら、b_n の条件の行も
      const reach = new Set(names)
      for (let size = 0; size < reach.size; ) {
        size = reach.size
        above((r) => {
          const own = sequences(r)
          const hit = sequenceRow(r) && own.some((n) => reach.has(n)) && !own.some(defined)
          if (hit) own.forEach((n) => reach.add(n))
          return hit
        })
      }
    }
  }
  // dy/dx = (dy/dt)/(dx/dt) には、両方の行
  const axes = rows.slice(0, at).flatMap((r) => (r === null ? [] : (parametric(r) ?? [])))
  if (s.includes('@diff(x)y') && axes.includes('x') && axes.includes('y')) above((r) => parametric(r) !== null)
  above((r) => { const v = parametric(r); return v !== null && ['', ',2', ',3'].some((k) => s.includes(`@diff(t${k})${v}`)) })
  // 決めていない関数の条件。その関数を決めた行があれば、渡さない
  const called = [...new Set([...s.matchAll(/(?<![A-Za-z{@_])([fghFGH])(?=[('])/g)].map((m) => m[1]))]
  const open = called.filter((n) => !values.has(n) && !rows.some((r, k) => k !== at && r !== null && new RegExp(`^${n}\\([a-z](?:,[a-z])*\\)=`).test(tight(r))))
  if (open.length > 0 && /@int|@diff|@lim|'/.test(s)) above((r) => functionRow(r).some((n) => open.includes(n)))
  return out.sort((a, b) => a - b)
}
