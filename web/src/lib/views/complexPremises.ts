// 複素数の文に、その条件・文字の決め方の行を渡す（読む側は core/src/complex_given.rs）。名前を決める行ではないので、定義としては渡らない
//
// | 行 | 渡す上の行 |
// |---|---|
// | |zw|=1 | |z|=|w|=1・|z|=1 と |w|=1 |
// | \bar z=1/z・z^n=r^n e^{inθ} | |z|=1・z=re^{iθ}・z=x+iy |
// | Arg(zw)=Arg z+Arg w | Re z>0・Re w>0 |
//
// 上の行だけを、同じ文字でつながる限りたどる。z・w だけの実数の図の行（z=x^2+y^2 など）は、複素数の行ではないので渡さない

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
/** 決めていない複素数の文字 */
const PLANE = /(?<![A-Za-z{_])(?:z|w)(?:_\d)?(?![A-Za-z_(]*[}])|\{(?:omega|zeta)\}/
/** 複素数の記号。i は、単語の中の字を除く */
const SIGN = /conj\(|abs\(|(?<![A-Za-z{@])(?:Re|Im)[ (]|\{(?:Arg|Log)\}/
const WORDS = /@\w+|\{\w+\}|\b(?:conj|abs|sqrt|sinh?|cosh?|tanh?|cot|sec|csc|arctan|arcsin|arccos|ln|log|exp|pi|gamma|theta|phi|Re|Im|mod)\b/g
// Σ_(i=1)^n の i は番号
const imaginary = (s: string) => !/@(?:sum|prod)\(\s*i\s*,/.test(s) && /i/.test(s.replace(WORDS, ' ').replace(/[∞∣]/g, ' '))
const GREEK = 'alpha|beta|gamma|delta|lambda|theta|varphi|phi|psi|mu|nu|rho|sigma|tau|omega|zeta|xi'

/** 複素数の関係の行なら、出てくる文字。そうでなければ null */
const letters = perText((source): readonly string[] | null => read(source, false))
/** 自分の行は、z^(3)=1⇒z=1 のような「ならば」の文・番号の付いた z_1 だけの文も */
const ownLetters = perText((source): readonly string[] | null => read(source, true))
function read(source: string, own: boolean): readonly string[] | null {
  const s = tight(source)
  if (source.includes('\n') || !/[=<>≤≥≠]/.test(s) || /[⦃⟦∈∣∨¬⇔…∅∪∩;'@∞]|vec_/.test(s.replace(/@(?:sum|prod|intset|int|res|lim)\(|;\{d_\w+\}|∞/g, ''))) return null
  // 名前を決める行 T(z)=…（z conj(z)=1 は、z と共役の積）
  if (/^\s*(?:[A-Za-z](?:_\d+)?|\{(?!Arg|Log)\w+\})\s*\([^()=]*\)\s*=/.test(source)) return null
  // z・ω だけの式。累乗の番号 n は文字でもよい（z^n=1）
  const only = /^(?:[zw\d+\-*/()=≠]|\^\([\da-dkmnpqs+-]+\)|\{(?:omega|zeta)\})+$/.test((own ? s.replace(/([zw])_\d/g, '$1').replaceAll('⇒', '=') : s).replace(/sqrt(?=\()/g, '')) && /\^|\/|[zw].*[zw]/.test(s)
  if (!SIGN.test(source) && !imaginary(source) && !only && !/^(?:[zw]|\{(?:omega|zeta)\})≠/.test(s)) return null
  const names = new Set<string>()
  const plain = source.replace(new RegExp(String.raw`\{?(?<![A-Za-z])(${GREEK})(?![a-z])\}?`, 'g'), (_, n: string) => (names.add(n), ' '))
  for (const c of plain.replace(WORDS, ' ').match(/[a-zA-Z](?:_\d)?/g) ?? []) if (!/^[ei]$/.test(c)) names.add(c)
  return names.size > 0 && names.size <= 6 ? [...names] : null
}

/** 複素数の条件の行か（値の決まっていない文字があっても、誤りではない） */
export const isComplexPremise = (source: string | null) => source !== null && letters(source) !== null && (PLANE.test(source) || SIGN.test(source))

/** 行 `at` に渡す、上の条件の行の番号 */
export function complexPremisesFor(rows: readonly (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  // 名前を決める行 z=… は、条件を使わない
  if (own === null) return []
  // z=w も、z の条件の行が上にあれば、確かめる文
  const name = /^\s*([A-Za-z]|\{\w+\})\s*=[^=]*$/.exec(own)?.[1].replace(/[{}]/g, '')
  const again = name !== undefined && /^\s*(?:z|w)\s*=\s*-?\s*(?:z|w)\s*$/.test(own) && rows.slice(0, at).some((r) => r !== null && letters(r)?.includes(name))
  if (name !== undefined && !again && !/^\s*([A-Za-z]|\{\w+\})\s*=.*(?:conj\(\s*\1|abs\(\s*\1)/.test(own)) return []
  const mine = ownLetters(own) ?? (/@(?:sum|prod|intset|int|res)\(/.test(own) && PLANE.test(own) ? [...new Set(own.replace(WORDS, ' ').match(/[a-zA-Z]/g) ?? [])] : null)
  if (mine === null || mine.every((n) => values.has(n))) return []
  const seen = new Set(mine)
  const out: number[] = []
  for (let grown = true; grown; ) {
    grown = false
    rows.slice(0, at).forEach((r, k) => {
      const by = r === null || out.includes(k) ? null : letters(r)
      if (by === null || !by.some((n) => seen.has(n)) || by.every((n) => values.has(n))) return
      out.push(k)
      by.forEach((n) => seen.add(n))
      grown = true
    })
  }
  return out.sort((a, b) => a - b)
}
