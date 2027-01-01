// 座標の字の添字が付いた名前 `\sigma_x=\begin{pmatrix}…\end{pmatrix}`・`v_x=3`・`e_y=(0,1)`・`v_x(t)=\cos t`。
// 添字の座標は偏微分（f_x・u_{xx}）と同じ字なので、1 行だけでは決められない。一覧の行を全部見て、次のときだけ 1 つの名前にする:
//   ・`X_s=…` か `X_s(t)=…` の行がある（右辺に X も、添字の座標も無い）
//   ・X が、添字の付かない形（関数 f(x,y)・行列 A・数列 a）ではどの行にも出てこない
//
// 座標でない字・語の添字 `R_s=\frac{2GM}{c^2}`・`T_{\text{env}}=20` は、数列の項 a_n と同じ形なので、次のときに 1 つの名前にする（[`namedConstants`]）:
//   ・値の行 `X_s=…` があり、右辺に番号 s が無い（A_s=[0,s] は集合の族）
//   ・`X(t)=…` の右辺に X_s がある（T(t)=T_a+(T_0-T_a)e^{-kt}。自分の項ではありえない）
//   番号によく使う i〜n・p・q の 1 字・続いた字（abc・ijk）と、Σ や ∈ で動かしている字は、今までどおり番号
// 偏微分方程式 u_t=u_{xx}・微分した式 f_x(1,2) は、X が右辺やほかの行にあるので今までどおり。

/** 添字にできる座標の字 → 計算エンジンの名前 */
const COORDINATE: Record<string, string> = { x: 'x', y: 'y', z: 'z', r: 'r', t: 't', '\\theta': 'theta', '\\phi': 'phi', '\\varphi': 'phi' }

/** 名前の本体にしない字: 座標・虚数単位・微分の記号 */
const NOT_BASE = /^(?:[xyzwtdi]|\\(?:pi|[dD]elta|partial|nabla|theta|phi|varphi|int|oint|sum|prod|lim|max|min|sup|inf|log|ln|bigcup|bigcap|to|in))$/

const tokens = (row: string): string[] => (row.replace(/\\(?:begin|end|operatorname\*?|mathrm|text|textbf)\s*\{[^{}]*\}/g, ' # ').replace(/\\(?:left|right|,|;|!|:|quad|displaystyle)(?![A-Za-z])/g, ' ').match(/\\[A-Za-z]+|\\.|\S/g) ?? [])

/** 位置 k の `_` の後ろの添字: 座標だけなら計算エンジンの名前（xx・theta）、ほかは null。`next` は添字の後ろの位置 */
function subscriptAt(ts: string[], k: number): { name: string | null; digits: boolean; next: number } {
  let end = k + 1
  if (ts[k + 1] === '{') {
    while (end < ts.length && ts[end] !== '}') end++
  }
  const inner = ts.slice(k + 1, end + 1).filter((t) => t !== '{' && t !== '}')
  const letters = inner.map((t) => (Object.hasOwn(COORDINATE, t) ? COORDINATE[t] : null))
  const named = letters.length > 0 && letters.length <= 3 && letters.every((t) => t !== null) && (letters.length === 1 || letters.every((t) => t!.length === 1))
  return { name: named ? letters.join('') : null, digits: inner.length > 0 && inner.every((t) => /^\d$/.test(t)), next: end + 1 }
}

/** 行 `X_s=…`・`X_s(t)=…` の X・s と、右辺 */
function definition(ts: string[]): { base: string; sub: string; right: string[]; called: boolean } | null {
  if (!/^(?:[A-Za-z]|\\[a-z]+)$/i.test(ts[0] ?? '') || NOT_BASE.test(ts[0]) || ts[1] !== '_') return null
  const sub = subscriptAt(ts, 1)
  if (sub.name === null) return null
  let k = sub.next
  if (ts[k] === '(') {
    const close = ts.indexOf(')', k)
    // 引数は文字の並びだけ（境界の条件 u_x(0,t)=0 は名前でない）
    if (close < 0 || !ts.slice(k + 1, close).every((t, i) => (i % 2 === 0 ? /^(?:[a-z]|\\[a-z]+)$/.test(t) : t === ','))) return null
    // 引数に添字の座標が入る u_x(x,t)=… は偏微分
    if (ts.slice(k + 1, close).some((t) => sub.name!.includes(COORDINATE[t] ?? '?'))) return null
    k = close + 1
  }
  if (ts[k] !== '=' || k + 1 >= ts.length || ts.slice(k + 1).includes('=')) return null
  return { base: ts[0], sub: sub.name, right: ts.slice(k + 1), called: k > sub.next }
}

const CONSTANT = String.raw`(?<![A-Za-z\\])([A-Za-z]|\\[a-z]+)\s*_\s*(?:\{\s*\\(?:text|mathrm|textrm|rm)\s*(?:\{\s*([A-Za-z]{1,8})\s*\}|([A-Za-z]{1,8}))\s*\}|\\(?:text|mathrm|textrm)\s*\{\s*([A-Za-z]{1,8})\s*\}|\{\s*([a-z]{1,8})\s*\}|([a-z]))`
const ANY_CONSTANT = new RegExp(CONSTANT, 'g')
const CONSTANT_ROW = new RegExp(`^\\s*${CONSTANT}\\s*=([^=]+)$`)
const FUNCTION_ROW = /^\s*([A-Za-z])\s*(?:\\left\s*)?\(([^()=]*?)(?:\\right\s*)?\)\s*=([^=]+)$/

