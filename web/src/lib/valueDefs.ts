// 引数の無い定義 `A = (行列)`・`\vec b = (1, 2)`・`C = AB`・`h = f \circ g` の行を、計算エンジン用の文の形だけで見分ける（#384）。
// 隠した行は計算しないので、計算エンジンの答え（defName）が無い。関数・集合・数列の定義は左辺の形で分かるが、
// この種類は右辺を見ないとパラメータ `a = 2b` や方程式 `y = x^2` と区別できない。
// 決まりは計算エンジンの `Defs::parse`（core/src/expand.rs）の「引数の無い定義」と同じ: 右辺が行列・組を含むか、
// ほかの定義の名前を（呼び出さずに）使う。

import { ENGINE_NAMES } from './autoNames.ts'

const ENGINE_NAME_SET = new Set(ENGINE_NAMES)

/** 計算エンジンの文で、波括弧の付かないギリシャ文字（ほかは `{alpha}`） */
const PLAIN_GREEK = new Set(['theta', 'phi', 'rho', 'sigma', 'tau', 'mu', 'nu', 'psi'])

/** 定義にできない名前（座標・定数・媒介変数・座標系の名前。計算エンジンの definable と同じ） */
const NOT_DEFINABLE = /^(?:[xyzweituv]|w\d+|t\d+|theta|phi|rho)$/

