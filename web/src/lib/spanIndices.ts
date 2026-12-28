// 番号つきの媒介変数 u_1, u_2 の範囲の行（0 ≤ u₁ ≤ 1・(u₁,u₂) ∈ [−1,1]²・u ∈ [−1,1]²）を、1 文字の名前の読み（spanRows.ts）に通すための置き換え。
// 一覧のどこにも無い 1 文字に置き換えて読み、説明の文と覚えだけを元の名前に戻す。t_1, t_2 は計算エンジンの媒介変数なので、そのまま

import type { SpanBound, SpanRows, SpanSource } from './spanRows.ts'

/** 番号を付けて媒介変数にできる文字（座標 x, y, z, w と e, i, d、もう読める t は除く）。前に文字が付いた ku_1 は積、\nu_1 のような命令の中は除く */
const INDEXED = /(?<!\\[A-Za-z]*)([abcf-hj-su-v])\s*_\s*(?:\{\s*(\d+)\s*\}|(\d))/g
/** u ∈ [−1,1]²・u ∈ [0,1] × [0,π] */
const VECTOR = /^\s*([abcf-hj-su-v])\s*\\in(?![A-Za-z])([\s\S]*)$/
const SPARE = 'ABCDEFGHIJKLMNOPQRSUVWabcfghjklmnopqrs'
const DIGITS = '₀₁₂₃₄₅₆₇₈₉'

/** 直積の因子の数（[−1,1]^{3} は 3）。読めなければ 0 */
function factors(set: string): number {
  let count = 0
  for (const f of set.split('\\times')) {
    const m = /^\s*(?:\\left)?\s*[[(\]][\s\S]*[\])[]\s*(?:\^\s*(?:\{\s*(\d)\s*\}|(\d)))?\s*$/.exec(f)
    if (!m || !f.includes(',')) return 0
    count += Number(m[1] ?? m[2] ?? 1)
  }
  return count
}

/** 番号つきの名前を 1 文字にした一覧と、結果を元の名前に戻す手。番号つきの名前が無い・空いた文字が足りないなら null */
export function withoutIndices(rows: readonly SpanSource[], taken: (name: string) => boolean): { rows: SpanSource[]; back: (out: SpanRows) => SpanRows } | null {
  const texts = rows.flatMap((r) => [r.latex ?? '', ...Object.values(r.bound ?? {}).map((b) => (typeof b === 'string' ? b : b.text))])
  // 範囲の行に出る文字だけ（f_1(u) = … のような定義の名前は、そのまま）
  const bases = new Set<string>()
  for (const t of texts) {
    if (t.includes('=') || !/[<>]|\\(?:le|ge|lt|gt|leq|geq|leqslant|geqslant|in)(?![A-Za-z])/.test(t)) continue
    const v = VECTOR.exec(t)
    if (v && factors(v[2]) > 1) bases.add(v[1])
    else for (const m of t.matchAll(INDEXED)) bases.add(m[1])
  }
  if (bases.size === 0) return null
  const names = new Set<string>()
  for (const t of texts) for (const m of t.matchAll(INDEXED)) if (bases.has(m[1]) && !taken(`${m[1]}${m[2] ?? m[3]}`) && !taken(`${m[1]}_${m[2] ?? m[3]}`)) names.add(`${m[1]}_${m[2] ?? m[3]}`)
  if (names.size === 0) return null
  const all = texts.join(' ').replace(/\\[A-Za-z]+/g, ' ')
  const open = [...SPARE].filter((c) => !taken(c) && !all.includes(c))
  if (open.length < names.size) return null
  const letter = new Map([...names].map((n, k) => [n, open[k]]))
  const plain = (latex: string) => {
    // ベクトルの箱は、成分の組の箱（成分を使う行があるときだけ）
    const v = VECTOR.exec(latex)
    const n = v ? factors(v[2]) : 0
    const parts = v && n > 1 ? Array.from({ length: n }, (_, k) => `${v[1]}_{${k + 1}}`) : []
    const wide = parts.length > 0 && parts.every((p) => names.has(p.replace(/[{}]/g, ''))) ? `(${parts.join(',')})\\in${v![2]}` : latex
    return wide.replace(INDEXED, (whole, c: string, a?: string, b?: string) => {
      const to = letter.get(`${c}_${a ?? b}`)
      return to ? ` ${to} ` : whole
    })
  }
  const swap = (bound: SpanBound | undefined, name: (n: string) => string, text: (t: string, row?: number) => string): SpanBound | undefined =>
    bound && Object.fromEntries(Object.entries(bound).map(([n, b]) => [name(n), typeof b === 'string' ? text(b) : { ...b, text: text(b.text, b.row) }]))
  const written = new Map(rows.map((r) => [r.id, r.latex ?? '']))
  const texts2 = new Map(texts.map((t) => [plain(t), t]))
  const old = new Map([...letter].map(([n, c]) => [c, n]))
  const say = (t: string) => t.replace(/(?<![A-Za-z\\])[A-Za-z](?![A-Za-z])/g, (c) => old.get(c)?.replace(/_(\d+)$/, (_, d: string) => [...d].map((x) => DIGITS[Number(x)]).join('')) ?? c)
  return {
    rows: rows.map((r) => ({ ...r, latex: r.latex === null ? null : plain(r.latex), ...(r.bound ? { bound: swap(r.bound, (n) => letter.get(n) ?? n, plain) } : {}) })),
    back: (out) => ({
      uses: new Map([...out.uses].map(([id, u]) => [id, { ...u, told: say(u.told) }])),
      rows: new Map([...out.rows].map(([id, r]) => [id, { ...(r.info !== undefined ? { info: say(r.info) } : {}), ...(r.error !== undefined ? { error: say(r.error) } : {}) }])),
      bound: new Map([...out.bound].map(([id, b]) => [id, swap(b, (n) => old.get(n) ?? n, (t, row) => (row !== undefined ? (written.get(row) ?? t) : (texts2.get(t) ?? t)))!])),
      lost: new Map([...out.lost].map(([id, t]) => [id, say(t)])),
    }),
  }
}
