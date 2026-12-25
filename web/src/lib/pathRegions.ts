/**
 * 積分の経路の、教科書の書き方を、いつもの書き方にそろえる（字句の並びを書き換えるだけ）。
 * - `d\vec r`・`\mathbf F`（波括弧の無い 1 文字）→ `d\vec{r}`・`\mathbf{F}`
 * - `F\cdot d\vec{\ell}`・`F\cdot(dx,dy)` → `F\cdot d\mathbf{r}`、`F\cdot d\vec{A}` → `F\cdot d\mathbf{S}`
 * - `\oint_{\partial D(a,r)}f\,dz`・`\oint_{\partial D_r(a)}`・`\oint_{C(a,r)}`・`\oint_{\partial\mathbb D}` → `\oint_{|z-a|=r}`
 * - `\int_{\gamma,\,0\le t\le1}` → `\int_{\{\gamma(t)\mid0\le t\le1\}}`（定義に書いた範囲より、ここの範囲）
 * - `\int_{\gamma_1+\gamma_2}f\,dz` → 経路ごとの和
 */
type Token = string

export type PathHelpers = {
  /** 積分の中身の終わりと、d の後の文字 */
  span: (toks: Token[], start: number) => { end: number; vars: string[]; vector: boolean; next: number; arc?: boolean }
  /** 範囲の名前（γ・C_1）か */
  name: (toks: Token[]) => string | null
  spaces: Set<string>
  /** 同じ深さの区切りで分ける */
  split: (toks: Token[], at: (t: Token) => boolean) => Token[][]
}

const WRAPS = new Set(['\\vec', '\\mathbf', '\\boldsymbol', '\\overrightarrow'])
const SINGLE = new Set(['\\int', '\\oint', '\\intop', '\\smallint'])
const COMPLEX = /^(?:[zwuvs]|\\zeta|\\xi)$/

/** `\vec r` → `\vec{r}`（`\vec` の後が文字 1 つのとき） */
export function bracedLetters(toks: Token[]): Token[] {
  if (!toks.some((t, k) => WRAPS.has(t) && /^(?:[A-Za-z]|\\ell|\\sigma|\\omega|\\alpha|\\beta|\\nabla)$/.test(toks[k + 1] ?? ''))) return toks
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    out.push(toks[k])
    if (WRAPS.has(toks[k]) && /^(?:[A-Za-z]|\\ell|\\sigma|\\omega|\\alpha|\\beta|\\nabla)$/.test(toks[k + 1] ?? '')) out.push('{', toks[++k], '}')
  }
  return out
}

/** ベクトルの線の要素・面の要素の、ほかの書き方 */
function vectorElements(toks: Token[], spaces: Set<string>): Token[] {
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (t === 'd' && WRAPS.has(toks[k + 1]) && toks[k + 2] === '{' && toks[k + 4] === '}') {
      const to = ['\\ell', 'l', 's'].includes(toks[k + 3]) ? 'r' : ['A', 'a', '\\sigma'].includes(toks[k + 3]) ? 'S' : null
      if (to !== null) {
        out.push('d', '\\mathbf', '{', to, '}')
        k += 4
        continue
      }
    }
    if (t === '\\cdot') {
      const rest: { t: Token; next: number }[] = []
      for (let j = k + 1; j < toks.length && rest.length < 9; j++) if (!spaces.has(toks[j]) && toks[j] !== '\\left' && toks[j] !== '\\right') rest.push({ t: toks[j], next: j + 1 })
      const text = rest.map((r) => r.t).join('')
      const len = text.startsWith('(dx,dy,dz)') ? 0 : text.startsWith('(dx,dy)') ? 7 : -1
      if (len === 7 || (len === 0 && rest.length === 9)) {
        let next = rest[(len || 9) - 1].next
        // 3 つの組は、閉じ括弧が 10 個目
        if (len === 0) while (toks[next - 1] !== ')') next++
        out.push('\\cdot', 'd', '\\mathbf', '{', 'r', '}')
        k = next - 1
        continue
      }
    }
    out.push(t)
  }
  return out
}

const clean = (toks: Token[], spaces: Set<string>) => toks.filter((t) => t !== '\\left' && t !== '\\right' && t !== ' ' && !spaces.has(t))

/** 円の名前 `\partial D(a,r)`・`\partial D_r(a)`・`C(a;r)`・`C_r(a)`・`\partial\mathbb{D}` の中心と半径 */
function circleOf(sub: Token[], h: PathHelpers): { center: Token[]; radius: Token[] } | null {
  let t = clean(sub, h.spaces)
  const edge = t[0] === '\\partial'
  if (edge) t = t.slice(1)
  if (edge && ['\\mathbb{D}', '\\mathbbD'].includes(t.join(''))) return { center: ['0'], radius: ['1'] }
  if (!(edge ? /^(?:[DBUK]|\\Delta)$/ : /^C$/).test(t[0] ?? '')) return null
  let k = 1
  let radius: Token[] | null = null
  if (t[1] === '_') {
    const end = t[2] === '{' ? t.indexOf('}', 2) : 2
    if (end < 0) return null
    radius = t[2] === '{' ? t.slice(3, end) : [t[2]]
    k = end + 1
  }
  if (t[k] !== '(' || t.at(-1) !== ')') return null
  const parts = h.split(t.slice(k + 1, -1), (x) => x === ',' || x === ';')
  if (parts.some((p) => p.length === 0) || parts.length !== (radius === null ? 2 : 1)) return null
  return { center: parts[0], radius: radius ?? parts[1] }
}

