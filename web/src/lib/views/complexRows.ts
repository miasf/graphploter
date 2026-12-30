// 名前は付かないが、複素解析の行の読み方を決める行（読む側は core/src/complex_rows.rs）。使う行にだけ、定義の行と一緒に渡す:
//
// - 展開の行 f(z)=Σ c_n(z-a)^n（c_{-1} を使う行へ。f の定義が上にあると「2 つ目の定義」なので、定義としては渡らない）と、円環の行 1<|z|<2
// - 「u+iv が正則」・「v は u の調和共役」・コーシー・リーマンの方程式の 2 行（v を使う行、f′・Df のある行へ）
// - 文字の範囲の行 0<ε<1・r>1（半径が ε の円の上の積分の行へ）
// - 確率微分方程式の初めの値 X(0)=1（方程式の行と、X を使う行へ。X_0=1 はスライダーなので、もう渡っている）
// - 係数の動く方程式 z^4+cz+1=0 の根を追う行と、係数・道・範囲の行（braidRows.ts）
// - 閉路に沿った根の置換の行と方程式・道、複素数の集合に残る文字の値の行 z=4（cutRows.ts）
// - y''=f'f の行と y'=f(y) の行、Q の入った行列の等式と QᵀQ=I の行（expansionRows.ts）
// - 座標だけの多項式の等式 x^2+y^2=0（同じ文字の、ほかの文字も入った等式 x^2+y^2=ε の行へ。ほどき。core/src/views/singular/smoothing.rs）
// - 2 つの番号の漸化式・たたみ込みの決まり・積分の中の文字の条件（shortRows.ts）
// - 複素数の係数の微分方程式 u'=iu と、その条件 u(0)=1（値 u(π) を使う行へ）。実数の方程式も、複素の時間の値 w(i)・w(C(2π))・「w の C に沿った解析接続」を
//   使う行へは、ここから渡す（core/src/complex_rows/time.rs。実数の時間の値は odeConditions.ts が渡す）

import { braidRowsFor, isBraidRow, isMovingEquation } from './braidRows.ts'
import { isShortRow, shortRowsFor } from './shortRows.ts'
import { expansionRowsFor, isExpansionRow } from './expansionRows.ts'
import { cutRowsFor, isCutRow } from './cutRows.ts'
import { perText } from '../perText.ts'

