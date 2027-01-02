// パラメータ（スライダー）・次元まわりの小さな関数

import { definedNames, ownLetterName } from './manyDefinitions.ts'
import type { Space } from './types'
import { nameLatex, nameText } from './names.ts'
import { declaredPolynomials } from './polynomialRings.ts'
import { ENGINE_NAMES } from './autoNames.ts'

/** 座標（x, y, z, w, w2, w3, …）と定数（e, i）の名前か。これらはパラメータにできない。
 *  t, u, v は組 (…, …) の外ではパラメータにできる */
export function isReserved(name: string): boolean {
  return /^([xyzei]|w\d*)$/.test(name)
}

/** k 番目の座標の名前（0: x, 1: y, 2: z, 3: w, 4: w2, …） */
export function coordName(k: number): string {
  return k < 4 ? 'xyzw'[k] : `w${k - 2}`
}

/** 座標の組 (i, j)（i < j）を、回転角と同じ順に並べたもの */
export function pairs(n: number): [number, number][] {
  const out: [number, number][] = []
  for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) out.push([i, j])
  return out
}

/** 次元を n に変えた空間の設定。断面の値・範囲・回転角は、同じ座標（の組）のものを引き継ぐ */
export function resizeSpace(space: Space, n: number): Space {
  n = Math.max(3, Math.min(10, n))
  const slice = Array.from({ length: n }, (_, k) => space.slice[k] ?? 0)
  const ranges = Array.from({ length: n }, (_, k) => space.ranges[k] ?? null)
  // 回転は max(次元, 5) 次元で行う
  const { rotation, center } = resizeRotation(space.rotation, space.center, space.dims, n)
  // 表示中の座標が無くなる場合は、x, y, z の表示に戻す
  const axes = space.axes.every((a) => a < n) ? space.axes : ([0, 1, 2] as [number, number, number])
  return { ...space, dims: n, axes: [...axes] as [number, number, number], slice, ranges, center, rotation }
}

/** 次元を from から to に変えたときの回転角と中心。同じ座標（の組）のものを引き継ぐ */
export function resizeRotation(
  rotation: number[],
  center: number[],
  from: number,
  to: number,
): { rotation: number[]; center: number[] } {
  const oldAngle = new Map<string, number>()
  pairs(rotDims(from)).forEach(([i, j], k) => oldAngle.set(`${i},${j}`, rotation[k] ?? 0))
  return {
    rotation: pairs(rotDims(to)).map(([i, j]) => oldAngle.get(`${i},${j}`) ?? 0),
    center: Array.from({ length: rotDims(to) }, (_, k) => center[k] ?? 0),
  }
}

/**
 * 保存データ・共有リンクの回転角と中心を、今の並び（max(次元, 5) 次元の座標の組 nC2 個）にそろえる。
 * 5次元の回転ができる前の保存データは、次元 dims の nC2 個（3次元なら3個）だったので、
 * 同じ座標の組の角度を引き継いで並べ直す（そのまま使うと角度が別の組にずれ、足りない分が NaN になる）
 */
export function fitRotation(rotation: unknown, center: unknown, dims: number): { rotation: number[]; center: number[] } {
  const n = rotDims(dims)
  const num = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) ? v : 0)
  const rot = Array.isArray(rotation) ? rotation.map(num) : []
  const cen = Array.isArray(center) ? center.map(num) : []
  const from = rot.length === pairs(dims).length ? dims : n
  const old = new Map<string, number>()
  pairs(from).forEach(([i, j], k) => old.set(`${i},${j}`, rot[k] ?? 0))
  return {
    rotation: pairs(n).map(([i, j]) => old.get(`${i},${j}`) ?? 0),
    center: Array.from({ length: n }, (_, k) => cen[k] ?? 0),
  }
}

/** 回転に使う次元。次元が5未満でも、w, w₂ を使った5次元の回転ができる */
export function rotDims(dims: number): number {
  return Math.max(dims, 5)
}

/** 画面に出すときの名前（w2 → w₂） */
export function prettyName(name: string): string {
  const t = nameText(name)
  if (t) return t
  return name.replace(/\d/g, (d) => '₀₁₂₃₄₅₆₇₈₉'[Number(d)])
}

/** 数式入力欄（LaTeX）での名前（t1 → t_{1}、知らない 2 文字以上の名前 area → \operatorname{area}。文書 21 の D3） */
export function latexName(name: string): string {
  const l = nameLatex(name)
  if (l) return l
  if (operatorName(name)) return `\\operatorname{${name}}`
  return name.replace(/^([a-zA-Z])(\d+)$/, '$1_{$2}')
}

/** `\operatorname{名前}` で書いた、計算エンジンの表に無い 2 文字以上の名前（latex.ts が {名前} にする。文書 21 の D3）か */
function operatorName(name: string): boolean {
  return /^[A-Za-z][A-Za-z0-9]+$/.test(name) && !/^[a-zA-Z]\d+$/.test(name) && nameLatex(name) === null && !ENGINE_NAMES.includes(name)
}