/** 単位ベクトルの積の和で書いた状態 `e_1⊗e_1+…`・`e_112+e_121`（core/src/views/tensor_uses.rs） */
const STATE = /⊗|(?<![A-Za-z{])e_[1-9]{2,}/

/** 行が `名前 = 右辺`（関係は = 1 つだけ）なら、名前（A_1 → A1、{vec_b} → vec_b、{sigma}_1 → sigma1。計算エンジンの名前）と右辺 */
function plainEquation(source: string): { name: string; rhs: string } | null {
  const m = /^\s*(?:([A-Za-z])_?(\d*)|\{?((?<=\{)\w+(?=\})|(?<!\{)(?:theta|phi|rho|sigma|tau|mu|nu|psi)(?![\w}]))\}?_?(\d*))\s*=([^=<>≠∈∉⇔⇒]+)$/.exec(source)
  if (!m) return null
  const name = m[3] !== undefined ? m[3] + m[4] : m[1] + m[2]
  return NOT_DEFINABLE.test(name) && !letterVector(name, m[5]) ? null : { name, rhs: m[5] }
}

/** 計算エンジンの文 `名前 = …`・`X ∼ …` で、定義かもしれない行か（座標 x, y, z の式・関係の無い式は除く） */
export function mayDefineName(source: string): boolean {
  // 解の決まる微分方程式 U'(t)=AU(t)・y''+y=0, y(0)=0, …（解の値 y(2) を使う行がある）
  if (/[A-Za-z}]'/.test(source) && source.includes('=')) return true
  const m = /^\s*(?:\{(\w+)\}|(theta|phi|rho|sigma|tau|mu|nu|psi|[A-Za-z]))(?:_\d+|_\([^()]*\))?\s*(?:\([^()]*\)\s*)?(?:=(?!=)|∼)/.exec(source)
  return !!m && !/^[xyz]$/.test(m[2] ?? '')
}

/** 媒介変数・座標の角と同じ字のベクトルと行列 `u=(1,1,1)^(T)`・`v=⟦1;2⟧`・`rho=⟦1,0;0,1⟧`（右辺に座標・媒介変数が無い。計算エンジンも定義と読む） */
function letterVector(name: string, rhs: string): boolean {
  return /^(?:[uvw]|theta|phi|rho)$/.test(name) && (hasVectorOrMatrix(rhs) || rhs.search(BASIS_WORD) >= 0 || STATE.test(rhs)) && ![...namesUsed(rhs)].some((n) => /^(?:[xyzwtuv]|theta|phi)$/.test(n))
}

/** 環を書いて決めた元 `q=1+2i∈ {vec_H}`・`q=e^(…) in {vec_H}`・`p=1+3ε in ℝ[ε]/(ε^2)`（計算エンジンの textbook/hypercomplex.rs と同じ形）の名前 */
function ringElement(source: string): string | null {
  const m = /^\s*(?:([A-Za-z])_?(\d*)|\{(\w+)\})\s*=[^=<>≠∈∉⇔⇒]+(?:∈\s*\{vec_H\}|\sin\s+(?:\{vec_H\}|\S.*\/.*))\s*$/.exec(source)
  const name = m && (m[3] ?? m[1] + m[2])
  return name && !NOT_DEFINABLE.test(name) ? name : null
}

/** 剰余環 K=F_2[x]/(x^3+x+1) の元 `theta = @gauss(x)`（θ=[x]）の名前。座標の角と同じ字でも、元の名前（計算エンジンの rings。`coords.ts` の `autoCoord` も同じ形を見る） */
function classElement(source: string): string | null {
  return /^\s*(theta|phi|rho)\s*=\s*@gauss\([^()]*\)\s*$/.exec(source)?.[1] ?? null
}

/** 式が行列 ⟦…⟧ か組 (1, 2) を含むか（関数の引数の括弧 f(1, 2) のカンマは組でない） */
function hasVectorOrMatrix(text: string): boolean {
  if (text.includes('⟦')) return true
  // 開いている括弧ごとに、組の括弧になりうるか（名前の後の括弧は引数）
  const open: boolean[] = []
  for (let k = 0; k < text.length; k++) {
    const c = text[k]
    if (c === '(') open.push(!/[A-Za-z}'](?:_?\d+)?\s*$/.test(text.slice(0, k)))
    else if (c === '[') open.push(false)
    else if (c === ')' || c === ']') open.pop()
    else if (c === ',') {
      if (open.length === 0) return false // 1 行に 2 つ以上の式
      if (open[open.length - 1]) return true
    }
  }
  return false
}

/** 大きさか番号を書いた単位行列 `I_2`・零行列 `O_(2×3)`・行列単位 `E_12`（後ろに括弧が続く `I_2(x)` は特殊関数） */
const MATRIX_WORD = /(?<![A-Za-z{@_])(?:([IO]_?[2-9])(?![\d(])(?!\s*\()|(E_?[1-9][1-9])(?!\d)(?!\s*\()|(O)_\()/g

/** 標準基底 `e_1`・その積 `e_12`（`ae_1` は a と e_1 の積。`{name_e_1}` のような名前の中は除く） */
const BASIS_WORD = /(?<![{@_])e_([1-9]{1,6})(?![\w(}])/g

/** 式が、大きさを書いた単位行列・零行列・行列単位か、全部 1 のベクトル `{ones}`・標準基底 `e_1` を使うか（同じ名前の定義・スライダー `taken` があれば、そちら） */
function hasMatrixWord(text: string, taken: ReadonlySet<string>): boolean {
  if (text.includes('{ones}')) return true
  if (!taken.has('e') && [...text.matchAll(BASIS_WORD)].some((m) => !taken.has(`e${m[1]}`))) return true
  return [...text.matchAll(MATRIX_WORD)].some((m) => {
    const name = (m[1] ?? m[2] ?? m[3]).replace('_', '')
    return !taken.has(name) && !taken.has(name[0])
  })
}

/** 式が、呼び出さずに使っている名前（`AB` は A と B、`f(x)` の f は入らない。計算エンジンの名前） */
function namesUsed(text: string): Set<string> {
  const out = new Set<string>()
  const add = (name: string, end: number) => {
    if (!/^\s*\(/.test(text.slice(end))) out.add(name)
  }
  for (const m of text.matchAll(/@\w+|\{(\w+)\}(?:_(\d+))?|[A-Za-z]+(?:_?\d+)?/g)) {
    const end = m.index + m[0].length
    if (m[0].startsWith('@')) continue
    if (m[1] !== undefined) {
      add(m[1] + (m[2] ?? ''), end)
      continue
    }
    const word = m[0].replace(/_?\d+$/, '')
    // 計算エンジンの文で括弧の付かないギリシャ文字（名前に使える。数の添字は、名前の一部）
    if (PLAIN_GREEK.has(word)) {
      add(m[0].replace('_', ''), end)
      continue
    }
    if (word.length > 1 && ENGINE_NAME_SET.has(word)) continue
    // 続けて書いた文字は 1 文字ずつの積。数字は最後の文字の添字
    for (let k = 0; k < word.length - 1; k++) out.add(word[k])
    add(word[word.length - 1] + m[0].slice(word.length).replace('_', ''), end)
  }
  return out
}

/**
 * 座標と同じ字の名前に数を付けた行 `z=3+4i`・`w=1/2` の名前（core/src/generic/letters.rs と同じ）。同じ名前の 2 行目は、定義でなく等式なので、
 * 計算の前に、どちらが初めの行かを決めておく。4 次元からは、`w=1/2` は座標 w の図。`beside` は、w に値を付けた行がほかにあるか（z=3t と w=1+t^5 は、組の値）
 */
export function letterValueName(source: string, dims: number, beside = false): string | null {
  const m = /^\s*([zw])\s*=([^=<>≠≤≥≈∣∈∉⇔⇒,⟦⦃[]+)$/.exec(source)
  if (!m || (m[1] === 'w' && dims >= 4)) return null
  const names = namesUsed(m[2])
  if ([...names].some((n) => /^(?:[xyzwuvr]|theta|phi)$/.test(n))) return null
  return m[1] === 'w' || beside || names.has('i') ? m[1] : null
}

/** 積分・積の積分の頭 */
const INTEGRAL = /@(?:int|prodint|pexp)\(/

/** 値がベクトル・行列の関数 `A(s)=⟦…⟧`・`{gamma}(t)=(…)` の名前 */
function vectorFunctions(sources: readonly (string | null)[]): Set<string> {
  const out = new Set<string>()
  for (const s of sources) {
    const m = /^\s*(?:([A-Za-z])_?(\d*)|\{(\w+)\})\s*\([^()]*\)\s*=([^=<>≠∈∉⇔⇒]+)$/.exec(s ?? '')
    if (m && hasVectorOrMatrix(m[4])) out.add(m[3] ?? m[1] + m[2])
  }
  return out
}

/** 中身が行列・ベクトルの関数の積分 `@int(s,0,1)(A(s))`・`@prodint(s,0,1)(I+A(s){dstep})` か（大きさ・内積を作るものは数。文書 41 の CG6） */
function integratesVector(text: string, vectors: ReadonlySet<string>): boolean {
  if (!INTEGRAL.test(text) || /abs|@(?:norm|dot|det|tr)|[*·]/.test(text)) return false
  return [...text.matchAll(/([A-Za-z])_?(\d*)\s*\(|\{(\w+)\}\s*\(/g)].some((m) => vectors.has(m[3] ?? m[1] + m[2]))
}

/** 2 つ以上の引数の関数 `F(x,y)=…` の名前 */
function severalVariables(sources: readonly (string | null)[]): Set<string> {
  const out = new Set<string>()
  for (const s of sources) {
    const m = /^\s*(?:([A-Za-z])_?(\d*)|\{(\w+)\})\s*\([^()=]*,[^()=]*\)\s*=/.exec(s ?? '')
    if (m) out.add(m[3] ?? m[1] + m[2])
  }
  return out
}

/**
 * 2 つ以上の引数の関数の、点での微分 `DF(p)`・`F'(p)`・`dF_(p)`・`D(G∘F)(p)` を含むか。値は行列（計算エンジンの generic/maps.rs の `named`）。
 * `D` を決めた行があれば、`D` の付いた形はその名前との積
 */
function differentiatesMap(text: string, maps: ReadonlySet<string>, taken: ReadonlySet<string>): boolean {
  const name = String.raw`(?:([A-Za-z])_?(\d*)|\{(\w+)\})`
  const has = (pattern: string) => [...text.matchAll(new RegExp(pattern, 'g'))].some((m) => maps.has(m[3] ?? m[1] + m[2]))
  if (has(String.raw`(?<![A-Za-z{@_])${name}'\s*\(`)) return true
  if (!taken.has('d') && has(String.raw`(?<![A-Za-z{@_])d\s*(?:([A-Za-z])()|\{(\w+)\})_\(`)) return true
  return !taken.has('D') && (has(String.raw`(?<![A-Za-z{@_])D\s*${name}\s*\(`) || has(String.raw`(?<![A-Za-z{@_])D\s*\([^()]*∘\s*${name}\s*\)`))
}

/**
 * 行ごとの、引数の無い定義の名前（定義でない行は null）。`sources` は計算エンジン用の文（変換できない行・パラメータの行は null）、
 * `units` は i, j, k を四元数の単位と読んでいるか（`p=1+2i+3j` は定義）。`defined` はほかの種類の定義（関数）の名前、`sliders` はスライダーの名前。`C = AB` は A か B が定義のとき定義なので、増えなくなるまで繰り返す
 */
export function valueDefinitionNames(sources: readonly (string | null)[], defined: Iterable<string>, sliders: Iterable<string> = [], units = false): (string | null)[] {
  const rows = sources.map((s) => (s === null ? null : plainEquation(s)))
  const uses = rows.map((r) => (r ? namesUsed(r.rhs) : new Set<string>()))
  const elements = sources.map((s) => (s === null ? null : (ringElement(s) ?? classElement(s))))
  const vectors = vectorFunctions(sources)
  const maps = severalVariables(sources)
  const known = new Set(defined)
  // I・E・O を決めた行があれば、I_2・E_12 は行列の書き方ではない
  const taken = new Set([...known, ...sliders, ...rows.flatMap((r) => (r ? [r.name] : []))])
  const quaternion = (k: number) => units && ['i', 'j', 'k'].some((n) => uses[k].has(n))
  const out = rows.map((r, k) => elements[k] ?? (r && (quaternion(k) || hasVectorOrMatrix(r.rhs) || STATE.test(r.rhs) || hasMatrixWord(r.rhs, taken) || integratesVector(r.rhs, vectors) || differentiatesMap(r.rhs, maps, taken)) ? r.name : null))
  for (const n of out) if (n) known.add(n)
  for (let more = true; more; ) {
    more = false
    rows.forEach((r, k) => {
      if (!r || out[k] || ![...uses[k]].some((n) => n !== r.name && known.has(n))) return
      out[k] = r.name
      known.add(r.name)
      more = true
    })
  }
  return out
}

/**
 * 行ごとの、ほかのスライダーから値の決まる行 `q = a + 1`・`c = 2q` の名前（ちがう行は null）。右辺の名前が全部、`known`（スライダーの名前）か、
 * この種類の行の名前か、定数のとき。隠した行は計算しないので、形だけで見分ける。`sources` は計算エンジン用の文（定義・スライダーの行は null）
 */
export function dependentParamNames(sources: readonly (string | null)[], known: Iterable<string>): (string | null)[] {
  const names = new Set(known)
  const rows = sources.map((s) => (s === null ? null : plainEquation(s))).map((r) => (r && NOT_DEFINABLE.test(r.name) ? null : r))
  const uses = rows.map((r) => (r ? [...namesUsed(r.rhs)].filter((n) => !/^(?:e|i|pi)$/.test(n)) : []))
  const out: (string | null)[] = rows.map(() => null)
  for (let more = true; more; ) {
    more = false
    rows.forEach((r, k) => {
      if (!r || out[k] || uses[k].length === 0 || !uses[k].every((n) => n !== r.name && names.has(n))) return
      out[k] = r.name
      names.add(r.name)
      more = true
    })
  }
  return out
}
