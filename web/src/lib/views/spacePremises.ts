// 中身を決めていない集合・空間の、連結・コンパクト・ハウスドルフ・可算の文に渡す条件の行（premiseRows.ts の一覧から使う。読む側は core/src/textbook/spaces.rs）
//
// | 行 | 渡す行 |
// |---|---|
// | f(A) は連結 | f は連続・A は連結 |
// | F はコンパクト | K はコンパクト・F は閉集合・F⊂K |
// | A∩B はコンパクト | X はハウスドルフ・A はコンパクト・B はコンパクト |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const WORD = /有界|連結|コンパクト|ハウスドルフ|可算|connected|compact|ausdorff|countable/
/** 集合の言葉の入った行か */
export const isSpaceWord = (source: string) => WORD.test(source)
/** 述語「は…」「is…」（つなぐ記号の前まで） */
const PREDICATE = /(?:[はが]|(?:is|are)(?=[a-zA-Z]))[^∧∨⇒⇔()]*/g

/** 写像に入れた区間 f([0,1])・f((a,b)) の中身 */
const INTERVAL = /(?<=[a-z]\()[[(][^()[\],]+,[^()[\],]+[\])](?=\))/g

interface Names {
  sets: ReadonlySet<string>
  /** 写像の文字（f は連続・f(A)） */
  map: string | null
}

/** 集合の文字と記号・言葉だけの文なら、その名前 */
const names = perText((source): Names | null => {
  const s = tight(source)
  if (/^[a-z]:/.test(s)) return null
  const words = s.match(PREDICATE)?.join(' ') ?? ''
  const rest = s.replace(PREDICATE, ' ').replace(INTERVAL, ' ').replace(/@cl|conj|@interior|\{cal_P\}|\{cl\}|\{int\}|\^\((?:c|°|-1|n|\d)\)/g, ' ')
  if (!/^[A-Za-z\d_ (),∪∩∖×∂°ᶜ∅ℝ⊂⊆⊃⊇⊄⊈=≠∈∧∨⇒⇔¬]+$/.test(rest) || /[a-zA-Z]{2}/.test(rest) || (words === '' && !/[⊂⊆⊃⊇=≠∈]/.test(rest))) return null
  const maps = new Set([...rest.matchAll(/([a-z]) *\(/g), ...s.matchAll(/^([a-z])[はが](?=連続|単射|全射|全単射)|[∧(⇒]([a-z])[はが](?=連続|単射|全射|全単射)/g)].map((m) => m[1] ?? m[2]))
  if (maps.size > 1) return null
  // 「X の閉集合」の X
  const sets = new Set([...(rest.match(/[A-Z](?:_\d+)?/g) ?? []), ...[...words.matchAll(/は([A-Z])(?=の|で)/g)].map((m) => m[1])])
  return sets.size === 0 && maps.size === 0 ? null : { sets, map: [...maps][0] ?? null }
})

/** 条件になりうる行: 論理の「ならば」の無い、言葉か集合の関係の行 */
const condition = (source: string) => !source.includes('\n') && !/[⇒⇔∨]/.test(source) && names(source) !== null

/** 名前を決める行 A=…（A=A∪B のように右辺に自分のある等式・空集合は違う） */
const settles = (row: string, name: string) => {
  const s = tight(row)
  return s.startsWith(`${name}=`) && !s.endsWith('=∅') && !new RegExp(`(?<![A-Za-z])${name}(?![A-Za-z_])`).test(s.slice(name.length + 1))
}

export const isSpacePremise = (source: string) => condition(source) && (PREDICATE.test(tight(source)) ? ((PREDICATE.lastIndex = 0), true) : /[⊂⊆⊃⊇∅∈]/.test(source))

/** 行 `at` に渡す、上の条件の行の番号 */
export function spacePremisesFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  const above = rows.slice(0, at)
  if (!WORD.test(own) && own.search(INTERVAL) < 0 && !above.some((r) => r !== null && WORD.test(r))) return []
  const mine = names(own)
  if (mine === null) return []
  const sets = new Set(mine.sets)
  const decided = (n: string) => values.has(n) || rows.some((r, k) => r !== null && k !== at && settles(r, n))
  if ([...sets].some(decided)) return []
  const out: number[] = []
  for (let grown = true; grown; ) {
    grown = false
    above.forEach((r, k) => {
      if (r === null || out.includes(k) || !condition(r)) return
      const by = names(r)!
      // 全体の空間 X の行は、この行に X が無くても条件
      const room = by.sets.size === 1 && by.sets.has('X') && by.map === null && WORD.test(r)
      if (!room && !(by.map !== null && by.map === mine.map) && ![...by.sets].some((n) => sets.has(n))) return
      if ([...by.sets].some(decided)) return
      out.push(k)
      by.sets.forEach((n) => sets.add(n))
      grown = true
    })
  }
  // 言葉の条件が 1 つも無ければ、行の形によらない決まり（linkedRows.ts）に任せる
  return WORD.test(own) || own.search(INTERVAL) >= 0 || out.some((k) => WORD.test(rows[k]!)) ? out.sort((a, b) => a - b) : []
}
