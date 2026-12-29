// 座標の字の添字が付いた名前 `\sigma_x=\begin{pmatrix}…\end{pmatrix}`・`v_x=3`・`e_y=(0,1)`・`v_x(t)=\cos t`。
// 添字の座標は偏微分（f_x・u_{xx}）と同じ字なので、1 行だけでは決められない。一覧の行を全部見て、次のときだけ 1 つの名前にする:
//   ・`X_s=…` か `X_s(t)=…` の行がある（右辺に X も、添字の座標も無い）
//   ・X が、添字の付かない形（関数 f(x,y)・行列 A・数列 a）ではどの行にも出てこない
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

/** 一覧の行（LaTeX）で決めた、座標の字の添字つきの名前（`\sigma x`・`v xx` の形。並びは行の順） */
export function namedSubscripts(rows: readonly string[]): string[] {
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