/** 番号でなく、名前の一部と読める添字か。`word` は \text・\mathrm で書いたもの */
function plainSubscript(sub: string, word: boolean): boolean {
  if (word) return true
  if (sub.length === 1) return /[a-hosuvw]/.test(sub)
  if (sub.length === 2 || /^(?:[i-np-t]+|[xyzrt]+|max|min)$/.test(sub)) return false
  return [...sub].some((c, k) => k > 0 && c.charCodeAt(0) !== sub.charCodeAt(k - 1) + 1)
}

/** 一覧の行で決めた・使っている、座標でない字や語の添字つきの定数（`R s`・`T env` の形） */
function namedConstants(rows: readonly string[]): string[] {
  const used = rows.map((r) => [...r.matchAll(ANY_CONSTANT)].map((m) => ({ base: m[1], sub: (m[2] ?? m[3] ?? m[4] ?? m[5] ?? m[6])!, word: (m[2] ?? m[3] ?? m[4]) !== undefined })))
  if (used.every((u) => u.length === 0)) return []
  const out: string[] = []
  const moved = (s: string) => s.length === 1 && rows.some((r) => new RegExp(String.raw`(?<![A-Za-z\\])${s}\s*(?:\\in(?![a-z])|\\to(?![a-z]))|_\s*\{\s*${s}\s*=|\\(?:sum|prod|bigcup|bigcap|max|min|sup|inf)\s*_\s*\{?\s*${s}(?![A-Za-z])|\\(?:forall|exists)\s*${s}(?![A-Za-z])`).test(r))
  const add = (u: { base: string; sub: string; word: boolean }) => {
    const key = `${u.base} ${u.sub}`
    if (!NOT_BASE.test(u.base) && plainSubscript(u.sub, u.word) && !moved(u.sub) && !out.includes(key)) out.push(key)
  }
  rows.forEach((r, k) => {
    const own = CONSTANT_ROW.exec(r)
    if (own) {
      const [u, right] = [used[k][0], own[7]]
      const letter = u.sub.length === 1 && new RegExp(String.raw`(?<![A-Za-z\\_]|_\s*\{\s*)${u.sub}(?![A-Za-z])`).test(right)
      // 集合・区間の右辺は、番号によらない族のこともある
      if (!letter && !/^\s*(?:\\left\s*)?(?:\\\{|\[|\\emptyset|\\varnothing|\\mathbb)/.test(right)) add(u)
    }
    const f = FUNCTION_ROW.exec(r)
    if (f) used[k].filter((u) => u.base === f[1] && !f[2].includes(u.sub)).forEach(add)
  })
  return out
}

/** 一覧の行（LaTeX）で決めた、添字の字・語まで 1 つの名前（`\sigma x`・`v xx`・`T env` の形。並びは行の順） */
export function namedSubscripts(rows: readonly string[]): string[] {
  const constants = namedConstants(rows)
  const coordinates = coordinateNames(rows)
  return constants.length === 0 ? coordinates : [...coordinates, ...constants.filter((n) => !coordinates.includes(n))]
}

function coordinateNames(rows: readonly string[]): string[] {
  // 添字の座標と = の無い一覧（ほとんど）は、字だけを見て終わる
  if (!rows.some((r) => /^\s*\\?[A-Za-z]+\s*_\s*\{?\s*(?:[xyzrt]|\\(?:theta|phi|varphi))(?![A-Za-z])|^\s*\\?[A-Za-z]+\s*_\s*\{\s*[xyzrt]{2,3}\s*\}/.test(r))) return []
  const all = rows.map(tokens)
  const out: string[] = []
  const heads = all.map(definition)
  const functions = new Set(heads.filter((d) => d?.called).map((d) => `${d!.base} ${d!.sub}`))
  /** 位置 k の X が X_s・X_1 の形か。関数と決めていない X_s の後ろの括弧 u_x(0,t) は、偏微分の値 */
  const subscripted = (ts: string[], k: number) => {
    if (ts[k + 1] !== '_') return false
    const { name, digits, next } = subscriptAt(ts, k + 1)
    return digits || (name !== null && (ts[next] !== '(' || functions.has(`${ts[k]} ${name}`)))
  }
  const bare = new Map<string, boolean>()
  /** X が、座標・数の添字の付かない形で出てくるか（e だけは、自然対数の底と別なのでよい） */
  const alone = (base: string) => {
    let seen = bare.get(base)
    if (seen === undefined) {
      seen = base !== 'e' && all.some((ts) => ts.some((t, k) => t === base && !subscripted(ts, k)))
      bare.set(base, seen)
    }
    return seen
  }
  for (const d of heads) {
    if (!d || alone(d.base)) continue
    const inside = d.right.some((t, k) => (t === d.base && (d.base !== 'e' || d.right[k + 1] === '_')) || (Object.hasOwn(COORDINATE, t) && d.sub.includes(COORDINATE[t]) && d.right[k - 1] !== '_' && d.right[k - 1] !== '{'))
    const key = `${d.base} ${d.sub}`
    if (!inside && !out.includes(key)) out.push(key)
  }
  return out
}
