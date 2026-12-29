// とびとびの微積分・q 解析・分数階の書き方（文書 41 の CG4）を、変換の前に字句の並びのまま計算エンジンの命令にする。
//
// latex.ts の Converter が、受け取った字句をここに 1 回通す。計算エンジンの文をそのまま入れる字句は、頭に RAW を付ける（token() が文字のまま出す）。
// ここで命令にするのは、1 通りにしか読めない形だけ:
//
//   {}_aD_x^\alpha・{}^{C}D^\alpha・{}^{GL}D^\alpha・D_{0+}^\alpha・\frac{d^\alpha}{dx^\alpha}   → @fracd(α,a,x)・@capd・@glfd・@fraci
//   \Delta^k f(0)・\nabla^2 a_n                                                             → @findiff(k)・@backdiff(k)
//   x^{\underline k}・x^{\overline 3}                                                         → x^(@under(k))・x^(@over(3))
//   [3]_{1/2}・\binom nk_q                                                                    → @qnum(3,(1/2))・@qbinom(n,k,q)
//   \int_0^a f\,d_qx・\int_{\mathbb T}f\,\Delta t・\int_a^b f\,\Delta t                          → @qint(x,q,0,a)(…)・@tsint(t,"集合")(…)・@tsint(t,a,b)(…)
//
// D^{1/2}f・I^\alpha f・D_qf・[n]_q・\Delta f(n)・f^\Delta(t) は、同じ字のスライダー・行列・関係があるかもしれないので、書いたままの文で送り、
// 計算エンジン（core/src/parser/discrete.rs）が名前を見て決める

type Token = string

/** 計算エンジンの文をそのまま入れる字句の印 */
export const RAW = '\u0001'
const raw = (text: string) => RAW + text