/** 近い名前を探す組み込みの関数の名前（定数・座標の名前は除く） */
const NEAR_CANDIDATES = ENGINE_NAMES.filter((n) => !['pi', 'eulergamma', 'catalan', 'theta', 'phi', 'rho', 'sigma', 'tau', 'mu', 'nu'].includes(n))

/**
 * 誤り「変数 'Sin' はここでは使えません」の名前（2 文字以上）に近い組み込みの関数の名前（文書 21 の RD1・D3）。
 * 大文字小文字だけ違う名前を先に、3 文字以上なら 1 文字違い（足す・消す・変える）の名前。無ければ null
 */
export function nearName(error: string | undefined): string | null {
  const m = error?.match(/変数 '([A-Za-z][A-Za-z0-9]+)' はここでは使えません/)
  if (!m) return null
  const name = m[1]
  const low = name.toLowerCase()
  const same = NEAR_CANDIDATES.find((n) => n.toLowerCase() === low)
  if (same) return same
  // 2 文字の名前は、よく使う関数の字が 1 つ落ちたものだけ
  if (name.length < 3) return { cs: 'cos', tn: 'tan', mx: 'max', mn: 'min', nl: 'ln' }[name] ?? null
  // 終わりの字を重ねた cothh・隣の字を入れ替えた cso は、ほかの 1 文字違い（csc）より先に
  return NEAR_CANDIDATES.find((n) => low === n.toLowerCase() + n.at(-1)!.toLowerCase()) ?? NEAR_CANDIDATES.find((n) => turnedOnce(n.toLowerCase(), low)) ?? NEAR_CANDIDATES.find((n) => oneEditApart(n.toLowerCase(), low)) ?? null
}

/** 隣どうしの 1 組の字を入れ替えると同じになるか（cso と cos） */
function turnedOnce(a: string, b: string): boolean {
  const k = [...a].findIndex((c, i) => c !== b[i])
  return a.length === b.length && k >= 0 && a.slice(0, k) + a.charAt(k + 1) + a[k] + a.slice(k + 2) === b
}

/** 2 つの文字列が 1 文字の足し・消し・変えで同じになるか */
function oneEditApart(a: string, b: string): boolean {
  if (a === b || Math.abs(a.length - b.length) > 1) return false
  if (a.length > b.length) [a, b] = [b, a]
  let i = 0
  while (i < a.length && a[i] === b[i]) i++
  return a.length === b.length ? a.slice(i + 1) === b.slice(i + 1) : a.slice(i) === b.slice(i + 1)
}

/** 計算エンジン用の式から、数列の定義の名前を取り出す。左辺の項にはべきが付くこともある。 */
/** 計算エンジン用の文の、条件で決めた写像 `y=g(x):⇔…`・`g(x)=y:⇔…`・`g(x):=@unique(y)…` の名前（文書 36 の RG5）。ちがう行は null */
export function conditionMapName(source: string): string | null {
  const name = String.raw`(?:\{([\p{L}\p{N}_]+)\}|([\p{L}]+(?:_?\d+)?))\s*\([^()=]*\)`
  const letter = String.raw`\{?[\p{L}\p{N}_]+\}?`
  const m =
    new RegExp(`^\\s*${letter}\\s*=\\s*${name}\\s*:⇔`, 'u').exec(source) ??
    new RegExp(`^\\s*${name}\\s*(?:=\\s*${letter}\\s*:⇔|:=\\s*@unique\\()`, 'u').exec(source)
  return m ? (m[1] ?? m[2]).replace(/_(?=\d)/, '') : null
}

/** 計算エンジン用の文の、文の定義 `Cont(f,a):⇔…`・`P:⇔…`・`P(x)⇔…` の名前（文書 31 の LF4）。定義の行でなければ null */
export function statementName(source: string): string | null {
  const map = conditionMapName(source)
  if (map) return map
  const m = /^\s*(?:\{([\p{L}\p{N}_]+)\}|([\p{L}]+(?:_?\d+)?))\s*(\(\s*\{?[\p{L}\p{N}_]+\}?(?:\s*,\s*\{?[\p{L}\p{N}_]+\}?)*\s*\))?\s*(:?)⇔/u.exec(source)
  return m && (m[3] || m[4]) ? (m[1] ?? m[2]).replace(/_(?=\d)/, '') : null
}

/**
 * 数を集合で決める行 `0=∅`・`n+1=n∪⦃n⦄` の名前（文書 31 の LF7。core/src/views/set_of_sets/digits.rs）。この行があるグラフでは、
 * 集合の行の数字が集合になる。ほかの行は null
 */
