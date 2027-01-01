// 中身を決めていない集合・関係の主張に渡す条件の行（premiseRows.ts の一覧から使う。読む側は core/src/views/any_letters/premises.rs と core/src/textbook/first_order）
//
// | 行 | 渡す行 |
// |---|---|
// | A∪B=B・x∈B | A⊂B・A∩C=B∩C・x∈A |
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
  const s = tight(source).replaceAll('^(-1)', '')
  // 演算が 3 つ以上の行は、条件でなく、それだけで調べる主張（core の premises.rs の premise と同じ）
  if ((s.match(/[∪∩∖△∘×∂°ᶜ]|\^\(c\)|conj|@cl|@interior/g) ?? []).length > 2) return null
  if (/abs|count|[<>+\-⇒⇔∧∨¬,]/.test(s) || (s.match(/[⊂⊆⊃⊇⊊⊋=≠∈∉]/g) ?? []).length !== 1 || (/^(?:[A-Z](?:_\d+)?|∅)=/.test(s) && !/^([A-Z])=.*\1(?![\w])/.test(s)) || (/[∈∉]/.test(s) && !/^[a-z][∈∉]/.test(s))) return null
  return setLetters(source)
})
const settledSet = (r: string, name: string) => (tight(r).startsWith(`${name}=`) && setPremise(r) === null) || tight(r).startsWith(`${name}:`)

/** 集合の関係・言葉の条件・a∼b の行か */
export const isSetPremise = (source: string) => setPremise(source) !== null || /^[a-z]∼[a-z]$/.test(tight(source))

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
  // 「∼ は同値関係」の下の a∼b・b∼c（core/src/textbook/first_order）
  if (text.includes('∼') && !text.includes('同値関係') && rows.some((r) => r !== null && tight(r).startsWith('∼') && r.includes('同値関係')) && !rows.some((r) => r !== null && /∼.*⇔/.test(r))) {
    rows.forEach((r, k) => r !== null && k < at && !r.includes('\n') && r.includes('∼') && !out.includes(k) && out.push(k))
  }
  return out
}
