// 公式の行に、その前提の行を渡す（読む側は core/src/textbook/chance.rs と letter_rows.rs）。どちらも名前を決める行ではないので、定義としては渡らない
//
// | 行 | 渡す行 |
// |---|---|
// | P(A∪B)=P(A)+P(B)・V[X+Y]=V[X]+V[Y] | A∩B=∅・A⊂B・X⟂Y |
// | P(abs(X-mu)>=k sigma)<=1/k^2・rho(X,Y)=0 | 上の行の、同じ確率変数の符号と平均などの名前 X>=0・E[X]=mu・V[X]=sigma^2・{Cov}(X,Y)=0（chanceRows.ts） |
// | (a-m)^2+(b-m)^2=(a-b)^2/2 | m=(a+b)/2（a・b の値が決まっていない式） |
// | {alpha}^(2)+{beta}^(2)=5 | {alpha}+{beta}=3・{alpha}{beta}=2（上の行の、値の決まっていない文字の等式。core/src/textbook/given_equations.rs） |
// | sin(A+B)=sin C | A+B+C=pi（core/src/textbook/angle_equations.rs） |
// | @int(x,0,2pi) (sin(nx)^(2))=pi・max(a,b)=a | n∈ℕ・a>b（名前でつながる上の行。行の形によらない決まり linkedRows.ts と core/src/textbook/letter_conditions.rs） |
// | S_(ij)A_(ij)=0・dF=0 | S_(ij)=S_(ji)・F=dA（core/src/any_tensor.rs。tensorPremises.ts） |
// | A∩B=A・b^(2)>4 | A={1,2} の下の A⊂B・スライダー a の下の b>a（halfKnown.ts） |
// | abs({vec_a}+{vec_b})=…・(A+B)^(2)=…・a+b>=4 | {vec_a}*{vec_b}=0・AB=BA・a>0 と ab=4（core/src/textbook/above.rs） |
// | e^(2)=1/4・a+a'=5・a∣bc⇒a∣c | e=1/2・a'=3・(a,b)=1（meaningPremises.ts と core/src/meanings.rs） |
// | f(A) は連結・F はコンパクト | f は連続・A は連結・K はコンパクト・F⊂K（spacePremises.ts と core/src/textbook/spaces.rs） |

