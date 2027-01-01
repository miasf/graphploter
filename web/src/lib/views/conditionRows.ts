// 高校・大学初年の式の、条件の行を渡す決まり（premiseRows.ts が呼ぶ。読む側は core/src/textbook/）。どれも名前を決める行ではないので、定義としては渡らない
//
// | 行 | 渡す行 |
// |---|---|
// | f(0)=0・P(a)=R・f'(f(x))f'(x)=1 | f(x+y)=f(x)+f(y)・P(x)=(x-a)Q(x)+R・f(f(x))=x（function_conditions.rs） |
// | α+β=-b/a | ax^2+bx+c=a(x-α)(x-β)（coefficients.rs） |
// | cosθ=-4/5 | sinθ=3/5 と π/2<θ<π（angle_ranges.rs） |
// | 3sin x+4cos x=5sin(x+α) | cosα=3/5・sinα=4/5（angle_equations.rs） |
// | 1/a+1/b=1・log_10 12=2a+b | 2^a=5^b=10・log_10 2=a（exponent_equations.rs） |
// | ∀x ax^2+bx+c>0・ax^2+bx+c>0 | a>0・b^2-4ac<0（quantified_above.rs） |
// | p-a=m/(m+n)(b-a) | p=(na+mb)/(m+n)（ベクトル。vector_points.rs） |
// | a_(n)=a+(n-1)d | a_1=a・a_(n+1)=a_(n)+d（sequence_letters.rs） |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const GREEK = String.raw`\{?(?:alpha|beta|gamma|delta|lambda|theta|phi|mu|nu|rho|sigma|tau|omega)\}?(?![a-z])`
const FUNCTION = /([fghFGHPQR]|\{(?:phi|varphi|psi)\})'*\(/g
const WORDS = /@(?:forall|exists|int|diff|sum|logbase|lim)(?=\()|(?<![A-Za-z])(?:sin|cos|tan|cot|sec|csc|ln|log|sqrt|abs|surd|pi)(?![a-z])|\{pi\}/g

/** 命令と組み込みの関数の名前を空白にした文（xf(x) の f が、前の文字とつながって読めないように） */
const bare = (source: string) => tight(source.replace(WORDS, '·')).replaceAll('·', ' ')

interface Parts {
  /** 値の前に書いた関数の名前（f(0) の f） */
  functions: ReadonlySet<string>
  /** 座標でない 1 文字・ギリシャ文字・ベクトル */
  letters: ReadonlySet<string>
  /** 番号の付いた数列の名前（a_(n+1)・a_1 の a） */
  terms: ReadonlySet<string>
  /** x・y・z があるか */
  coordinates: ReadonlySet<string>
}

/** 読む形の行なら、その中の文字。集合・行列・自分で決めた記号のある行は null */
const parts = perText((source): Parts | null => {
  const s = tight(source)
  if (!/[=<>≤≥≠∈⇒⇔]/.test(s) || !/^[\w{}()+\-*/^.=<>≤≥≠,∧∨⇒⇔∈ℝ'@[\]∞·]+$/.test(s)) return null
  if (/@(?!forall\(|exists\(|int\(|diff\(|sum\(|logbase\(|lim\()/.test(s) || /omega/.test(s)) return null
  // 番号 2 つ・関数の列 f_(n)(x)・ベクトルの関数・点の組は、ほかの道
  if (/_\([^()]*,|_(?:\([^()]*\)|\d+)'*\(|\}'|\}\(\w|[\w)}]'\*?[^(]/.test(s.replace(/\{(?:phi|varphi|psi)\}/g, 'f').replace(/[fghFGHPQR]'+(?=\()/g, 'f'))) return null
  if (/,/.test(s.replace(/^[a-z{}]+∈[([].*[)\]]$/, '').replace(/@(?:int|diff|sum|lim|logbase|forall|exists)\([^()]*(?:\([^()]*\)[^()]*)*\)/g, '').replace(/∈[([][^()[\]]*[)\]]/g, ''))) return null
  // 行列・基底の入った F(QSQ^T)・T(e_1)
  if (/[fghFGHPQR]'*\([^()]*(?:[A-SU-Z]|_)/.test(s)) return null
  // 数列の番号は n・n+1・1 の形だけ（テンソルの T_{ij} は、ほかの道）
  if (/_\((?!(?:[nkm](?:[+-]\d+)?|\d+)\))/.test(s)) return null
  // 1 変数の関数だけ
  if (/(?<![A-Za-z@{_])(?:[fghFGHPQR]|\{(?:phi|varphi|psi)\})'*\([^()]*,/.test(s)) return null
  const terms = new Set([...s.matchAll(/(?<![A-Za-z{@])([A-Za-z])_(?:\(|\d)/g)].map((m) => m[1]))
  // sin phi のような名前どうしの境目は、空白で分かる
  let rest = bare(source)
  const functions = new Set([...rest.matchAll(FUNCTION)].map((m) => m[1]))
  const letters = new Set<string>([...(rest.match(/\{vec_[a-z]\}/g) ?? []), ...(rest.match(new RegExp(GREEK, 'g')) ?? []).map((g) => g.replace(/[{}]/g, ''))])
  rest = rest.replace(/\{vec_[a-z0]\}/g, ' ').replace(new RegExp(GREEK, 'g'), ' ').replace(FUNCTION, ' ').replace(/([A-Za-z])_(?=\(|\d)/g, ' ')
  if (/[{}_]/.test(rest)) return null
  const coordinates = new Set<string>()
  for (const c of rest.match(/[A-Za-z]/g) ?? []) {
    if ('xyzw'.includes(c)) coordinates.add(c)
    else if (c !== 'e' && c !== 'i') letters.add(c)
  }
  // 関数の定義 g(t)=… の t と、∀・∃ の文字は、その行の中だけの文字
  for (const m of s.matchAll(/^(?:[A-Za-z]|\{\w+\})\(([a-z])\)=|@(?:forall|exists)\(([a-z])/g)) letters.delete(m[1] ?? m[2])
  return { functions, letters, terms, coordinates }
})

/** 名前を決める行 f(x)=式・a∈ℝ の、その名前と、式の中の関数（決めていない関数を右辺に使う P(x)=(x-a)Q(x)+R は条件の行） */
const names = perText((source): Readonly<{ names: readonly string[]; uses: readonly string[] }> | null => {
  const s = tight(source)
  const declared = /^((?:[A-Za-z]|\{\w+\})(?:,(?:[A-Za-z]|\{\w+\}))*)∈[ℝℕℤℚℂ]$/.exec(s)
  if (declared) return { names: declared[1].split(',').map((n) => n.replace(/^\{(?!vec_)|(?<!\{vec_[a-z])\}$/g, '')), uses: [] }
  const vector = /^(\{vec_[a-z]\})=[([]/.exec(s)
  if (vector) return { names: [vector[1]], uses: [] }
  const f = /^([fghFGHPQR]|\{(?:phi|varphi|psi)\})\(([a-z])\)=([^=<>≤≥≠]+)$/.exec(s)
  return f === null ? null : { names: [`${f[1]}(`], uses: unsettled(f[3], f[2]) }
})
/** 式の中の、決めていないかもしれない関数と文字（f(x)=ax+b の a・b） */
const unsettled = (right: string, argument: string) => {
  const p = parts(`${right}=0`)
  return p === null ? [] : [...[...p.functions].map((n) => `${n}(`), ...[...p.letters].filter((n) => n !== argument)]
}
/** 決まった名前。f(x)=g(x)^2 は、g が決まっていれば f も決まる */
const settledIn = (rows: (string | null)[], values: ReadonlySet<string>) => {
  const all = rows.flatMap((r) => (r === null || r.includes('\n') ? [] : (names(r) ?? [])))
  const known = new Set<string>()
  for (let grown = true; grown; ) {
    const more = all.filter((d) => d.uses.every((n) => known.has(n) || values.has(n)) && d.names.some((n) => !known.has(n)))
    more.forEach((d) => d.names.forEach((n) => known.add(n)))
    grown = more.length > 0
  }
  return known
}

/** スライダーの行 a=2・a_1=3 */
const VALUE = /^(?:[A-Za-z]|\{\w+\}|theta|phi)(?:_\d+)?=-?[\d.]+$/

/** ほかの行の条件になりうる行か（決めていない文字・関数のある等式・不等式） */
export const mayCondition = (source: string) => {
  const p = parts(source)
  // 群の名前 G=S_3 は、番号の付いた数ではない
  return p !== null && !VALUE.test(tight(source)) && !/^[A-Z]=[A-Z]_\(?\d+\)?$/.test(tight(source)) && p.functions.size + p.letters.size + p.terms.size > 0
}

const power = /\^\([^()]*(?:[a-wA-DF-Z]|\/|\{)|\^\(\(|log|(?<![a-z])ln/
const trigonometric = /(?<![A-Za-z])(?:sin|cos|tan|cot|sec|csc)(?![a-z])/
const comparison = /[<>≤≥∈]/

/** 行 `at` に渡す条件の行の番号（上の行だけ）。`values` は値の決まっている名前 */
export function conditionRowsFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  const mine = parts(own)
  if (mine === null) return []
  const known = settledIn(rows.map((r, k) => (k === at ? null : r)), values)
  const defines = names(own) !== null
  const open = (p: Parts) => ({
    functions: [...p.functions].filter((n) => !known.has(`${n}(`) && !values.has(n.replace(/[{}]/g, ''))),
    letters: [...p.letters].filter((n) => !known.has(n)),
    terms: [...p.terms].filter((n) => !values.has(n)),
  })
  if (VALUE.test(tight(own))) return []
  // 成分を決めたベクトルの行は、その値で
  if ([...mine.letters].some((n) => n.startsWith('{vec_') && known.has(n))) return []
  const first = open(mine)
  // 値の決まった文字だけの行は、その値での真偽
  if ([...mine.letters].some((n) => values.has(n)) || first.functions.length + first.letters.length + first.terms.length === 0) return []
  // y=ax+b・r=2cosθ は、曲線の行
  if (/^[yzrw](?:\([^()]*\))?=/.test(tight(own)) && mine.functions.size === 0) return []
  const all = new Set([...first.functions.map((n) => `${n}(`), ...first.letters, ...first.terms.map((n) => `${n}_`)])
  const ownLaw = first.functions.length > 0
  const sequence = first.terms.length > 0
  const out: number[] = []
  for (let grown = true; grown; ) {
    grown = false
    rows.slice(0, at).forEach((r, k) => {
      if (r === null || r.includes('\n') || out.includes(k) || VALUE.test(tight(r))) return
      const p = parts(r)
      if (p === null || names(r)?.names.every((n) => known.has(n))) return
      // 一般項・漸化式の行 a_n=ar^{n-1}・a_{n+1}=pa_n+q は、数列の定義として渡っている（b_n=a_{n+1}-a_n は、a の条件でもある）
      if (/^[A-Za-z]_\([nkm](?:\+\d+)?\)=/.test(tight(r)) && [...p.terms].every((n) => n === tight(r)[0])) return
      // ∀ の付いた条件は、関数の等式だけ
      if (/@exists\(/.test(r) || (/@forall\(/.test(r) && p.functions.size === 0)) return
      const o = open(p)
      if ([...p.letters].some((n) => values.has(n))) return
      const shared = o.functions.some((n) => all.has(`${n}(`)) || o.letters.some((n) => all.has(n)) || o.terms.some((n) => all.has(`${n}_`))
      if (!shared) return
      const s = tight(r)
      // 図の行（座標の等式）でない、文字の条件だけ
      const law = o.functions.length > 0
      // 一般項も漸化式も無い数列 a の、階差の行 b_n=a_{n+1}-a_n
      const loose = o.terms.some((n) => /^[a-z]$/.test(n) && !rows.some((q) => q !== null && new RegExp(`^${n}_\\([^()]*\\)=`).test(tight(q))))
      // 初項の無い漸化式 a_{n+1}=2a_n+1
      const unstarted = /_\([nkm]\+\d+\)/.test(s) && !/[∧∨⇒⇔<>]/.test(s) && o.terms.length > 0 && !rows.some((q) => q !== null && new RegExp(`^[${o.terms.join('')}]_\\(?\\d+\\)?=`).test(tight(q)))
      // 座標が指数だけにある a^x+a^{-x}=3
      const exponents = (t: string) => /\^\([^()]*[xyz]/.test(t) && !/[xyz]/.test(t.replace(/\^\([^()]*\)/g, ''))
      const capitals = o.letters.some((n) => /^[A-Z]$/.test(n))
      const identity = p.coordinates.size === 1 && o.letters.length > 0 && /x[^=]*=[^=]*x/.test(s)
      const plain = p.coordinates.size === 0
      const kind =
        law ||
        (!defines && sequence && o.terms.length > 0 && /_\([nkm]/.test(s + tight(own)) && (loose || [...first.letters, ...o.letters].some((n) => !/^[ijklmnN]$/.test(n)))) ||
        (!defines && sequence && unstarted) ||
        (!defines && identity && !ownLaw) ||
        (!defines && !plain && exponents(s) && exponents(tight(own))) ||
        (!defines && plain && o.terms.length === 0 && (trigonometric.test(r) || (trigonometric.test(own) && /pi/.test(s)))) ||
        (!defines && plain && o.terms.length === 0 && !capitals && !sequence && (power.test(s) || comparison.test(s) || s.includes('≠') || s.includes('{vec_') || (s.match(/=/g) ?? []).length > 1)) ||
        (!defines && plain && o.terms.length === 0 && !capitals && (sequence || own.includes('{vec_')) && !/^(?:[a-z]|\{\w+\})=/.test(s))
      if (!kind) return
      out.push(k)
      o.functions.forEach((n) => all.add(`${n}(`))
      o.letters.forEach((n) => all.add(n))
      o.terms.forEach((n) => all.add(`${n}_`))
      grown = true
    })
  }
  return out.sort((a, b) => a - b)
}
