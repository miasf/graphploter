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
  if (integratedY(source)) out.add('y')
  return [...out]
}

/** 引数を略した `@int(x,0,1)(y)` の y が、行 y=g(x) の関数か（読む側は core/src/generic/edges.rs の integrated）。
 * x と y が、どれも x での積分の中にだけある行 */
function integratedY(source: string): boolean {
  if (!source.includes('@int(x,') || source.includes('(y,') || source.includes('@diff')) return false
  let outside = ''
  let inside = ''
  let from = 0
  for (;;) {
    const at = source.indexOf('@int(x,', from)
    if (at < 0) break
    const head = closing(source, at + 4)
    const open = head + 1 + (/^\s*/.exec(source.slice(head + 1))?.[0].length ?? 0)
    const end = head > 0 && source[open] === '(' ? closing(source, open) : -1
    if (end < 0) return false
    outside += ` ${source.slice(from, at)} ${source.slice(at + 7, head)} `
    inside += ` ${source.slice(open, end + 1)} `
    from = end + 1
  }
  outside += source.slice(from)
  return !hasLetter(outside, 'xyz') && !hasLetter(inside, 'z') && hasLetter(inside.replace(/@int\(x,/g, ''), 'y')
}

/** `open` 番目の括弧を閉じる番号（無ければ -1） */
function closing(s: string, open: number): number {
  let depth = 0
  for (let k = open; k < s.length; k++) {
    if (s[k] === '(') depth++
    else if (s[k] === ')' && --depth === 0) return k
  }
  return -1
}

/** 座標を式で決めた行 x=r cos θ・y=r sin θ の下の関数行列式 `@jacobianof((x,y),r,theta)`・`@diff(r) x` が使う座標
 * （読む側は core/src/textbook/coordinate_rows.rs） */
function changedCoordinates(source: string | null): string[] {
  if (source === null) return []
  const letter = (v: string) => v.trim().replace(/^\{|\}$/g, '')
  const out = new Set<string>()
  for (const m of source.matchAll(/@jacobianof\(\(([^()]*)\),([^()]*)\)/g)) {
    const top = m[1].split(',').map((s) => s.trim())
    if (top.every((c) => /^[xyz]$/.test(c)) && !m[2].split(',').some((v) => /^[xyz]$/.test(letter(v)))) for (const c of top) out.add(c)
  }
  for (const m of source.matchAll(/@diff\(([^(),]+)(?:,\d+)?\)\s*([xyz])(?![\w{(^'])/g)) if (!/^[xyzt]$/.test(letter(m[1]))) out.add(m[2])
  return [...out]
}

/** 座標の行 x=r cos θ（右辺に座標が無く、文字がある）の番号。同じ座標の行が 2 本あれば渡さない */
function coordinateRows(rows: (string | null)[], at: number, names: string[]): number[] {
  return names.flatMap((name) => {
    const found = rows.map((_, k) => k).filter((k) => {
      const s = k === at ? null : sides(rows[k])
      return s !== null && s[0] === name && !hasLetter(s[1], 'xyz') && /[A-Za-z]/.test(s[1])
    })
    return found.length === 1 ? found : []
  })
}

/** ほかの行の y の導関数・値を書いた行か（微分方程式の行は除く） */
export function readsCurve(source: string | null): boolean {
  return source !== null && (changedCoordinates(source).length > 0 || (DERIVATIVE.test(source) && (!RELATION.test(source) || evaluated(source))) || (valueLetters(source).length > 0 && !equationOfMotion(source)))
}

/** 微分方程式の行か */
export const equationOfMotion = (source: string | null) => source !== null && source.includes('=') && DERIVATIVE.test(source) && !evaluated(source)

/** 関数の形 `y(x)=e^{2x}` で書いた行なら、エンジンの文 `y=e^(2x)` を書いた形に戻す（`y=…` の行は null） */
export function writtenAsFunction(latex: string, source: string): string | null {
  const s = sides(source)
  return s !== null && s[0] === 'y' && /^\s*y\s*(?:\\left)?\s*\(\s*x\s*(?:\\right)?\s*\)\s*=/.test(latex) ? `y(x)=${s[1]}` : null
}

/** 渡す定義の行 `V=π∫y²dx`・`a=y(3)` が値を使う、グラフの行の番号（微分方程式の行があれば、y は解なので渡さない） */
export function graphsOfDefinitions(rows: (string | null)[], definitions: string[]): number[] {
  if (rows.some(equationOfMotion)) return []
  const used = definitions.filter((d) => !isCurveRow(d) && !equationOfMotion(d)).flatMap(valueLetters)
  return (['y', 'z'] as const).filter((name) => used.includes(name)).flatMap((name) => {
    const graphs = rows.map((_, k) => k).filter((k) => isCurveRow(rows[k]) && sides(rows[k])![0] === name && moving(rows[k]) === null)
    return graphs.length === 1 ? graphs : []
  })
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
  const coordinates = coordinateRows(rows, at, changedCoordinates(own))
  if (coordinates.length > 0) return coordinates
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