import { withoutWords } from '../wordedClaims.ts'
import { perText } from '../perText.ts'
import { chanceClaim, isChancePremise, chanceRowsFor } from './chanceRows.ts'
import { isConditionRow, conditionRowsFor } from './matrixPremises.ts'
import { isParametricRow, parametricRowsFor } from './parametricRows.ts'
import { isComplexPremise, complexPremisesFor } from './complexPremises.ts'
import { isGivenRow, givenRowsFor } from './givenRows.ts'
import { isMotionRow, motionRowsFor } from './motionRows.ts'
import { conditionRowsFor as schoolRowsFor, mayCondition } from './conditionRows.ts'
import { isAnalysisPremise, analysisPremisesFor } from './analysisPremises.ts'
import { isTensorPremise, tensorPremisesFor } from './tensorPremises.ts'
import { laterRelation } from './laterRelation.ts'
import { isLinkedRow, linkedRowsFor } from './linkedRows.ts'
import { isSymbolRow, symbolRowsFor } from './symbolRows.ts'
import { isLawPremise, lawPremisesFor } from './lawPremises.ts'
import { isSpacePremise, isSpaceWord, spacePremisesFor } from './spacePremises.ts'
import { halfPremisesFor, isHalfPremise } from './halfKnown.ts'
import { isSightRow, sightRowsFor } from './sightRows.ts'
import { declaredRowsFor, isDeclaredRow } from './declaredRows.ts'
import { isMeaningPremise, meaningPremisesFor } from './meaningPremises.ts'
import { isParallelRow, isPointRow, parallelRowsFor, pointRowsFor } from './pointRows.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
/** 確率・期待値・分散・共分散を使う行か */
const chance = (s: string) => /(?<![A-Za-z{@_])P\(|@prob\(|(?<![A-Za-z{@_])[EV]\[|@mean\(|@var\(|\{(?:Var|Cov|Corr)\}\(|(?<![A-Za-z{@_])(?:Var|Cov|Corr)\(/.test(s)
/** 大文字の事象・確率変数だけの関係 A∩B=∅・A⊂B・X⟂Y */
const relation = (s: string) => /^(?:[A-Z](?:_\d|\d)?|[∩∪∅=⊆⊂⟂()]|\{Omega\})+$/.test(s) && (/[⟂⊆⊂]/.test(s) || /=∅$/.test(s)) && !/^[A-Z](?:_\d|\d)?=/.test(s)
const named = perText((source): Readonly<{ name: string; by: string }> | null => {
  const m = /^([a-wA-DF-HJ-Z]|[a-z]\d|conj\([a-v]\)|\{(?:bar_\w|hat_\w|mu|sigma|lambda|alpha|beta|gamma|delta|theta|rho|omega)\}|mu|sigma|theta|rho|phi)=([^=<>≤≥≠∈@⟦[{;,⦃]+)$/.exec(tight(source))
  return m === null || !/[a-z]/.test(m[2]) ? null : { name: m[1], by: m[2] }
})
/** 極座標の曲線の行: r と θ だけの、r について解いた式 */
const polar = perText((source) => /^r=[^=<>≤≥≠]+$/.test(tight(source)) && /theta/.test(source) && !/r/.test(tight(source).slice(1).replace(/sqrt|arc(?:sin|cos|tan)/g, '')))
/** 文字どうしだけの等式 a=b・a=-b */
const ALIAS = /^(?:[a-wA-DF-HJ-Z]|\{[a-z]+\}|mu|sigma|theta|rho|phi)=-?(?:[a-z]|\{[a-z]+\}|mu|sigma|theta|rho|phi)$/
/** 行 `k` の a=b は、上の行 `at`（a²=b²）から出る結論か。決める行として渡すと、条件の行が b²=b² になり、いつも真になる */
export const isConclusion = (rows: (string | null)[], k: number, at: number, values: ReadonlySet<string>): boolean =>
  k > at && at >= 0 && rows[k] !== null && ALIAS.test(tight(rows[k]!)) && linkedAbove(rows, k, values).includes(at)
const mentions = (s: string, name: string) => new RegExp(String.raw`(?<![A-Za-z{@_])${name.replace(/[{}()]/g, '\\$&')}(?![\w}])`).test(s)

const GREEK = 'alpha|beta|gamma|delta|lambda|theta|phi|mu|nu|rho|sigma|tau|omega'
/** 1 つの文字に数を入れる行 a=4・{alpha}=0.5（ab=4 は積の条件） */
const VALUE = new RegExp(String.raw`^(?:[a-z]|\{?(?:${GREEK})\}?)=-?[\d.]+$`)
const TRIG = /(?<![A-Za-z])(?:sin|cos|tan|cot|sec|csc)(?![a-z])/g
/** 座標でない文字の、四則と累乗（と三角関数）だけの等式なら、その文字。三角形の角 A+B+C=pi の大文字も */
const equated = perText((source): readonly string[] | null => {
  const s = tight(source)
  const trig = source.search(TRIG) >= 0
  const angles = trig || /^[A-Z\d+\-*/().]+=[\d*/().{}]*pi[\d*/().{}]*$/.test(s)
  if (!(trig ? /^[^=≠]+(?:=[^=≠]+)+$/ : /^[^=≠]+[=≠][^=≠]+$/).test(s) || !/^[\w{}()+\-*/^.=≠·]+$/.test(s) || s.includes('_') || VALUE.test(s)) return null
  const greek = new RegExp(`\\{?(?:${GREEK})\\}?(?![a-z])`, 'g')
  const plain = angles ? source.replace(TRIG, ' ').replace(/sqrt|\{?pi\}?(?![a-z])/g, ' ') : s
  const capitals = angles ? (plain.match(/[A-DF-HK-Z]/g) ?? []) : []
  const rest = plain.replace(greek, ' ').replace(/[A-DF-HK-Z]/g, (c) => (angles ? ' ' : c))
  if (/[A-Zxyzei{}]|[a-z]\(.*,|[fghu]\(/.test(rest) || /[a-z]{4}/.test(rest)) return null
  const out = new Set([...(plain.match(greek) ?? []).map((g) => g.replace(/[{}]/g, '')), ...capitals, ...(rest.match(/[a-z]/g) ?? [])])
  return out.size > 0 ? [...out] : null
})

const VECTOR = /\{vec_[a-z]\}/g
/** 行列の行のしるし（above.rs と同じ）: 転置・単位行列・零行列・AB=BA・det・tr・rank */
const matrixSign = (s: string) => /\^\(T\)|@(?:det|tr|rank)|(?<![A-Za-z{@_])[IO](?![a-z_(])/.test(s) || /^([A-Z])([A-Z])=\2\1$/.test(s)
/** ベクトル・行列・合同式・整除・大小の、座標でない文字だけの主張なら、その文字（above.rs の claim と同じ） */
const stated = perText((source): readonly string[] | null => {
  const s = tight(source).replace(/@(?:norm|tr|det|rank)(?![a-z])/g, '#')
  const words = /gcd|lcm|mod\(/.test(s)
  if (!/[=≠<>≤≥∣⟂]/.test(s) || /[@⦃⟦[;∈∉…'ʹ⇒⇔∨¬∪∩∅⊂⊆_]/.test(s.replace(VECTOR, '')) || (!words && s.includes(',')) || VALUE.test(s)) return null
  const greek = new RegExp(`\\{?(?:${GREEK})\\}?(?![a-z])`, 'g')
  const plain = s.replace(/gcd|lcm|mod|abs|sqrt|floor/g, ' ').replace(/\^\(T\)/g, ' ')
  const rest = plain.replace(VECTOR, ' ').replace(greek, ' ')
  if (/[xyzwei{}]|[fghu]\(/.test(rest) || /[a-z]{4}/.test(rest)) return null
  const out = new Set([...(plain.match(VECTOR) ?? []), ...(plain.replace(VECTOR, ' ').match(greek) ?? []).map((g) => g.replace(/[{}]/g, '')), ...(rest.match(/[A-Za-z]/g) ?? [])])
  return out.size > 0 ? [...out] : null
})
/** 行が決める・宣言する名前（a=…・A=…・{vec_a}=…・a, b∈ℝ） */
const settled = perText((source): readonly string[] => {
  const s = tight(source)
  // 写像の行 D:V→V, p↦p'
  const arrow = /^@arrow([A-Za-z])=|^([A-Za-z]):[^=]*→/.exec(s)
  if (arrow !== null) return [arrow[1] ?? arrow[2]]
  const own = /^(\{vec_[a-z]\}|[A-Za-z]|\{?(?:[a-z]{2,7})\}?)=([^=]+)$/.exec(s)
  if (own !== null && !mentions(own[2], own[1])) return [own[1].startsWith('{vec_') ? own[1] : own[1].replace(/[{}]/g, '')]
  const declared = /^([^∈@⦃(]+)∈/.exec(s)
  return declared === null ? [] : declared[1].split(',').map((n) => (n.startsWith('{vec_') ? n : n.replace(/[{}]/g, '')))
})
/** 値も宣言も無い文字だけの主張 */
const open = (source: string, known: ReadonlySet<string>) => {
  const letters = stated(source)
  return letters === null || letters.some((n) => known.has(n)) ? null : letters
}
/** 値の決まっている名前と、行が決める・宣言する名前 */
const knownIn = (rows: (string | null)[], values: ReadonlySet<string>) => new Set([...values, ...rows.flatMap((r) => (r === null || r.includes('\n') ? [] : settled(r)))])

/** 条件として渡している行のうち、単独では「どの値でも」の主張と読まれる行か。値の決まった文字と決まっていない文字の混ざった a+b=c も */
export const isOpenClaim = (rows: (string | null)[], at: number, values: ReadonlySet<string>) => {
  const r = rows[at]
  if (r === null || r === undefined) return false
  const letters = equated(r)
  if (letters !== null) return letters.some((n) => values.has(n)) && letters.some((n) => !values.has(n))
  return open(r, knownIn(rows, values)) !== null
}

/** 数 e を決めた行 e=3。e のある下の行に渡す（自然対数の底では成り立たないときの読み直し。core/src/second_reading/usual.rs） */
const ownBase = (source: string | null) => source !== null && /^e=[-\d./()+*^]+$/.test(tight(source))
const usesBase = (source: string) => /(?<![A-Za-z{@_])e(?![a-z(_])/.test(source)

/** 分野ごとの前提の行（ほかのファイル）: なりうる行か・行 `at` に渡す行の番号 */
type Field = Readonly<{ is: (source: string) => boolean; rowsFor: (rows: (string | null)[], at: number, values: ReadonlySet<string>) => number[] }>
const FIELDS: readonly Field[] = [
  { is: isChancePremise, rowsFor: chanceRowsFor },
  { is: isMotionRow, rowsFor: motionRowsFor },
  { is: isGivenRow, rowsFor: givenRowsFor },
  { is: isComplexPremise, rowsFor: complexPremisesFor },
  { is: isParametricRow, rowsFor: (rows, at) => parametricRowsFor(rows, at) },
  { is: isConditionRow, rowsFor: conditionRowsFor },
  { is: (source) => source !== null && mayCondition(source), rowsFor: schoolRowsFor },
  { is: isLawPremise, rowsFor: lawPremisesFor },
  { is: (source) => source !== null && isSpacePremise(source), rowsFor: spacePremisesFor },
  { is: isHalfPremise, rowsFor: halfPremisesFor },
  { is: isPointRow, rowsFor: pointRowsFor },
  { is: isSightRow, rowsFor: sightRowsFor },
  { is: (source) => source !== null && isMeaningPremise(source), rowsFor: (rows, at) => meaningPremisesFor(rows, at) },
  { is: (source) => source !== null && isParallelRow(source), rowsFor: (rows, at) => parallelRowsFor(rows, at) },
  { is: ownBase, rowsFor: (rows, at) => (!ownBase(rows[at]!) && usesBase(rows[at]!) ? rows.flatMap((r, k) => (k < at && ownBase(r) ? [k] : [])) : []) },
  { is: isSymbolRow, rowsFor: (rows, at) => symbolRowsFor(rows, at) },
  { is: isAnalysisPremise, rowsFor: analysisPremisesFor },
  { is: isTensorPremise, rowsFor: (rows, at) => tensorPremisesFor(rows, at) },
  // 行の形によらない決まり。上の決まりは、座標・名前を決める形の行を条件に読む分野だけ
  // 集合の言葉「連結・コンパクト」の行どうしは、渡さない行（「ならば」の文・決めた集合）まで spacePremises.ts が決めている
  { is: isLinkedRow, rowsFor: (rows, at, values) => linkedRowsFor(rows, at, values).filter((k) => !(isSpaceWord(rows[at]!) && isSpaceWord(rows[k]!))) },
  { is: isDeclaredRow, rowsFor: declaredRowsFor },
]

/** ほかの行の前提になりうる行か */
export const isPremiseRow = (source: string | null) =>
  source !== null && !source.includes('\n') && (relation(tight(source)) || named(source) !== null || equated(source) !== null || stated(source) !== null || FIELDS.some((f) => f.is(source)))

/** 行 `at` に渡す前提の行の番号。`values` は値の決まっている名前（スライダー） */
export function premiseRowsFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  // 教科書の文のままの行（wordedClaims.ts）は、言葉の文で見る
  rows = rows.map((r) => (r === null ? r : withoutWords(r)))
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  // 曲線を並べた r=1+cos θ と r=2cos θ は、条件と結論ではない
  if (polar(own)) rows = rows.map((r, k) => (r !== null && k !== at && polar(r) ? null : r))
  return [...new Set([...formulaRowsFor(rows, at, values), ...FIELDS.flatMap((f) => f.rowsFor(rows, at, values))])].filter((k) => !laterRelation(rows, k, at)).sort((a, b) => a - b)
}

/** 確率・名前の式・等式・大小の前提 */
function formulaRowsFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || !/[=<>≤≥≠∣⟂]/.test(own)) return []
  const out = linkedAbove(rows, at, values)
  let text = tight(own)
  if (chance(text) || chanceClaim(own)) rows.forEach((r, k) => r !== null && k !== at && !r.includes('\n') && relation(tight(r)) && out.push(k))
  if (named(own) !== null) return out.sort((a, b) => a - b)
  // 使う名前の行と、その右辺が使う名前の行
  for (let grown = true; grown; ) {
    grown = false
    rows.forEach((r, k) => {
      const row = r === null || k === at || r.includes('\n') || out.includes(k) ? null : named(r)
      if (row === null || values.has(row.name) || !mentions(text, row.name) || mentions(row.by, row.name) || isConclusion(rows, k, at, values)) return
      out.push(k)
      text += ` ${row.by}`
      grown = true
    })
  }
  return out.sort((a, b) => a - b)
}

/** 上の行の等式・条件のうち、行 `at` と文字でつながるもの */
function linkedAbove(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  const out: number[] = []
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
  // ベクトル・行列・合同式・整除・大小の条件（above.rs）。等式だけでつながるものは、上で足した
  const known = knownIn(rows, values)
  const mine = open(own, known)
  if (mine !== null) {
    const all = new Set(mine)
    const more: number[] = []
    for (let grown = true; grown; ) {
      grown = false
      rows.slice(0, at).forEach((r, k) => {
        const by = r === null || r.includes('\n') || more.includes(k) ? null : open(r, known)
        if (by === null || !by.some((n) => all.has(n))) return
        more.push(k)
        by.forEach((n) => all.add(n))
        grown = true
      })
    }
    const capital = [...all].some((n) => /^[A-Z]$/.test(n))
    if (!capital || [own, ...more.map((k) => rows[k]!)].some((r) => matrixSign(tight(r)))) more.forEach((k) => !out.includes(k) && out.push(k))
  }
  return out
}