/** 1 つの積分の範囲を読み替えた、いくつかの範囲（和）。替えなければ null */
function rewrite(sub: Token[], v: { vars: string[]; vector: boolean; arc?: boolean }, h: PathHelpers): { sign: string; sub: Token[] }[] | null {
  const letter = v.vars.length === 1 && !v.vector ? v.vars[0] : ''
  const complex = COMPLEX.test(letter) && (letter !== 's' || v.arc === true)
  const circle = circleOf(sub, h)
  if (circle !== null) {
    if (complex) return [{ sign: '+', sub: circle.center.join('') === '0' ? ['|', letter, '|', '=', ...circle.radius] : ['|', letter, '-', '(', ...circle.center, ')', '|', '=', ...circle.radius] }]
    const at = circle.center.join('') === '0' || circle.center.join('') === 'O' ? [['0'], ['0']] : circle.center[0] === '(' && circle.center.at(-1) === ')' ? h.split(circle.center.slice(1, -1), (t) => t === ',') : []
    if (at.length !== 2) return null
    const side = (c: string, a: Token[]) => (a.join('') === '0' ? [c, '^', '2'] : ['(', c, '-', '(', ...a, ')', ')', '^', '2'])
    return [{ sign: '+', sub: [...side('x', at[0]), '+', ...side('y', at[1]), '=', '(', ...circle.radius, ')', '^', '2'] }]
  }
  const own = clean(sub, h.spaces)
  const parts = h.split(own, (t) => t === ',')
  // γ, 0 ≤ t ≤ 1
  if (parts.length === 2 && h.name(parts[0]) !== null) {
    const steps = h.split(parts[1], (t) => ['\\le', '\\leq', '\\leqq', '\\leqslant', '<', '\\lt'].includes(t))
    const t = steps.length === 3 && steps[1].length === 1 ? steps[1][0] : ''
    if (/^(?:[a-z]|\\theta|\\varphi|\\phi|\\tau)$/.test(t)) return [{ sign: '+', sub: ['\\{', ...parts[0], '(', t, ')', '\\mid', ...parts[1], '\\}'] }]
  }
  // γ₁ + γ₂ − γ₃（複素の積分。実の線積分は、計算エンジンが鎖として読む）
  if (complex && parts.length === 1 && own.some((t) => t === '+' || t === '-')) {
    const out: { sign: string; sub: Token[] }[] = []
    let from = 0
    let sign = '+'
    let depth = 0
    for (let k = 0; k <= own.length; k++) {
      const t = own[k]
      if (t === '{' || t === '(') depth++
      else if (t === '}' || t === ')') depth--
      if (k < own.length && (depth !== 0 || (t !== '+' && t !== '-'))) continue
      if (k > 0) {
        const piece = own.slice(from, k)
        if (h.name(piece) === null) return null
        out.push({ sign, sub: piece })
      }
      sign = t
      from = k + 1
    }
    return out.length > 1 ? out : null
  }
  return null
}

/** 積分の経路の書き方をそろえた字句の並び（内側の積分から） */
export function pathRegions(source: Token[], h: PathHelpers): Token[] {
  if (!source.some((t) => SINGLE.has(t) || t === '\\iint' || t === '\\oiint')) return source
  let toks = vectorElements(source, h.spaces)
  for (let i = toks.length - 1; i >= 0; i--) {
    if (!SINGLE.has(toks[i])) continue
    let k = i + 1
    while (toks[k] === '\\limits' || toks[k] === '\\nolimits') k++
    if (toks[k] !== '_' || toks[k + 1] !== '{') continue
    let j = k + 2
    for (let depth = 1; j < toks.length && depth > 0; j++) depth += toks[j] === '{' ? 1 : toks[j] === '}' ? -1 : 0
    if (toks[j] === '^') continue
    const sub = toks.slice(k + 2, j - 1)
    let span
    try {
      span = h.span(toks, j)
    } catch {
      continue
    }
    const pieces = rewrite(sub, span, h)
    if (pieces === null) continue
    const rest = toks.slice(j, span.next)
    const each = pieces.map((p) => [...toks.slice(i, k), '_', '{', ...p.sub, '}', ...rest])
    const text = pieces.length === 1 ? each[0] : ['\\left', '(', ...pieces.flatMap((p, n) => [...(n === 0 && p.sign === '+' ? [] : [p.sign]), ...each[n]]), '\\right', ')']
    toks = [...toks.slice(0, i), ...text, ...toks.slice(span.next)]
  }
  return toks
}