const SPACES = new Set([' ', '\\,', '\\;', '\\:', '\\!', '\\ ', '~', '\\quad', '\\qquad'])
const INTEGRALS = new Set(['\\int', '\\intop', '\\smallint'])
const OPEN = new Set(['{', '(', '[', '\\{', '\\lbrack'])
const CLOSE = new Set(['}', ')', ']', '\\}', '\\rbrack'])
const FRACTIONS = new Set(['\\frac', '\\dfrac', '\\tfrac'])
const MARKS = /^(?:\\(?:Delta|nabla|int|intop|smallint|underline|overline|[dt]?frac|[dt]?binom)|D|I|\{|\[|\\lbrack|\\left)$/

const skip = (toks: Token[], k: number) => {
  while (SPACES.has(toks[k] ?? '')) k++
  return k
}

/** 位置 k の引数 1 つ（{…} の中身か、字句 1 つ）と、次の位置 */
function argument(toks: Token[], k: number): { arg: Token[]; next: number } | null {
  k = skip(toks, k)
  if (toks[k] === undefined || CLOSE.has(toks[k])) return null
  if (toks[k] !== '{') {
    // 括弧の無い ^\frac12
    if (FRACTIONS.has(toks[k])) {
      const a = argument(toks, k + 1)
      const b = a && argument(toks, a.next)
      return b ? { arg: toks.slice(k, b.next), next: b.next } : null
    }
    return { arg: [toks[k]], next: k + 1 }
  }
  let depth = 0
  for (let j = k; j < toks.length; j++) {
    if (toks[j] === '{') depth++
    else if (toks[j] === '}' && --depth === 0) return { arg: toks.slice(k + 1, j), next: j + 1 }
  }
  return null
}

/** 位置 k からの下付き・上付き（どちらの順でも。それぞれ 1 つまで） */
function scripts(toks: Token[], k: number): { sub: Token[] | null; sup: Token[] | null; next: number } {
  let sub: Token[] | null = null
  let sup: Token[] | null = null
  for (;;) {
    const at = skip(toks, k)
    const mark = toks[at]
    if ((mark !== '_' || sub) && (mark !== '^' || sup)) return { sub, sup, next: k }
    const a = argument(toks, at + 1)
    if (!a) return { sub, sup, next: k }
    if (mark === '_') sub = a.arg
    else sup = a.arg
    k = a.next
  }
}

const plain = (toks: Token[]) => toks.filter((t) => !SPACES.has(t))
const text = (toks: Token[]) => plain(toks).join('')

/** 微分する文字とみなす添字（ほかは始まりの点。計算エンジンの MOVING と同じ） */
const MOVING = /^[xyztsuvw]$/

/** 右肩が、整数・1 文字のアルファベット（n 階）でない階数か */
const fractionalOrder = (sup: Token[]) => {
  const t = text(sup)
  return t !== '' && !/^-?\d+$/.test(t) && !/^[A-Za-z]$/.test(t) && !/^\(.*\)$/.test(t) && (/\\frac|\/|\./.test(t) || /^\\(?:alpha|beta|gamma|nu|mu)\b/.test(t))
}

/** 始まりの点の `0+`・`a^+` の + を外す。+ が無ければ、そのまま */
function startPoint(sub: Token[]): { at: Token[]; plus: boolean } {
  const t = plain(sub)
  if (t.length > 1 && t.at(-1) === '+') return { at: t.slice(0, t.at(-2) === '^' ? -2 : -1), plus: true }
  if (t.length > 4 && t.slice(-4).join('') === '^{+}') return { at: t.slice(0, -4), plus: true }
  return { at: t, plus: false }
}

/** 位置 k からの分数階の演算子 */
function fractionalOperator(toks: Token[], k: number): { out: Token[]; next: number } | null {
  let kind = ''
  let start: Token[] | null = null
  let pre = false
  let at = k
  if (toks[k] === '{' && toks[k + 1] === '}') {
    const s = scripts(toks, k + 2)
    if (!s.sub && !s.sup) return null
    pre = true
    at = skip(toks, s.next)
    if (s.sup) {
      const word = text(s.sup).replace(/^\\(?:mathrm|text|operatorname)\{(.*)\}$/, '$1')
      if (!['C', 'RL', 'GL', 'c'].includes(word)) return null
      kind = word === 'GL' ? 'glfd' : word === 'RL' ? 'fracd' : 'capd'
    }
    if (s.sub) start = startPoint(s.sub).at
  }
  let letter = toks[at]
  let after = at + 1
  if (letter === '\\mathcal' || letter === '\\mathrm') {
    const a = argument(toks, at + 1)
    if (!pre || !a) return null
    letter = text(a.arg)
    after = a.next
  }
  if (letter !== 'D' && letter !== 'I') return null
  const s = scripts(toks, after)
  // 前の添字も下付きも無い D^{1/2}・D^2・I^\alpha は、計算エンジンが名前を見て決める
  if (!s.sup || text(s.sup) === '' || (!pre && !s.sub)) return null
  let variable: Token[] | null = null
  if (s.sub) {
    const p = startPoint(s.sub)
    if (p.plus && start === null) start = p.at
    else if (start !== null || MOVING.test(text(s.sub))) variable = plain(s.sub)
    else start = p.at
    // 前の添字も + も無い D_a^{1/2} は、計算エンジンが名前を見て決める
    if (!pre && !p.plus) return null
  }
  if (variable && !(variable.length === 1 && /^[A-Za-z]$/.test(variable[0]))) return null
  if (letter === 'I') {
    if (kind !== '' && kind !== 'fracd') return null
    kind = 'fraci'
  }
  // 始まりの点を書いていなければ省く（計算エンジンが 0 にして、そう知らせる）
  const args = start || variable ? [...s.sup, raw(','), ...(start ?? ['0'])] : [...s.sup]
  if (variable) args.push(raw(','), ...variable)
  return { out: [raw(` @${kind || 'fracd'}(`), ...args, raw(') ')], next: s.next }
}

/** 位置 k（`\Delta`・`\nabla` の次）から直後の項が、番号の文字を使い、座標の文字を使わないか（決めるのは計算エンジン） */
function indexOperand(toks: Token[], k: number): boolean {
  let depth = 0
  let index = false
  for (let j = k; j < toks.length; j++) {
    const t = toks[j]
    if (OPEN.has(t)) depth++
    else if (CLOSE.has(t)) {
      if (depth === 0) break
      depth--
    }
    if (depth === 0 && ['+', '-', '=', '<', '>', ',', '\\cdot', '\\le', '\\ge'].includes(t)) break
    if (/^[xyz]$/.test(t)) return false
    // 番号が数の a_5 も（数列でなければ、計算エンジンがラプラシアンに戻す）
    if (/^[nkmij]$/.test(t) || (depth === 0 && t === '_')) index = true
  }
  return index
}

/** 作用素だけの等式の行か（\Delta\nabla=\Delta-\nabla・\nabla^2=(1-E^{-1})^2）。E か、1 階の \nabla があるときだけ */
function shiftsOnly(toks: Token[]): boolean {
  const own = plain(toks)
  return own.every((t) => /^(?:E|\\Delta|\\nabla|[0-9{}()^+=-]|\\left|\\right|\\ne)$/.test(t))
    && own.some((t, k) => t === 'E' || (t === '\\nabla' && own[k + 1] !== '^'))
}

/** 階数を書いた差分 `\Delta^k`・`\nabla^2`（下付きが無いもの） */
function differenceOrder(toks: Token[], k: number): { out: Token[]; next: number } | null {
  const s = scripts(toks, k + 1)
  if (s.sub || !s.sup) return null
  const order = text(s.sup)
  if (!/^(?:\d+|[a-z]|[a-z][+-]\d+)$/.test(order)) return null
  // \nabla^2 u は今までどおりラプラシアン
  if (toks[k] === '\\nabla' && order === '2' && !indexOperand(toks, s.next) && !shiftsOnly(toks)) return null
  return { out: [raw(toks[k] === '\\Delta' ? ' @findiff(' : ' @backdiff('), ...s.sup, raw(') ')], next: s.next }
}

/** 右肩の `\underline{k}`・`\overline{3}`（位置 k は `^`）。上線は、数か番号の文字だけ（\overline z は共役） */
function factorialPower(toks: Token[], k: number): { out: Token[]; next: number } | null {
  const a = argument(toks, k + 1)
  let line = a && plain(a.arg)
  let next = a?.next ?? 0
  if (line?.length === 1 && (line[0] === '\\underline' || line[0] === '\\overline')) {
    // 括弧の無い ^\underline{k}
    const b = argument(toks, next)
    if (!b) return null
    line = [line[0], '{', ...b.arg, '}']
    next = b.next
  }
  if (!line || (line[0] !== '\\underline' && line[0] !== '\\overline')) return null
  const inner = argument(line, 1)
  if (!inner || inner.next !== line.length || inner.arg.length === 0) return null
  if (line[0] === '\\overline' && !/^(?:\d+|[nkm])$/.test(text(inner.arg))) return null
  return { out: ['^', '{', raw(line[0] === '\\underline' ? ' @under(' : ' @over('), ...inner.arg, raw(') '), '}'], next }
}

/** 分数階の `\frac{d^\alpha f}{dx^\alpha}`・`\frac{d^{1/2}}{dx^{1/2}}`（階数が整数・n 階なら、今までの読み） */
function fractionalQuotient(toks: Token[], k: number): { out: Token[]; next: number } | null {
  const num = argument(toks, k + 1)
  const den = num && argument(toks, num.next)
  if (!den) return null
  const letter = (ts: Token[]) => {
    const at = skip(ts, 0)
    if (ts[at] === 'd' || ts[at] === '\\partial') return at + 1
    return (ts[at] === '\\mathrm' || ts[at] === '\\operatorname') && ts.slice(at + 1, at + 4).join('') === '{d}' ? at + 4 : -1
  }
  const [p, q] = [letter(num.arg), letter(den.arg)]
  if (p < 0 || q < 0) return null
  const over = scripts(num.arg, p)
  const v = skip(den.arg, q)
  if (over.sub || !over.sup || !/^[A-Za-z]$/.test(den.arg[v] ?? '') || !fractionalOrder(over.sup)) return null
  const under = scripts(den.arg, v + 1)
  if (under.sub || !under.sup || text(under.sup) !== text(over.sup) || skip(den.arg, under.next) !== den.arg.length) return null
  const body = num.arg.slice(over.next)
  const head = [raw(' @fracd('), ...over.sup, raw(',0,'), den.arg[v], raw(') ')]
  return { out: plain(body).length === 0 ? head : [raw('('), ...head, ...body, raw(')')], next: den.next }
}

/** 整数でない数の下付き `[3]_{1/2}`・`\left[3\right]_{0.5}!` と `\binom nk_q` */
function qNumber(toks: Token[], k: number): { out: Token[]; next: number } | null {
  if (/^\\[dt]?binom$/.test(toks[k])) {
    const n = argument(toks, k + 1)
    const r = n && argument(toks, n.next)
    if (!r || toks[r.next] !== '_') return null
    const q = argument(toks, r.next + 1)
    if (!q) return null
    return { out: [raw(' @qbinom('), ...n.arg, raw(','), ...r.arg, raw(','), ...q.arg, raw(') ')], next: q.next }
  }
  const left = toks[k] === '\\left'
  const from = left ? k + 1 : k
  if (toks[from] !== '[' && toks[from] !== '\\lbrack') return null
  let depth = 0
  for (let j = from; j < toks.length; j++) {
    if (OPEN.has(toks[j])) depth++
    else if (CLOSE.has(toks[j]) && --depth === 0) {
      if (toks[j] !== ']' && toks[j] !== '\\rbrack') return null
      if (toks[j + 1] !== '_') return null
      const sub = argument(toks, j + 2)
      if (!sub || toks[skip(toks, sub.next)] === '^' || !/^(?:\\[dt]?frac(?:\d\d|\{\d+\}\{\d+\})|\d+\/\d+|\d*\.\d+)$/.test(text(sub.arg))) return null
      const inner = toks.slice(from + 1, left ? j - 1 : j)
      if (plain(inner).length === 0) return null
      return { out: [raw(' @qnum('), ...inner, raw(','), ...sub.arg, raw(') ')], next: sub.next }
    }
  }
  return null
}

/** 位置 p の q 微分の記号 `d_q x`・`\mathrm d_q x`・`d_{1/2}x` */
function qDifferential(toks: Token[], p: number): { q: Token[]; v: Token; next: number } | null {
  let at = p
  if (toks[p] === 'd') at = p + 1
  else if (toks[p] === '\\mathrm' && toks.slice(p + 1, p + 4).join('') === '{d}') at = p + 4
  else return null
  if (toks[at] !== '_') return null
  const q = argument(toks, at + 1)
  if (!q || plain(q.arg).length === 0) return null
  const v = skip(toks, q.next)
  return /^[a-z]$/.test(toks[v] ?? '') ? { q: q.arg, v: toks[v], next: v + 1 } : null
}

/** 積分の終わりの後ろにあってよい字句（`\Delta t` の後ろに掛かる相手が続けば、差分かラプラシアン） */
const endsTerm = (t: Token | undefined) => t === undefined || CLOSE.has(t) || ['+', '-', '=', '<', '>', ',', '\\right', '\\le', '\\ge', '\\ne', '\\approx', '\\cdot', '&', '\\\\', '|'].includes(t)

/** いちばん内側の `\int` から順に、`d_qx`・`\Delta t` で終わる積分を命令にする。ふつうの dx で終わる積分は、そのまま */
function integrals(toks: Token[]): Token[] {
  for (let k = toks.length - 1; k >= 0; k--) {
    if (!INTEGRALS.has(toks[k])) continue
    let from = k + 1
    if (toks[from] === '\\limits') from++
    const range = scripts(toks, from)
    let depth = 0
    for (let p = range.next; p < toks.length; p++) {
      const t = toks[p]
      if (depth === 0) {
        const d = qDifferential(toks, p)
        if (d) {
          if (!range.sub || !range.sup) break
          toks = replaced(toks, k, d.next, [raw(` @qint(${d.v},`), ...d.q, raw(','), ...range.sub, raw(','), ...range.sup, raw(')(')], toks.slice(range.next, p))
          break
        }
        // ふつうの d + 文字
        if ((t === 'd' && /^(?:[a-zA-Z]|\\[a-z]+)$/.test(toks[skip(toks, p + 1)] ?? '')) || t === '\\differentialD' || (t === '\\mathrm' && toks.slice(p + 1, p + 4).join('') === '{d}')) break
        const v = toks[skip(toks, p + 1)]
        const after = skip(toks, p + 1) + 1
        if (t === '\\Delta' && /^[a-z]$/.test(v ?? '') && endsTerm(toks[skip(toks, after)])) {
          if (!range.sub) break
          const body = toks.slice(range.next, p)
          const head = range.sup
            ? [raw(` @tsint(${v},`), ...range.sub, raw(','), ...range.sup, raw(')(')]
            : [raw(` @tsint(${v},"`), ...range.sub.map((x) => (x === '\\{' ? raw('⟨') : x === '\\}' ? raw('⟩') : x)).filter((x) => x !== '\\left' && x !== '\\right'), raw('")(')]
          toks = replaced(toks, k, after, head, body)
          break
        }
      }
      if (t === '\\left' || t === '\\right') continue
      if (OPEN.has(t)) depth++
      else if (CLOSE.has(t)) {
        if (depth === 0) break
        depth--
      }
    }
  }
  return toks
}

function replaced(toks: Token[], from: number, to: number, head: Token[], body: Token[]): Token[] {
  return [...toks.slice(0, from), ...head, ...(plain(body).length ? body : ['1']), raw(') '), ...toks.slice(to)]
}

/** 字句の並びの、この機能の書き方を命令にする。当てはまるものが無ければ、同じ並びをそのまま返す */
export function discreteTokens(toks: Token[]): Token[] {
  if (!toks.some((t) => MARKS.test(t))) return toks
  toks = integrals(toks)
  let out: Token[] | null = null
  for (let k = 0; k < toks.length; ) {
    const t = toks[k]
    let hit: { out: Token[]; next: number } | null = null
    // 名前の途中（\operatorname{D…}）でない所の D・I
    if (t === '{' || ((t === 'D' || t === 'I') && toks[k - 1] !== '{')) hit = fractionalOperator(toks, k)
    else if (t === '\\Delta' || t === '\\nabla') hit = differenceOrder(toks, k)
    else if (t === '^') hit = factorialPower(toks, k)
    else if (FRACTIONS.has(t)) hit = fractionalQuotient(toks, k)
    if (!hit && (t === '[' || t === '\\lbrack' || t === '\\left' || /^\\[dt]?binom$/.test(t))) hit = qNumber(toks, k)
    if (hit) {
      out ??= toks.slice(0, k)
      out.push(...hit.out)
      k = hit.next
    } else {
      out?.push(t)
      k++
    }
  }
  return out ?? toks
}
