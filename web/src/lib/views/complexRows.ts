// 名前は付かないが、複素解析の行の読み方を決める行（読む側は core/src/complex_rows.rs）。使う行にだけ、定義の行と一緒に渡す:
//
// - 展開の行 f(z)=Σ c_n(z-a)^n（c_{-1} を使う行へ。f の定義が上にあると「2 つ目の定義」なので、定義としては渡らない）と、円環の行 1<|z|<2
// - 「u+iv が正則」・「v は u の調和共役」・コーシー・リーマンの方程式の 2 行（v を使う行、f′・Df のある行へ）
// - 文字の範囲の行 0<ε<1・r>1（半径が ε の円の上の積分の行へ）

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

/** 文の中に、文字 `v`（`c`・`{varepsilon}`）が独りであるか。c_2・c_(-1) も */
function uses(source: string, v: string): boolean {
  const body = v.replace(/[{}]/g, (c) => `\\${c}`)
  return new RegExp(v.startsWith('{') ? body : String.raw`(?<![A-Za-z_@{])${body}(?![A-Za-z}])|(?<![A-Za-z_@{])[a-zA-Z]?i?${body}(?![A-Za-z}])`).test(source)
}

/** 展開の行の係数の文字（展開の行でなければ空） */
function coefficients(source: string): string[] {
  if (!/@sum(?:set)?\(/.test(source) || !source.includes('=')) return []
  const [left, ...right] = source.split('=')
  if (right.length < 1 || new RegExp(String.raw`^\s*${LETTER}_\(`).test(left)) return []
  return [...source.matchAll(COEFFICIENT)].map((m) => m[1])
}

function rangeLetter(source: string): string | null {
  const m = RANGE.exec(source)
  const v = m?.[1] ?? m?.[2] ?? m?.[3]
  return v === undefined || /^[xyzt]$/.test(v) ? null : v
}

/** ほかの行の読み方を決める行か */
export function isComplexRow(source: string | null): boolean {
  return source !== null && !source.includes('\n') && (coefficients(source).length > 0 || RING.test(source) && /[<>]/.test(source) || HOLOMORPHIC.test(source) || RIEMANN.test(source) || rangeLetter(source) !== null)
}

/** 行 `at` に渡す行の番号（rows は計算エンジンの式の文。使わない行は null） */
export function complexRowsFor(rows: (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null) return []
  const out = new Set<number>()
  rows.forEach((r, k) => {
    if (r === null || k === at || r.includes('\n')) return
    if (coefficients(r).some((c) => new RegExp(String.raw`(?<![A-Za-z_@{])${c.replace(/[{}]/g, (b) => `\\${b}`)}_`).test(own))) out.add(k)
    if (HOLOMORPHIC.test(r) || RIEMANN.test(r)) {
      // 決めていない関数の行だけ（v・f′(z)・Df）
      const names = new Set([...r.replace(/\{invertible\}|@\w+/g, ' ').matchAll(/[A-Za-z]/g)].map((m) => m[0]).filter((c) => !/[ixyz]/.test(c)))
      if ([...names].some((v) => uses(own, v))) out.add(k)
    }
    const v = rangeLetter(r)
    if (v !== null && own.includes('@intset(') && own.includes('abs(') && uses(own, v)) out.add(k)
  })
  // 円環の行は、展開の行と一緒に。自分が展開の行のときも
  if ([...out].some((k) => coefficients(rows[k]!).length > 0) || coefficients(own).length > 0) {
    rows.forEach((r, k) => {
      if (r !== null && k !== at && !r.includes('\n') && RING.test(r) && /[<>]/.test(r) && !r.includes('@')) out.add(k)
    })
  }
  return [...out].sort((a, b) => a - b)
}