export function digitDefinitionName(source: string): string | null {
  if (/^\s*0\s*=\s*(?:∅|\(?\s*⦃\s*⦄\s*\)?)\s*$/.test(source)) return '0'
  const step = /^\s*([A-Za-z])\s*\+\s*1\s*=.*[⦃∪]/.exec(source)
  return step && !/[xyzt]/.test(step[1]) ? `${step[1]}+1` : null
}

/**
 * 1 行に並べた漸化式 `x_(n+1)=…,y_(n+1)=…`・`(x_(n+1),y_(n+1))=(…)`（0・1 の状態の動き。core/src/views/transitions.rs）が決める名前の全部。
 * 行の定義の名前は 1 つ（初めの x）なので、y だけを使う行も計算し直すために使う。2 本以上でなければ空
 */
export function systemNames(source: string): string[] {
  // 1 行に並べた定義 p=0.99, q=0.01
  const listed = [...definedNames(source), ...declaredPolynomials(source)]
  if (listed.length > 0) return listed
  const names = [...source.matchAll(/(?:^|[,(])\s*(?:([A-Za-z])|\{(\w+)\})_\([A-Za-z]\+1\)\s*(?==|,|\)\s*=)/g)].map((m) => m[1] ?? m[2])
  return names.length > 1 ? [...new Set(names)] : []
}

/**
 * 計算エンジン用の式の、関数の定義 `f(x, y) = …`・`f_1(x, y) = …`・`{gamma}_1(t) = …` の名前（計算エンジンでは添字の _ と波括弧が消える:
 * f_1 → f1、{gamma}_1 → gamma1）。隠した行は計算しないので、この形だけで定義と分かる必要がある（IFS の写像を隠したサンプル（文書 3 の I2）と、
 * 隠した曲線 γ₁ を使う鎖 K = γ₁ − 2γ₂ で見つけた）
 */
