// ほかの行 y=x^3 の y の導関数 dy/dx・y'(2)・∂z/∂x（読む側は core/src/generic/dependent.rs）。
//
// 曲線の行には名前が付かないので、導関数を書いた行にだけ、最も近い上の曲線の行（無ければ下）を渡す。
// 渡すのは y=g(x)・x=g(y)・z=g(x,y)・x^2+y^2=1。動く点 x=cos t・y=sin t は 2 行とも

const LONE = String.raw`(?<![A-Za-z_{@])`
/** 導関数 `@diff(x) y`・`y'` */
const DERIVATIVE = new RegExp(String.raw`@diff\([xyt](?:,\d+)?\)\s*(?:[xyz](?![\w{(^'])|\(\s*[xyz]\s*\))|${LONE}[xyzt]*[xy]'+`)
const RELATION = /[=<>≠≤≥]/

/** 関数の名前など、x・y・z・t の字を含む 1 つの語 */
const WORDS = new Set(['exp', 'max', 'xor', 'fix', 'zeta', 'sqrt', 'cbrt', 'root', 'ln'])
/** letters のどれかの文字が、独りか積 xy の中にあるか */
export function hasLetter(s: string, letters: string): boolean {
  for (const m of s.matchAll(/([_{@]?)([A-Za-z]+)(\s*\()?/g)) {
    // 2 字までは文字の積、3 字以上で括弧の前（sin(・tan(）は関数の名前
    const word = m[1] !== '' || WORDS.has(m[2]) || (m[2].length > 2 && m[3] !== undefined && !/^[xyzt]+$/.test(m[2]))
    if (!word && [...m[2]].some((c) => letters.includes(c))) return true
  }
  return false
}

/** 曲線の行の両辺（計算エンジンの式の文）。ほかの関係・集合・導関数・コンマのある行は null */
function sides(written: string | null): [string, string] | null {
  // y(x)=…・z(x,y)=… も、同じグラフの行
  const source = written?.replace(/^\s*(?:(y)\s*\(\s*x\s*\)|(z)\s*\(\s*x\s*,\s*y\s*\))\s*=/, '$1$2=') ?? null
  if (source === null || source.includes('\n') || /[<>≠≤≥∈⦃[;,'∼⇔⇒∧∨¬∣]|@diff|@boolean/.test(source)) return null
  const parts = source.split('=').map((s) => s.trim())
  return parts.length === 2 && parts[0] !== '' && parts[1] !== '' ? [parts[0], parts[1]] : null
}

/** 動く点の行 x=cos t の文字 */
function moving(source: string | null): 'x' | 'y' | null {
  const s = sides(source)
  return s !== null && (s[0] === 'x' || s[0] === 'y') && hasLetter(s[1], 't') && !hasLetter(s[1], 'xyz') ? s[0] : null
}

/** 導関数を求められる曲線・曲面の行か */
export function isCurveRow(source: string | null): boolean {
  const s = sides(source)
  if (s === null) return false
  if (s[0] === 'x' || s[0] === 'y') return !hasLetter(s[1], s[0]) && !hasLetter(s[1], 'z')
  if (s[0] === 'z') return !hasLetter(s[1], 'z')
  // 関数の定義 f(x, y) = … の行ではない
  if (/^(?:[A-Za-z]\w*|\{\w+\})\s*\([^()]*\)$/.test(s[0])) return false
  return hasLetter(source!, 'x') && hasLetter(source!, 'y') && !hasLetter(source!, 'z')
}

/** 値を入れた導関数だけの行か（y'(2)=12・@at(@diff(x) y,x,2)=12 は文。y'=3x^2 は微分方程式） */
const evaluated = (source: string) => !new RegExp(String.raw`${LONE}[xy]'+(?!\s*\(\s*[^xyt()\s])`).test(source.replace(/@(?:at|restrict)\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)/g, ''))
  && !DERIVATIVE.test(source.replace(/@(?:at|restrict)\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)/g, '').replace(/[xy]'+\s*\([^()]*\)/g, ''))

/** グラフの行の関数の値 `y(3)`・`@int(x,0,1)(y(x))`・`z(1,2)` を使う文字（読む側は core/src/generic/edges.rs の valued）。
 * 束縛していない座標の入った `y(1-y)`・`y(x+1)` は積なので数えない */
export function valueLetters(source: string | null): ('y' | 'z')[] {
  if (source === null) return []
  const bound = (c: string) => new RegExp(String.raw`@(?:forall|exists|unique|int|lim|sum|prod|max|min|sup|inf|diff)\(\s*${c}(?![A-Za-z0-9_])`).test(source)
  const out = new Set<'y' | 'z'>()
  for (const m of source.matchAll(/(?<![A-Za-z_{@])([yz])\s*'*\s*\(((?:[^()]|\((?:[^()]|\([^()]*\))*\))+)\)/g)) {
    const name = m[1] as 'y' | 'z'
    if (bound(name) || ['x', 'y', 'z'].some((c) => hasLetter(m[2], c) && !bound(c))) continue
    out.add(name)
  }
  return [...out]
}

/** ほかの行の y の導関数・値を書いた行か（微分方程式の行は除く） */
export function readsCurve(source: string | null): boolean {
  return source !== null && ((DERIVATIVE.test(source) && (!RELATION.test(source) || evaluated(source))) || (valueLetters(source).length > 0 && !equationOfMotion(source)))
}

/** 微分方程式の行か */
export const equationOfMotion = (source: string | null) => source !== null && source.includes('=') && DERIVATIVE.test(source) && !evaluated(source)

/** 関数の形 `y(x)=e^{2x}` で書いた行なら、エンジンの文 `y=e^(2x)` を書いた形に戻す（`y=…` の行は null） */
export function writtenAsFunction(latex: string, source: string): string | null {
  const s = sides(source)
  return s !== null && s[0] === 'y' && /^\s*y\s*(?:\\left)?\s*\(\s*x\s*(?:\\right)?\s*\)\s*=/.test(latex) ? `y(x)=${s[1]}` : null
}

/** 行 `at` の導関数の y を決める行の番号（rows は計算エンジンの式の文。使わない行は null） */
export function curveRowsFor(rows: (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  // y'=2y の行には、解かもしれない y=g(x) の行だけ（計算エンジンが「この方程式の解です」と言う）
  if (equationOfMotion(own)) {
    const explicit = rows.map((_, k) => k).filter((k) => k !== at && isCurveRow(rows[k]) && sides(rows[k])![0] === 'y' && moving(rows[k]) === null)
    const near = explicit.filter((k) => k < at).at(-1) ?? explicit[0]
    return near === undefined || !/(?<![A-Za-z_{@])y'|@diff\(x(?:,\d+)?\)\s*y(?![\w{(^'])/.test(own!) ? [] : [near]
  }
  if (!readsCurve(own)) return []
  // 微分方程式があれば、y(0)=1・y'(0)=1 はその条件
  if (RELATION.test(own!) && rows.some(equationOfMotion)) return []
  // y(3)・z(1,2) は、y=g(x)・z=g(x,y) の行が 1 本だけのとき、その値
  if (!DERIVATIVE.test(own!)) {
    return valueLetters(own).flatMap((name) => {
      const graphs = rows.map((_, k) => k).filter((k) => k !== at && isCurveRow(rows[k]) && sides(rows[k])![0] === name && moving(rows[k]) === null)
      return graphs.length === 1 ? graphs : []
    })
  }
  // ∂z/∂x は曲面の行、dy/dx は曲線の行
  const surface = /@diff\([xy](?:,\d+)?\)\s*\(?\s*z(?![\w{(])/.test(own!)
  const fits = (k: number) => k !== at && isCurveRow(rows[k]) && (sides(rows[k])![0] === 'z') === surface
  const all = rows.map((_, k) => k).filter(fits)
  const near = all.filter((k) => k < at).at(-1) ?? all[0]
  if (near === undefined) return []
  const letter = moving(rows[near])
  if (letter === null) return [near]
  const others = all.filter((k) => moving(rows[k]) !== null && moving(rows[k]) !== letter)
  const pair = others.filter((k) => k < at).at(-1) ?? others[0]
  return pair === undefined ? [near] : [near, pair]
}
