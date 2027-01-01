// 中身を決めていない集合・関係の主張に渡す条件の行（premiseRows.ts の一覧から使う。読む側は core/src/views/any_letters/premises.rs と core/src/textbook/first_order）
//
// | 行 | 渡す行 |
// |---|---|
// | A∪B=B・x∈B | A⊂B・A∩C=B∩C・x∈A |
// | f(A∩B)=f(A)∩f(B)・g∘f は単射 | f は単射・g は単射・g∘f={id}（決めていない写像の性質） |
// | a∼c | a∼b・b∼c（「∼ は同値関係」の行の下） |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
/** 集合の名前と記号だけの文なら、その大文字の名前（1 文字の元 x∈A の小文字は数えない） */
const setLetters = perText((source): readonly string[] | null => {
  const s = tight(source).replace(/[はが](?:開|閉)集合|[はが](?:反射|対称|推移|反対称)的|[はが](?:同値|順序|半順序)(?:関係)?/g, ' =').replace(/\{chi\}_|\{chi_([A-Z])\}/g, ' $1').replace(/@interior|@cl|conj|[fgh](?:\^\(-1\))?(?=\()|\{cal_P\}|abs|(?<=[A-Z)])\^\(-1\)|∘|\{count\}|\^\((?:c|°)\)/g, ' ')
  if (!/[⊂⊆⊃⊇⊊⊋=≠<>∈∉]/.test(s) || !/^[A-Z\d_ (),a-z∪∩∖△ᶜ∅×∈∉⊆⊂⊈⊄⊇⊃⊊⊋=≠<>+\-⇒⇔∧∨¬∂°]+$/.test(s) || /[a-z]{2}|[A-Z]{2}|[a-z\d]\(|[A-Z]\(/.test(s)) return null
  const out = [...new Set(s.match(/[A-Z](?:_\d+)?/g) ?? [])]
  return out.length > 0 ? out : null
})
/** 集合の間の関係 1 つで、名前を決める行（C=A∪B）でない行 */
const setPremise = perText((source): readonly string[] | null => {
  // 言葉の条件「A は閉集合」
  const said = /^([A-Z](?:_\d+)?)は(?!.*[⇒⇔∧∨=⊂])/.exec(tight(source))
  if (said !== null) return [said[1]]
  const images = tight(source).match(/[fgh]\(|\^\(-1\)\(/g)?.length ?? 0
  const s = tight(source).replaceAll('^(-1)', '')
  // 演算が 3 つ以上の行は、条件でなく、それだけで調べる主張（core の premises.rs の premise と同じ）
  if (2 * (s.match(/[∪∩∖△∘×∂°ᶜ]|\^\(c\)|conj|@cl|@interior/g) ?? []).length + images > 4) return null
  if (/abs|count|[<>+\-⇒⇔∧∨¬,]/.test(s) || (s.match(/[⊂⊆⊃⊇⊊⊋=≠∈∉]/g) ?? []).length !== 1 || (/^(?:[A-Z](?:_\d+)?|∅)=/.test(s) && !/^([A-Z])=.*\1(?![\w])/.test(s)) || (/[∈∉]/.test(s) && !/^[a-z][∈∉]/.test(s))) return null
  return setLetters(source)
})
const settledSet = (r: string, name: string) => (tight(r).startsWith(`${name}=`) && setPremise(r) === null) || tight(r).startsWith(`${name}:`)

/** 決めていない写像の性質だけの行「f は単射」「g∘f は全射」・g∘f={id} の、写像の名前 */
const mapPremise = perText((source): readonly string[] | null => {
  const s = tight(source).replace(/\{([a-z]+)\}/g, '$1')
  const m = /^((?:[a-z]|phi|varphi|psi)(?:∘(?:[a-z]|phi|varphi|psi))*)(?:[はが](?:単射|全射|全単射|連続|連続写像)(?:である)?|=id(?:_\(?[A-Z]\)?)?)$/.exec(s)
  return m === null ? null : m[1].split('∘')
})
/** 下の行の a∼b（「∼ は同値関係」の一覧では、上の行だけを条件にする） */
export const laterRelation = (rows: readonly (string | null)[], k: number, at: number) =>
  k > at && rows[k] !== null && /^[a-z]∼[a-z]$/.test(tight(rows[k]!)) && rows.some((r) => r !== null && tight(r).startsWith('∼') && r.includes('同値関係'))

/** 集合の関係・言葉の条件・写像の性質・a∼b の行か */
export const isSetPremise = (source: string) => setPremise(source) !== null || /^[a-z]∼[a-z]$/.test(tight(source)) || /^∼は.*同値関係/.test(tight(source)) || mapPremise(source) !== null

/** 行 `at` に渡す、集合・関係の条件の行の番号 */
export function setPremisesFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || !/[=<>≤≥≠⊂⊆⊃⊇⊊⊋∈∉∼はが]/.test(own)) return []
  const text = tight(own)
  const out: number[] = []
  // 中身を決めていない集合の文: 上の行の関係のうち、名前でつながるもの
  const sets = new Set(setLetters(own) ?? [])
  const decided = (names: Iterable<string>) => [...names].some((n) => values.has(n) || rows.some((r, k) => r !== null && k !== at && settledSet(r, n)))
  if (sets.size > 0 && !decided(sets)) {
    for (let grown = true; grown; ) {
      grown = false
      rows.slice(0, at).forEach((r, k) => {
        const by = r === null || r.includes('\n') || out.includes(k) ? null : setPremise(r)
        if (by === null || !by.some((n) => sets.has(n)) || decided(by)) return
        out.push(k)
        by.forEach((n) => sets.add(n))
        grown = true
      })
    }
  }
  // 決めていない写像の性質: この行の f(…)・g∘f・「f が単射」の f
  const plain = [text, ...out.map((k) => tight(rows[k]!))].join(' ').replace(/\{([a-z]+)\}/g, '$1')
  const applied = new Set([...plain.matchAll(/(?<![A-Za-z@])(phi|varphi|psi|[a-z])(?=\^\(-1\)|\(|∘|[はが](?:単射|全射|全単射|連続))|(?<=∘)(phi|varphi|psi|[a-z])(?![A-Za-z])/g)].map((m) => m[1] ?? m[2]))
  const undecided = (n: string) => !rows.some((r) => r !== null && new RegExp(`^${n}(?:\\([a-z,]+\\))?=`).test(tight(r).replace(/\{([a-z]+)\}/g, '$1')))
  if (applied.size > 0) rows.slice(0, at).forEach((r, k) => {
    const by = r === null || r.includes('\n') || out.includes(k) ? null : mapPremise(r)
    if (by !== null && by.some((n) => applied.has(n)) && by.every(undecided)) out.push(k)
  })
  // 「∼ は同値関係」の下の a∼b・b∼c（core/src/textbook/first_order）
  if (text.includes('∼') && !text.includes('同値関係') && rows.some((r) => r !== null && tight(r).startsWith('∼') && r.includes('同値関係')) && !rows.some((r) => r !== null && /∼.*⇔/.test(r))) {
    rows.forEach((r, k) => r !== null && k < at && !r.includes('\n') && r.includes('∼') && !out.includes(k) && out.push(k))
  }
  return out
}