export function functionDefinitionName(source: string): string | null {
  const m = /^\s*(?:([A-Za-z])|\{(\w+)\})_?(\d*)\s*\(\s*[A-Za-z]\w*(?:\s*,\s*[A-Za-z]\w*)*\s*\)\s*=/.exec(source)
  if (m) return (m[1] ?? m[2]) + m[3]
  // ψ(x)=…（計算エンジンの文では波括弧の無い psi。定義が無ければディガンマ関数）
  if (/^\s*psi\s*\(\s*[A-Za-z]\w*(?:\s*,\s*[A-Za-z]\w*)*\s*\)\s*=/.test(source)) return 'psi'
  // 組み込みの記号と同じ字の π(x,y)=x・Γ(t)=(…)
  const own = ownLetterName(source)
  if (own) return own
  // 実部と虚部・極形式で決めた複素関数 f(x+iy)=…・f(re^{iθ})=…（core/src/textbook/complex_heads.rs と同じ形。右辺に引数の文字があるときだけ）
  const c = /^\s*(?:([A-Za-z])|\{(\w+)\})_?(\d*)\s*\(\s*(?:(x\s*\+\s*(?:i\s*y|y\s*i))|r\s*e\^\(\s*i\s*theta\s*\))\s*\)\s*=([^=@⇔<>≠]*)$/.exec(source)
  if (!c || /^[xyzteid]$/.test(c[1] ?? '')) return null
  const body = c[5].replace(/[A-Za-z]{2,}(?=\s*\()/g, ' ')
  return (c[4] ? /[xy]/ : /r|theta/).test(body) ? (c[1] ?? c[2]) + c[3] : null
}

export function sequenceDefinitionName(source: string): string | null {
  const relation = /[=<>]/.exec(source)
  if (relation?.[0] !== '=') return null
  return sequenceHeadName(source.slice(0, relation.index).trim())
}

/** 一緒に渡す行を、一覧の順に並べる。一覧に無い決まりの行は、初めに置く */
export function inListOrder(given: readonly string[], rows: readonly (string | null)[]): string[] {
  const place = new Map<string, number>()
  rows.forEach((r, k) => r !== null && !place.has(r) && place.set(r, k))
  return given.map((t, k) => [t, place.get(t) ?? -1, k] as const).sort((a, b) => a[1] - b[1] || a[2] - b[2]).map((x) => x[0])
}

/**
 * 引数が点の文字 1 つで、右辺にその文字の無い値の条件 `f(a)=0`・`{ord}(b)=3` の、名前と点。関数を決める行 f(x)=… が無ければ、
 * f(a)=0 と f(b)=0 は別々の条件で、2 つ目の定義ではない（変数らしい字 x・y・z・t・u・v・w・n は除く）
 */
export function valueKey(name: string, source: string): string | null {
  const m = /^\s*(?:[A-Za-z]|\{\w+\})\s*\(\s*([a-dh-mp-s])\s*\)\s*=([^=<>≤≥≠]+)$/.exec(source)
  return m === null || new RegExp(`(?<![A-Za-z{@])${m[1]}(?![A-Za-z}])`).test(m[2]) ? null : `${name}(${m[1]})`
}

/**
 * 上の行の名前 `seen` の下で、行 `source` が 2 つ目の定義かを見る名前（[`valueKey`]・[`definitionKey`]）。
 * 集合の要素の個数 n(A)=3・n(B)=4 は、集合ごとに別の条件。
 * 値を 1 つずつ決めた f(a)=1・f(b)=2 の下の像の文 f(X)=Y は、f の 2 つ目の定義と同じに扱う（f を決め直す行ではない）
 */
export function repeatKey(name: string, source: string, seen: { has(key: string): boolean; keys(): Iterable<string> }): string {
  const counted = name === 'n' ? /^\s*n\s*\(((?:[A-Z∪∩∖△ᶜ()\s]|\^\(c\)|@cl|conj)+)\)\s*=\s*\d+\s*$/.exec(source) : null
  if (counted !== null) return `n(${counted[1].replace(/\s/g, '')})`
  const image = /^\s*(?:[A-Za-z]|\{\w+\})\s*\(\s*[A-Z]\s*\)\s*=/.test(source) ? [...seen.keys()].find((k) => k.startsWith(`${name}(`) || k.startsWith(`${name} `)) : undefined
  return image ?? (seen.has(name) ? null : valueKey(name, source)) ?? definitionKey(name, source)
}

/**
 * 同じ名前の定義が 2 つあるかを見るときの名前。座標を使う初項 `s_0 = …`・`s_1 = …` は、計算エンジンがどちらも列の名前 `s` を返すので、
 * 番号をつけて別の名前にする（前の 2 項を使う漸化式は、初項が 2 本要る）
 */
export function definitionKey(name: string, source: string): string {
  // 環だけを決める f∈𝔽₃[X] は、式を決める f(X)=… と別の行
  if (declaredPolynomials(source).length > 0) return `${name}∈`
  // 番号 2 つの ψ_{j,k}(x) と ψ(x)、漸化式の N_{i,0}(t) と N_{i,p}(t)、点 P_{0,0} と P_{0,1} は、どれも別の行（core/src/textbook/two_indices.rs）
  const twice = /^\s*(?:[A-Za-z]|\{\w+\})(_(?:\(-?\d+,-?\d+\)|\([^(),]+,[^(),]+\)(?=\s*\()|(?:\d+|\([^(),]+\))\^\([^(),]+\)(?=\s*\())).*=/.exec(source)
  if (twice) return name + twice[1]
  // 関数の列 f_n(x)=… と、行き先の f(x)=… は別の行（教科書の f_n ⇉ f）。偏微分 f_x(x, y)=… は今までどおり f について
  const family = /^\s*(?:[A-Za-z]|\{\w+\})_\(?([i-nNM])\)?\s*\(([^()=]*)\)\s*=/.exec(source)
  if (family && !family[2].split(',').some((v) => v.trim() === family[1])) return `${name}_${family[1]}`
  // テンソルの断面 T_{::1}=A と T_{::2}=B は、どちらも T を決める別の行（core/src/tensors.rs）
  const slice = /^\s*(?:[A-Za-z]|\{\w+\})_\((?=[^()]*[:*])(?=[^()]*\d)([:*,\s\d]+)\)\s*=/.exec(source)
  if (slice) return `${name}_${slice[1].replace(/\s/g, '').replace(/\*/g, ':')}`
  const start = /^\s*(?:[A-Za-z]|\{\w+\})_\(?(\d+)\)?\s*=/.exec(source)
  return start && !/\d$/.test(name) ? `${name}${start[1]}` : name
}

function sequenceHeadName(lhs: string): string | null {
  const closingParen = (text: string, open: number): number => {
    let depth = 0
    for (let i = open; i < text.length; i++) {
      if (text[i] === '(') depth++
      if (text[i] === ')' && --depth === 0) return i
    }
    return -1
  }
  while (lhs) {
    lhs = lhs.replace(/\s*\^\s*(?:\(\s*\d+(?:\.0*)?\s*\)|\d+(?:\.0*)?)$/, '').trimEnd()
    const log = /^(?:ln|log)\s+/.exec(lhs)
    if (log && lhs[log[0].length] !== '(') {
      lhs = lhs.slice(log[0].length)
      continue
    }
    const group = /^(?:(?:ln|log)\s*)?\(/.exec(lhs)
    if (group && closingParen(lhs, group[0].length - 1) === lhs.length - 1) {
      lhs = lhs.slice(group[0].length, -1).trim()
      continue
    }
    // Look only at operators outside the parentheses of an index or power.
    const factors: string[] = []
    let start = 0
    for (let i = 0; i < lhs.length; i++) {
      if ((lhs[i] === '+' || lhs[i] === '-') && /[\w)]\s*$/.test(lhs.slice(0, i))) return null
      if (lhs[i] === '*' || lhs[i] === '⊛' || lhs[i] === '/') {
        factors.push(lhs.slice(start, i).trim())
        start = i + 1
      } else if (lhs[i] === '(') {
        const end = closingParen(lhs, i)
        if (end < 0) return null
        const prefix = lhs.slice(start, i).trim()
        if (/^(?:\d+(?:\.\d*)?|\.\d+)$/.test(prefix)) {
          factors.push(prefix)
          start = i
        }
        if (/^\s*[(\w{]/.test(lhs.slice(end + 1))) {
          factors.push(lhs.slice(start, end + 1).trim())
          start = end + 1
        }
        i = end
      }
    }
    // A trailing division keeps the sequence head in its numerator.
    if (lhs[start - 1] === '/') return sequenceHeadName(lhs.slice(0, start - 1).trim())
    if (factors.length) {
      factors.push(lhs.slice(start).trim())
      let name: string | null = null
      for (const factor of factors) {
        if (/^(?:\d+(?:\.\d*)?|\.\d+|[A-Za-z](?:_?(?:\d+|\(\d+\)))?|\{\w+\})$/.test(factor)) continue
        const head = sequenceHeadName(factor)
        if (!head || (name && name !== head)) return null
        name = head
      }
      return name
    }
    const head = /^([A-Za-z]|\{\w+\})_\(/.exec(lhs)
    if (!head || closingParen(lhs, head[0].length - 1) !== lhs.length - 1) return null
    const index = lhs.slice(head[0].length, -1)
    return /[A-Za-z]/.test(index) ? head[1].replace(/^\{|\}$/g, '') : null
  }
  return null
}

/** 添字なしで入力された初項を、同じ名前の数列がある場合に限り a_{1} の形にそろえる。 */
export function sequenceInitialLatex(latex: string, hasSequence: (name: string) => boolean): string {
  return latex.replace(/^(\s*)([A-Za-z])(\d+)(?=\s*=)/, (original, space: string, name: string, index: string) => {
    const param = name + index
    return !isReserved(param) && hasSequence(name) ? space + latexName(param) : original
  })
}

/** 範囲 range をおよそ n 個に区切る「きりの良い」刻み（1, 2, 5 × 10^k） */
export function niceStep(range: number, n: number): number {
  const raw = range / n
  const mag = 10 ** Math.floor(Math.log10(raw))
  const r = raw / mag
  return (r < 1.5 ? 1 : r < 3 ? 2 : r < 7 ? 5 : 10) * mag
}

/** x を表すのに要る小数の桁数（0.25 → 2、0.1 → 1、5 → 0）。12 桁まで */
function decimals(x: number): number {
  x = Math.abs(x)
  if (!Number.isFinite(x) || x === 0) return 0
  let d = Math.max(0, -Math.floor(Math.log10(x)))
  while (d < 12 && Math.abs(x * 10 ** d - Math.round(x * 10 ** d)) > 1e-9 * x * 10 ** d) d++
  return d
}

/**
 * 刻み step（と、刻みの基準の値 base。スライダーの値は 最小値 + 刻みの整数倍）で表せる桁まで丸め、
 * 余計な桁を落とした文字列にする（0.30000000000000004 → "0.3"）。
 * 刻みが 0.25 なら小数第2位まで書く（第1位までにすると 0.25 が "0.3" になる）
 */
export function formatNumber(v: number, step: number, base = 0): string {
  const digits = Math.max(decimals(step), decimals(base))
  // toFixed は小数 100 桁まで（1e-101 のような極小の刻みでは例外になる。#209）。それより細かい刻みは、有効数字 12 桁で書く
  if (digits > 100) return plainNumber(Number(v.toPrecision(12)))
  return plainNumber(Number(v.toFixed(digits)))
}

/**
 * 使っている値を見せる文（複素数のスライダーの値の文。#267）。刻みの桁で丸めた値が元の値（有効数字 12 桁）と違えば、
 * 元の値の桁で書く。つまみで動かした値は刻みの桁のまま、式の欄に書いた細かい値（0.987654i）は丸めない
 */
export function formatShown(v: number, step: number, base = 0): string {
  const coarse = formatNumber(v, step, base)
  const fine = Number(v.toPrecision(12))
  return Number(coarse) === fine ? coarse : plainNumber(fine)
}

/**
 * 数を、指数表記を使わない小数の文字列にする（1.01e-8 → "0.0000000101"、1e21 → "1000000000000000000000"）。
 * 計算エンジンは 1.01e-8 の e をネイピア数と読むので、式の欄に書き戻す数はこの形にする。桁は String と同じ（読み直すと同じ数）
 */
export function plainNumber(v: number): string {
  const s = String(v)
  const m = /^(-?)(\d+)(?:\.(\d+))?e([+-]\d+)$/.exec(s)
  if (!m) return s
  const [, sign, int, frac = '', e] = m
  const digits = int + frac
  const point = int.length + Number(e) // 小数点の位置（digits の先頭から）
  if (point <= 0) return `${sign}0.${'0'.repeat(-point)}${digits}`
  if (point >= digits.length) return sign + digits + '0'.repeat(point - digits.length)
  return `${sign}${digits.slice(0, point)}.${digits.slice(point)}`
}

/** 複素数 re + im·i を、数式入力欄に入れる形（LaTeX）にする。例: 1.5−0.5i → "1.5-0.5i" */
export function complexLatex(re: number, im: number, step: number, base = 0): string {
  const a = formatNumber(re, step, base)
  const b = formatNumber(im, step, base)
  if (b === '0') return a
  const imPart = b === '1' ? 'i' : b === '-1' ? '-i' : `${b}i`
  if (a === '0') return imPart
  return imPart.startsWith('-') ? `${a}${imPart}` : `${a}+${imPart}`
}

/**
 * 計算エンジンのエラー「変数 'a' はここでは使えません」から、パラメータにできる文字を取り出す。
 * パラメータにできない文字（x など）なら null。
 */
export function missingParam(error: string | undefined): string | null {
  return missingParams(error)[0] ?? null
}

/**
 * 誤り「変数 'a' はここでは使えません」の式で決めていない名前のうち、パラメータにできるもの（出てきた順。BF23）。
 * `lookup` は計算エンジンの `missing_names`（最初の名前から、同じ式のほかの決めていない名前も返す）。無ければ最初の名前だけ
 */
export function missingParams(error: string | undefined, lookup?: (first: string) => string[]): string[] {
  const m = error?.match(/変数 '([^']+)' はここでは使えません/)
  if (!m) return []
  const names = lookup ? lookup(m[1]) : [m[1]]
  return [...new Set(names)].filter(paramNameOk)
}

/**
 * 行の誤り「変数 'a' はここでは使えません」の a が、誤りのあるほかの行（a=(2,b,1,…,1) の b が未定義）の定義する名前なら、そのわけの文と、
 * 先に決める名前（b）。a のスライダーを足すボタンは出さない。`rows` は、ほかの行の定義の名前・誤り・決めていない名前。当てはまらなければ null
 */
export function waitsFor(error: string | undefined, rows: () => { name: string | null; error?: string; missing?: string[] }[]): { error: string; missing: string[] } | null {
  const name = missingParam(error)
  if (name === null) return null
  const row = rows().find((r) => r.name === name && r.error)
  if (!row) return null
  const missing = missingParams(row.error, (first) => (row.missing?.[0] === first ? row.missing : [first])).filter((n) => n !== name)
  const [a, why] = [prettyName(name), missing.map(prettyName).join(', ')]
  return { error: `${a} が決まっていません（${a} の行${missing.length > 0 ? `の ${why} が決まっていない` : 'に誤りがある'}ため）`, missing }
}

/**
 * 組の行の誤り「変数 'x' はここでは使えません（使える変数: u, v）」で、使える媒介変数の一部（u）だけを使い、残り（v）を使っていないなら、
 * 「x を v と読む」ボタン（行の x を v に書き換えた LaTeX。文書 21 の RD10）。`text` は計算エンジン用の式（使っている名前を見る）。
 * 文字 1 つの名前だけ。行が組 (…) でない・使える媒介変数を 1 つも使っていない・全部使っているなら null
 */
export function readAsUnused(error: string | undefined, latex: string, text: string): { label: string; latex: string } | null {
  const m = error?.match(/変数 '([A-Za-z])' はここでは使えません（使える変数: ([a-z](?:, [a-z])*)）/)
  if (!m || !/^\s*(\\left\s*)?\(/.test(latex)) return null
  const from = m[1]
  const allowed = m[2].split(', ')
  // 関数の名前（sin など）はそのまま、ほかの文字の並び（続けて書いた積 xu）は 1 文字ずつ
  const used = new Set(text.match(/[A-Za-z]+/g)?.flatMap((w) => (ENGINE_NAMES.includes(w) ? [w] : [...w])) ?? [])
  if (!allowed.some((n) => used.has(n))) return null
  const to = allowed.find((n) => !used.has(n))
  if (!to || allowed.includes(from)) return null
  const out = renameLetter(latex, from, to)
  return out === latex ? null : { label: `${from} を ${to} と読む`, latex: out }
}

/** LaTeX の中の文字 from（命令の名前・\operatorname{…}・\text{…} の中は除く）を to に書き換える */
function renameLetter(latex: string, from: string, to: string): string {
  let out = ''
  for (let i = 0; i < latex.length; ) {
    if (latex[i] === '\\') {
      const cmd = /^\\([A-Za-z]+|.)/.exec(latex.slice(i))?.[0] ?? '\\'
      out += cmd
      i += cmd.length
      // 名前・文字列を書く命令の波括弧は、そのまま写す
      if (/^\\(operatorname|text|textrm|mathrm|mbox)$/.test(cmd)) {
        while (latex[i] === ' ') out += latex[i++]
        if (latex[i] === '{') {
          let depth = 0
          do {
            const c = latex[i++]
            out += c
            if (c === '{') depth++
            else if (c === '}') depth--
          } while (i < latex.length && depth > 0)
        }
      }
      continue
    }
    out += latex[i] === from ? to : latex[i]
    i++
  }
  return out
}

/** 決めていない名前が、スライダーにできる名前か。座標（x など）・定数（e, i）・内部の名前は除く */
function paramNameOk(name: string): boolean {
  // 添字の付いた名前 omega0・k_B・bar_B2・bar_B_infty も（文書 21 の RD3。LaTeX の名前が無ければ下で外す）
  if (!/^[A-Za-z](?:[A-Za-z_]*[A-Za-z])?\d*$/.test(name)) return false
  // 2 文字以上の名前は、名前に使える文字（\alpha・\hat{x} など。計画 M13）と、\operatorname{名前} の知らない名前（文書 21 の D3）だけ
  if (name.length > 1 && !/^[a-zA-Z]\d+$/.test(name) && nameLatex(name) === null && !operatorName(name)) return false
  return !isReserved(name)
}

/**
 * 決めていない名前の「追加」ボタン（BF23）: スライダーにする名前は 1 つのボタン（「a, b のスライダーを追加」。押すと全部足す。
 * 1 つずつのボタンにすると、押した後に残りのボタンの位置がずれる）、関数の呼び出しの形 f(…) の名前は、1 つずつ「f(x) の定義を追加」。
 * a(x^2-y^2) のように、掛け算とも読める形（looksLikeProduct）なら、スライダーのほうを先に出し、関数の定義も選べる（`as` = スライダーの行にする）。
 * `latex` は呼び出しの形を見る式（欄の式なら、その欄の LaTeX）
 */
export function addButtons(names: string[], latex = ''): { label: string; names: string[]; as?: 'slider' }[] {
  const calls = names.filter((n) => calledAsFunction(latex, n))
  const products = calls.filter((n) => looksLikeProduct(latex, n))
  const sliders = names.filter((n) => !calls.includes(n) || products.includes(n))
  return [
    ...(sliders.length ? [{ label: `${sliders.map(prettyName).join(', ')} のスライダーを追加`, names: sliders, ...(products.length ? { as: 'slider' as const } : {}) }] : []),
    ...calls.map((n) => ({ label: `${prettyName(n)}(x) の定義を追加`, names: [n] })),
  ]
}

/**
 * 名前 name の後ろの括弧が、どれも和か差 a(x^2-y^2)・k\left(x+1\right) だけで、文字も係数によく使うものか（掛け算とも読める）。
 * f・g・h・p・q・F・G・u・v など関数によく使う文字、f'(…)・a(x)・a(x, y) は、今までどおり関数の呼び出し
 */
export function looksLikeProduct(latex: string, name: string): boolean {
  if (!/^[a-eklmnrsABCKM]\d*$/.test(name)) return false
  const text = latex.replace(/\\left(?![a-z])|\\right(?![a-z])/g, '')
  const head = new RegExp(`(^|[^a-zA-Z\\\\])${name[0]}${name.length > 1 ? `_(?:\\{\\s*${name.slice(1)}\\s*\\}|${name.slice(1)})` : ''}\\s*([('^])`, 'g')
  let found = false
  for (let m = head.exec(text); m; m = head.exec(text)) {
    if (m[2] !== '(') {
      if (m[2] === "'") return false
      continue
    }
    let depth = 1
    let sum = false
    let k = head.lastIndex
    for (; k < text.length && depth > 0; k++) {
      const c = text[k]
      if ('({['.includes(c)) depth++
      else if (')}]'.includes(c)) depth--
      else if (depth === 1 && c === ',') return false
      else if (depth === 1 && (c === '+' || c === '-') && text.slice(head.lastIndex, k).trim() !== '') sum = true
    }
    if (!sum) return false
    found = true
  }
  return found
}

/** 数式入力欄の LaTeX で、文字 name が関数の呼び出しの形 name(…) で使われているか（name\left( か name( が続く） */
export function calledAsFunction(latex: string, name: string): boolean {
  const l = latexName(name)
  // 添字は括弧の有無を問わない（\varphi_1(x) と \phi_{1}）。\phi と \varphi・\overline と \bar は同じ名前（文書 21 の RD3）
  const n = l
    .replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    .replace(/_\\\{((?:\\\\)?\w+)\\\}/g, (_, s: string) => `_(?:\\{\\s*${s}\\s*\\}|${s})`)
    .replace(/^\\\\(phi|theta|rho|sigma)/, '\\\\(?:var)?$1')
    .replace(/^\\\\overline/, '\\\\(?:overline|bar)')
  // 命令で始まる名前（\alpha・\operatorname{area}）は、前の文字を見ない（\cdot\operatorname{area}(x) の t で外さない）
  const before = l.startsWith('\\') ? '' : '(^|[^a-zA-Z\\\\])'
  // 導関数の形 f'(x)・f''(x)・f^{\prime}(x)・f^{(3)}(x) も呼び出し（文書 21 の RD4。未定義の f に「f(x) の定義を追加」を出す）
  const primes = String.raw`(?:'|\^\{?\\prime\}?|\^\{\\prime\\prime\}|\^\{\(\d+\)\}|\^\{\\left\(\d+\\right\)\})*`
  return new RegExp(`${before}${n}\\s*${primes}\\s*(\\\\left\\(|\\()`).test(latex)
}

/**
 * 計算エンジンのエラー「次元を 5 にしてください」「次元を 5 以上にしてください」から、必要な次元を取り出す。
 * 次元のエラーでなければ null
 */
export function neededDims(error: string | undefined): number | null {
  const m = error?.match(/次元を (\d+) (?:以上)?にしてください/)
  return m ? Number(m[1]) : null
}

/**
 * 打った式が 4 本目以降の座標（w, w₂, …）を x, y, z と一緒に使っていて、空間の次元が足りないとき、上げる次元。上げないなら null。
 * `w = 2` のような値の行、x ∈ ℝ⁴・(z, w) ∈ ℂ² のような宣言の行は、書いた人が決めるので上げない（「次元を 4 にする」のボタンは出る）
 */
export function dimsToRaise(latex: string, error: string | undefined): number | null {
  const need = /^w[₀-₉\d]* を使うには/.test(error ?? '') ? neededDims(error) : null
  if (need === null || need > 10 || /\\in(?![a-zA-Z])/.test(latex)) return null
  const letters = latex.replace(/\\(?:operatorname|mathrm|text)\{[^}]*\}/g, ' ').replace(/\\[a-zA-Z]+/g, ' ')
  return /[xyz]/.test(letters) && /[=<>]|\\(?:le|ge|lt|gt|leq|geq)(?![a-zA-Z])/.test(latex) ? need : null
}

/** スライダーの刻み。刻み（Step）を決めていれば、その値。無ければ範囲のおよそ 1/200 のきりの良い値 */
export function sliderStep(slider: { min: number; max: number; step?: number }): number {
  if (slider.step && slider.step > 0) return slider.step
  return slider.max > slider.min ? niceStep(slider.max - slider.min, 200) : 0.01
}

/**
 * ▶ を止めた値: 刻み（決めていなければ自動の刻み `sliderStep`）の整数倍の所にそろえ、最小値〜最大値に収める。
 * 行の LaTeX は刻みの桁で書くので、使っている値と行・保存の値がこれで一致する（文書 6 の L4 の続き）
 */
export function stopValue(v: number, slider: { min: number; max: number; step?: number }): number {
  const s = snapToStep(v, { min: slider.min, step: sliderStep(slider) })
  return Math.min(slider.max, Math.max(slider.min, s))
}

/** 複素数のスライダーの再生で、1 秒に回る角（ラジアン） */
export const TURN_PER_SECOND = 0.65

/**
 * 複素数のスライダーの再生: 絶対値を変えずに、原点のまわりを角 angle だけ回した値。範囲に原点が無ければ、範囲の真ん中のまわり。
 * 円が範囲からはみ出すときは、入る大きさに縮める。中心にいるときは、範囲の 6 割の円から始める
 */
export function turned([re, im]: [number, number], { min, max }: { min: number; max: number }, angle: number): [number, number] {
  const c = min < 0 && 0 < max ? 0 : (min + max) / 2
  const limit = Math.min(c - min, max - c)
  let r = Math.hypot(re - c, im - c)
  if (r < 1e-9 * (max - min)) r = 0.6 * limit
  r = Math.min(r, limit)
  const a = Math.atan2(im - c, re - c) + angle
  return [c + r * Math.cos(a), c + r * Math.sin(a)]
}

/**
 * つまみ・点のドラッグで動かした値を、行の LaTeX に書く値にそろえる（#278。文書 18 の区切りの決めごと 3）。刻みを決めていれば
 * 最小値から刻みの整数倍（snapToStep）、決めていなければ自動の刻み（sliderStep）の桁に丸める（complexLatex が書く桁と同じ）。
 * 前は 3.61… で計算して行には a=3.6 と書き、保存して開き直すと図が変わった。見える値と使う値を同じにする
 */
export function sliderValue(v: number, slider: { min: number; max: number; step?: number }): number {
  return Number(formatNumber(snapToStep(v, slider), sliderStep(slider), slider.min))
}

/** 刻みを決めたスライダーの値を、最小値から刻みの整数倍の所にそろえる（刻みが自動ならそのまま） */
export function snapToStep(v: number, slider: { min: number; step?: number }): number {
  if (!slider.step || !(slider.step > 0)) return v
  const k = Math.round((v - slider.min) / slider.step)
  return Number((slider.min + k * slider.step).toPrecision(12))
}
