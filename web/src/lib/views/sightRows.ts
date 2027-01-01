// 上の行のうち、読む側が core/src/first_sight の段のもの（kc35）。どれも名前を決める行ではないので、定義としては渡らない
//
// | 行 | 渡す行 |
// |---|---|
// | sigma tau=tau sigma | sigma,tau∈S_3 と、同じ文字の等式（permutation_words.rs） |
// | a^(2)=b^(2)+c^(2)-2bc cos A | △ABC（forms.rs の triangle） |
// | @diff(x) u=@diff(y) v | f(x+iy)=u+iv（forms.rs の real_and_imaginary） |
// | abs(@cl(A∪B))=5 | abs(A∩B)=10・abs(U)=50（venn_counts.rs） |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))

const declared = (s: string) => /^(.+)∈S_(?:\d+|\(?[a-z]\)?)$/.exec(tight(s))?.[1].split(',').map((n) => n.replace(/[{}]/g, '')) ?? null
const isTriangle = (s: string) => tight(s) === '△ABC'
const isParts = (s: string) => /^[a-zA-Z]\((?:x\+iy|x\+yi|z)\)=u\+(?:iv|vi)$/.test(tight(s))
/** 集合の要素の個数の等式（個数と数だけ） */
const isCount = (s: string) => /^(?:abs|\{count\}|n)\((?:[A-Z∪∩∖△ᶜ()]|@cl|conj|\^\(c\))+\)=\d+$/.test(tight(s))

export const isSightRow = (source: string | null) => source !== null && !source.includes('\n') && (declared(source) !== null || isTriangle(source) || isParts(source) || isCount(source))

/** 行の中の名前（1 文字か、ギリシャ文字） */
const names = (s: string) => new Set((s.replace(/@\w+|abs|sin|cos|tan|\{count\}/g, ' ').match(/[a-z]{3,}|[A-Za-z]/g) ?? []))

export function sightRowsFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || !/[=<>≤≥≠]/.test(own)) return []
  const used = names(own)
  const counted = isCount(own) || /^(?:abs|\{count\}|n)\([A-Z∪∩∖△()]+\)(?:[<>≤≥]=?|≠)\d+$/.test(tight(own))
  const plain = [...used].every((n) => ['a', 'b', 'c', 'A', 'B', 'C', 'R', 'S', 'r'].includes(n) && !values.has(n))
  const out: number[] = []
  const permuted = new Set<string>()
  rows.forEach((r, k) => {
    if (r === null || k >= at || r.includes('\n')) return
    const letters = declared(r)
    if (letters?.some((n) => used.has(n))) {
      out.push(k)
      letters.forEach((n) => permuted.add(n))
    } else if (isTriangle(r) && plain && [...used].some((n) => /^[abcABC]$/.test(n))) out.push(k)
    else if (isParts(r) && (used.has('u') || used.has('v')) && own.includes('@diff(')) out.push(k)
    else if (isCount(r) && counted) out.push(k)
  })
  // 置換の文字の等式 σ²=e
  if (permuted.size > 0)
    rows.forEach((r, k) => {
      if (r === null || k >= at || out.includes(k) || r.includes('\n') || !/^[^=<>≤≥≠∈]+=[^=<>≤≥≠∈]+$/.test(r)) return
      const of = [...names(r)].filter((n) => n !== 'e' && n !== 'id')
      if (of.length > 0 && of.every((n) => permuted.has(n))) out.push(k)
    })
  return out
}
