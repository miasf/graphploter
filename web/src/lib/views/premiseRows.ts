// 公式の行に、その前提の行を渡す（読む側は core/src/textbook/chance.rs と letter_rows.rs）。どちらも名前を決める行ではないので、定義としては渡らない
//
// | 行 | 渡す行 |
// |---|---|
// | P(A∪B)=P(A)+P(B)・V[X+Y]=V[X]+V[Y] | A∩B=∅・A⊂B・X⟂Y |
// | (a-m)^2+(b-m)^2=(a-b)^2/2 | m=(a+b)/2（a・b の値が決まっていない式） |
// | {alpha}^(2)+{beta}^(2)=5 | {alpha}+{beta}=3・{alpha}{beta}=2（上の行の、値の決まっていない文字の等式。core/src/textbook/given_equations.rs） |
// | A∪B=B・x∈B | A⊂B・A∩C=B∩C・x∈A（中身を決めていない集合の関係。core/src/views/any_letters/premises.rs） |
// | sin(A+B)=sin C | A+B+C=pi（core/src/textbook/angle_equations.rs） |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
/** 確率・期待値・分散・共分散を使う行か */
const chance = (s: string) => /(?<![A-Za-z{@_])P\(|@prob\(|(?<![A-Za-z{@_])[EV]\[|@mean\(|@var\(|\{(?:Var|Cov|Corr)\}\(|(?<![A-Za-z{@_])(?:Var|Cov|Corr)\(/.test(s)
/** 大文字の事象・確率変数だけの関係 A∩B=∅・A⊂B・X⟂Y */
const relation = (s: string) => /^(?:[A-Z](?:_\d|\d)?|[∩∪∅=⊆⊂⟂()]|\{Omega\})+$/.test(s) && (/[⟂⊆⊂]/.test(s) || /=∅$/.test(s)) && !/^[A-Z](?:_\d|\d)?=/.test(s)
const named = perText((source): Readonly<{ name: string; by: string }> | null => {
  const m = /^([a-wA-DF-HJ-Z]|[a-z]\d|conj\([a-v]\)|\{(?:bar_\w|hat_\w|mu|sigma|lambda|alpha|beta|gamma|delta|theta|rho|omega)\}|mu|sigma|theta|rho|phi)=([^=<>≤≥≠∈@⟦[{;,⦃]+)$/.exec(tight(source))
  return m === null || !/[a-z]/.test(m[2]) ? null : { name: m[1], by: m[2] }
})
const mentions = (s: string, name: string) => new RegExp(String.raw`(?<![A-Za-z{@_])${name.replace(/[{}()]/g, '\\$&')}(?![\w}])`).test(s)

const GREEK = 'alpha|beta|gamma|delta|lambda|theta|phi|mu|nu|rho|sigma|tau|omega'
const TRIG = /(?<![A-Za-z])(?:sin|cos|tan|cot|sec|csc)(?![a-z])/g
/** 座標でない文字の、四則と累乗（と三角関数）だけの等式なら、その文字。三角形の角 A+B+C=pi の大文字も */
const equated = perText((source): readonly string[] | null => {
  const s = tight(source)
  const trig = source.search(TRIG) >= 0
  const angles = trig || /^[A-Z\d+\-*/().]+=[\d*/().{}]*pi[\d*/().{}]*$/.test(s)
  if (!(trig ? /^[^=≠]+(?:=[^=≠]+)+$/ : /^[^=≠]+[=≠][^=≠]+$/).test(s) || !/^[\w{}()+\-*/^.=≠·]+$/.test(s) || s.includes('_') || /^\{?[a-z]+\}?=-?[\d.]+$/.test(s)) return null
  const greek = new RegExp(`\\{?(?:${GREEK})\\}?(?![a-z])`, 'g')
  const plain = angles ? source.replace(TRIG, ' ').replace(/sqrt|\{?pi\}?(?![a-z])/g, ' ') : s
  const capitals = angles ? (plain.match(/[A-DF-HK-Z]/g) ?? []) : []
  const rest = plain.replace(greek, ' ').replace(/[A-DF-HK-Z]/g, (c) => (angles ? ' ' : c))
  if (/[A-Zxyzei{}]|[a-z]\(.*,|[fghu]\(/.test(rest) || /[a-z]{4}/.test(rest)) return null
  const out = new Set([...(plain.match(greek) ?? []).map((g) => g.replace(/[{}]/g, '')), ...capitals, ...(rest.match(/[a-z]/g) ?? [])])
  return out.size > 0 ? [...out] : null
})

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

/** ほかの行の前提になりうる行か */
export const isPremiseRow = (source: string | null) => source !== null && !source.includes('\n') && (relation(tight(source)) || setPremise(source) !== null || /^[a-z]∼[a-z]$/.test(tight(source)) || /^∼は.*同値関係/.test(tight(source)) || mapPremise(source) !== null || named(source) !== null || equated(source) !== null)

/** 行 `at` に渡す前提の行の番号。`values` は値の決まっている名前（スライダー） */
export function premiseRowsFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || !/[=<>≤≥≠⊂⊆⊃⊇⊊⊋∈∉∼はが]/.test(own)) return []
  let text = tight(own)
  const out: number[] = []
  if (chance(text)) rows.forEach((r, k) => r !== null && k !== at && !r.includes('\n') && relation(tight(r)) && out.push(k))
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
  // 上の行の等式のうち、文字でつながるもの
  const letters = new Set(equated(own) ?? [])
  if (letters.size > 0 && ![...letters].some((n) => values.has(n))) {
    for (let grown = true; grown; ) {
      grown = false
      rows.slice(0, at).forEach((r, k) => {
        const by = r === null || r.includes('\n') || out.includes(k) || named(r) !== null ? null : equated(r)
        if (by === null || !by.some((n) => letters.has(n)) || by.some((n) => values.has(n))) return
        out.push(k)
        by.forEach((n) => letters.add(n))
        grown = true
      })
    }
  }
  if (named(own) !== null) return out.sort((a, b) => a - b)
  // 使う名前の行と、その右辺が使う名前の行
  for (let grown = true; grown; ) {
    grown = false
    rows.forEach((r, k) => {
      const row = r === null || k === at || r.includes('\n') || out.includes(k) ? null : named(r)
      if (row === null || values.has(row.name) || !mentions(text, row.name) || mentions(row.by, row.name)) return
      out.push(k)
      text += ` ${row.by}`
      grown = true
    })
  }
  return out.sort((a, b) => a - b)
}