const LETTER = String.raw`(?:[A-Za-z]|\{\w+\})`
/** 展開の行の、係数の文字 */
const COEFFICIENT = new RegExp(String.raw`(${LETTER})_\(\s*([A-Za-z])\s*\)`, 'g')
/** 円環の行 */
const RING = /^[^=∈∣⦃]*abs\([^=]*$/
/** 「〜が正則」（画面は、可逆と同じ `{invertible} (…)` にする） */
const HOLOMORPHIC = /^\s*\{invertible\}|(?:正則(?:関数)?|調和共役|共役調和関数|解析的|holomorphic|analytic)\s*$/
/** 1 つの文字の範囲の行 */
const RANGE = new RegExp(String.raw`^\s*(?:[^<>=∈∣;⦃]+<=?\s*)?(${LETTER})\s*[<>]=?[^<>=∈∣;⦃]+$|^\s*[^<>=∈∣;⦃]+[<>]=?\s*(${LETTER})\s*$|^\s*(${LETTER})\s*∈\s*[[(][^⦃∣]*[\])]\s*$`)
/** コーシー・リーマンの方程式の片方 */
const HALF = String.raw`-?\s*(?:@diff\(\s*[xy]\s*\)\s*\(?\s*${LETTER}\s*\)?|${LETTER}_\(\s*[xy]\s*\))`
const RIEMANN = new RegExp(String.raw`^\s*${HALF}\s*=\s*${HALF}\s*(?:[,∧]\s*${HALF}\s*=\s*${HALF}\s*)?$`)

/** 微分方程式の行の、未知関数の文字（複素数の係数のとき） */
const EQUATION = new RegExp(String.raw`^\s*(?:@diff\(\s*[a-z](?:\s*,\s*\d)?\s*\)\s*\(?\s*)?([A-Za-z])\s*'*\s*(?:\(\s*[a-z]\s*\))?\s*\)?\s*[-+=]`)
/** 条件の行 u(0)=1・u'(0)=i */
const INITIAL = /^\s*([A-Za-z])\s*'*\s*\([^()=]*\)\s*=[^=]+$/

/** 確率過程の初めの値の行 X(0)=1 の、過程の名前（方程式 dX=… の行があるとき） */
const START = /^\s*([A-Z])\s*\(\s*-?[\d.]+\s*\)\s*=[^=]+$/
const FLOW = /^\s*d\s*([A-Z])\s*(?:\(t\)|_\(t\))?\s*=[^=]*(?<![A-Za-z])d\s*(?:W|t(?![A-Za-z]))/
const startOf = perText((r) => START.exec(r)?.[1])
const flowOf = perText((r) => FLOW.exec(r)?.[1])
function started(source: string, rows: readonly (string | null)[]): string | null {
  const v = startOf(source)
  return v !== undefined && rows.some((r) => r !== null && flowOf(r) === v) ? v : null
}

const unknown = perText((source: string): string | null => {
  if (!source.includes('=') || !/'|@diff\(/.test(source) || INITIAL.test(source) && !/^\s*[A-Za-z]\s*'+\s*\(\s*[a-z]\s*\)/.test(source)) return null
  return EQUATION.exec(source)?.[1] ?? null
})

/** 虚数単位を書いているか（名前・命令の中の i を除く） */
const imaginary = (source: string) => /(?<![A-Za-z])i(?![A-Za-z]{2})|(?<![A-Za-z])i(?=[a-z](?![A-Za-z]))/.test(source.replace(/@\w+|\{\w+\}|(?:sin|cos|pi|lim)\b/g, ' '))

/** 「w の C に沿った解析接続」「w(t) を C に沿って続けた値」の、続ける名前 */
const CARRIED = /(?<![A-Za-z_{@])([A-Za-z])\s*'*\s*(?:\(\s*[a-z]\s*\))?\s*[のを][^のを]*に沿/

/** 複素の時間での値 v(i)・v'(1+i) か、経路の途中の値 v(C(2π)) か、経路に沿って続けた値を聞いているか */
export function complexTime(own: string, v: string): boolean {
  if (CARRIED.exec(own)?.[1] === v) return true
  const call = new RegExp(String.raw`(?<![A-Za-z_{@])${v}\s*'*\s*\(`, 'g')
  for (const m of own.matchAll(call)) {
    let depth = 1
    let k = m.index + m[0].length
    const from = k
    for (; k < own.length && depth > 0; k++) depth += own[k] === '(' ? 1 : own[k] === ')' ? -1 : 0
    const inner = own.slice(from, k - 1)
    if (imaginary(inner) || /^\s*(?:[A-Za-z](?:_\w+)?|\{\w+\}(?:_\w+)?)\s*\(/.test(inner) && !/^\s*(?:sin|cos|tan|exp|ln|sqrt|log)/.test(inner)) return true
  }
  return false
}

/** 微分方程式で決まる w の、虚数 i での値の行 w(i)=… の番号（i を引数とする関数の定義ではない） */
export function unitPoints(rows: readonly (string | null)[]): number[] {
  const names = new Set(rows.map((r) => (r === null || r.includes('\n') ? null : unknown(r))).filter((v) => v !== null))
  return names.size === 0 ? [] : rows.flatMap((r, k) => (names.has(/^\s*([A-Za-z])\s*'*\s*\(\s*i\s*\)\s*=/.exec(r ?? '')?.[1] ?? '') ? [k] : []))
}

/** 文の中に、文字 `v`（`c`・`{varepsilon}`）が独りであるか。c_2・c_(-1) も */
function uses(source: string, v: string): boolean {
  const body = v.replace(/[{}]/g, (c) => `\\${c}`)
  return new RegExp(v.startsWith('{') ? body : String.raw`(?<![A-Za-z_@{])${body}(?![A-Za-z}])|(?<![A-Za-z_@{])[a-zA-Z]?i?${body}(?![A-Za-z}])`).test(source)
}

/** 展開の行の係数の文字（展開の行でなければ空） */
const coefficients = perText((source: string): string[] => {
  if (!/@sum(?:set)?\(/.test(source) || !source.includes('=')) return []
  const [left, ...right] = source.split('=')
  if (right.length < 1 || new RegExp(String.raw`^\s*${LETTER}_\(`).test(left)) return []
  return [...source.matchAll(COEFFICIENT)].map((m) => m[1])
})

const rangeLetter = perText((source: string): string | null => {
  const m = RANGE.exec(source)
  const v = m?.[1] ?? m?.[2] ?? m?.[3]
  return v === undefined || /^[xyzt]$/.test(v) ? null : v
})

/** 座標だけの、2 次以上の多項式の等式の、使う座標（ほかの形なら空） */
const coordinateCurve = perText((source: string): string => {
  if (!/^[xyz\d\s.+\-*^()=]+$/.test(source) || source.split('=').length !== 2 || !/\^|[xyz)]\s*[*(]?\s*[xyz(]/.test(source)) return ''
  // y = x² は関数のグラフ（特異点が無い）
  if (source.split('=').some((s) => /^\s*[xyz]\s*$/.test(s))) return ''
  const used = 'xyz'.split('').filter((v) => source.includes(v)).join('')
  return used.length > 1 ? used : ''
})

/** 座標だけの等式 `other` = 0 を、文字の入った等式 `own`（x^2+y^2=ε）に渡すか */
function smooths(own: string, other: string): boolean {
  const used = coordinateCurve(other)
  if (used === '' || /[∈∣⦃⦄@;,'<>≤≥≠]/.test(own) || own.split('=').length !== 2) return false
  const letters = own.replace(/\{\w+\}/g, 'a')
  return 'xyz'.split('').filter((v) => letters.includes(v)).join('') === used && /[a-wA-W]/.test(letters)
}

/** ほかの行の読み方を決める行か */
export const isComplexRow = (source: string | null): boolean => source !== null && (settles(source) || isBraidRow(source) || isCutRow(source))
/** 根を追う行（braidRows.ts）のほかの理由で、読み方を決める行か */
const settles = perText((source) => !source.includes('\n') && (coordinateCurve(source) !== '' || coefficients(source).length > 0 || RING.test(source) && /[<>]/.test(source) || HOLOMORPHIC.test(source) || RIEMANN.test(source) || rangeLetter(source) !== null || unknown(source) !== null || INITIAL.test(source) || START.test(source) || isExpansionRow(source) || isShortRow(source)))

/**
 * 行 `text` が、一覧 `rows` のどれかの行に渡るかもしれないか。係数や点の定義 `c=2`・`p_1=(1,2)` は、係数の動く方程式の行が 1 つも無ければ、
 * どの行にも渡らない（番号の付いた定義が並ぶ一覧で、全部の行の組を調べない）
 */
export const mayReach = (rows: readonly (string | null)[], text: string | null): boolean => text !== null && (settles(text) || isMovingEquation(text) || (isBraidRow(text) && rows.some(isMovingEquation)) || (isCutRow(text) && rows.some((_, k) => cutRowsFor(rows, k).length > 0)))

/** 決めていない関数についての行か（正則・コーシー・リーマンの方程式） */
const unnamed = perText((r) => HOLOMORPHIC.test(r) || RIEMANN.test(r))

/** 行 `at` に渡す行の番号（rows は計算エンジンの式の文。使わない行は null） */
export function complexRowsFor(rows: (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null) return []
  // 読み方を決める行が 1 つも無ければ（ふつうの一覧）、組を調べない
  const moving = isBraidRow(own) && rows.some(isMovingEquation)
  const cuts = cutRowsFor(rows, at)
  if (!moving && !settles(own) && !rows.some((r, k) => r !== null && k !== at && settles(r))) return cuts
  const out = new Set<number>([...cuts, ...braidRowsFor(rows, at), ...expansionRowsFor(rows, at), ...shortRowsFor(rows, at)])
  rows.forEach((r, k) => {
    if (r === null || k === at || r.includes('\n')) return
    if (smooths(own, r)) out.add(k)
    const process = started(r, rows)
    if (process !== null && new RegExp(String.raw`(?<![A-Za-z_@{])d?${process}(?![A-Za-z}])`).test(own)) out.add(k)
    if (coefficients(r).some((c) => new RegExp(String.raw`(?<![A-Za-z_@{])${c.replace(/[{}]/g, (b) => `\\${b}`)}_`).test(own))) out.add(k)
    if (unnamed(r)) {
      // 決めていない関数の行だけ（v・f′(z)・Df）
      const names = new Set([...r.replace(/\{invertible\}|@\w+/g, ' ').matchAll(/[A-Za-z]/g)].map((m) => m[0]).filter((c) => !/[ixyz]/.test(c)))
      // f=u+iv と書いて f の正則を言う行は、u・v の行にも
      for (const n of [...names]) {
        const right = rows.find((s) => s !== null && new RegExp(String.raw`^\s*${n}\s*=[^=]+$`).test(s))
        for (const m of right?.split('=')[1].matchAll(/[A-Za-z]/g) ?? []) if (!/[ixyz]/.test(m[0])) names.add(m[0])
      }
      if ([...names].some((v) => uses(own, v))) out.add(k)
    }
    const v = rangeLetter(r)
    if (v !== null && own.includes('@intset(') && own.includes('abs(') && uses(own, v)) out.add(k)
  })
  // 複素数の微分方程式の値 u(π)
  const called = new Set([...own.matchAll(/(?<![A-Za-z_{@])([A-Za-z])\s*'*\s*\(/g)].map((m) => m[1]))
  const carried = CARRIED.exec(own)?.[1]
  if (carried !== undefined) called.add(carried)
  if (unknown(own) === null && called.size > 0) {
    rows.forEach((r, k) => {
      if (r === null || k === at || r.includes('\n')) return
      const v = unknown(r)
      if (v === null || !called.has(v)) return
      const given = rows.flatMap((c, j) => (c !== null && j !== at && j !== k && INITIAL.exec(c)?.[1] === v && unknown(c) === null ? [j] : []))
      if (complexTime(own, v) || imaginary(r) || given.some((j) => imaginary(rows[j]!))) [k, ...given].forEach((j) => out.add(j))
    })
  }
  // 円環の行は、展開の行と一緒に。自分が展開の行のときも
  if ([...out].some((k) => coefficients(rows[k]!).length > 0) || coefficients(own).length > 0) {
    rows.forEach((r, k) => {
      if (r !== null && k !== at && !r.includes('\n') && RING.test(r) && /[<>]/.test(r) && !r.includes('@')) out.add(k)
    })
  }
  return [...out].sort((a, b) => a - b)
}
