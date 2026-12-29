/**
 * 有限集合の表で決めた集合関数の行 `nu(∅)=0, nu(⦃1⦄)=0.3, …`（文書 41 の CG8。core/src/views/measure/capacity.rs の table）: 行ごとの名前。
 * 1 行に並べても、何行に分けてもよいので、同じ名前の行が並んでよい（性質の行と同じ扱い）。式の行 ν(A) = … があれば、その値を確かめる文なので null
 */

const NAME = String.raw`(?:[A-Za-z]|mu|nu|theta|phi|rho|sigma|tau|psi|\{\w+\})(?:_\d+)?`
const ENTRY = new RegExp(String.raw`^\s*(${NAME})\s*\(\s*(∅|⦃[^⦃⦄∣∪∩∖△]*⦄)\s*\)\s*=\s*([^=<>≤≥≠∈⦃]+)$`)

/** `{alpha}` → `alpha`、`nu_1` → `nu1`（計算エンジンの名前と同じ形） */
const plain = (name: string) => name.replace(/[{}]/g, '').replace(/_(?=\d)/, '')

/** 括弧の外のカンマで分ける */
function parts(text: string): string[] {
  const out: string[] = []
  let depth = 0
  let from = 0
  for (let k = 0; k < text.length; k++) {
    const c = text[k]
    if ('([⦃⟦'.includes(c)) depth++
    else if (')]⦄⟧'.includes(c)) depth--
    else if (c === ',' && depth === 0) {
      out.push(text.slice(from, k))
      from = k + 1
    }
  }
  return [...out, text.slice(from)]
}

/** 行の表の組（[集合の文, 値の文] の並び）と名前。ほかの形が混じれば null */
function entries(text: string): { name: string; list: [string, string][] } | null {
  if (!text.includes('⦃') && !text.includes('∅')) return null
  const found = parts(text).map((p) => ENTRY.exec(p))
  if (found.some((m) => m === null)) return null
  const names = new Set(found.map((m) => plain(m![1])))
  return names.size === 1 ? { name: [...names][0], list: found.map((m) => [m![2], m![3].trim()]) } : null
}

/** `taken` は、スライダーなどが決めた名前 */
export function setTableNames(sources: readonly (string | null)[], taken: ReadonlySet<string>): (string | null)[] {
  const rows = sources.map((s) => (s === null ? null : entries(s)))
  if (!rows.some((r) => r !== null)) return sources.map(() => null)
  // 式・測度の行 `nu(A)=…`・`nu=…`・`d nu=…` で決めた名前
  const own = new Set<string>()
  sources.forEach((s, k) => {
    const m = s !== null && rows[k] === null ? new RegExp(String.raw`^\s*(?:d\s+)?(${NAME})\s*(?:\([^⦃∅∪=]*\)\s*)?=`).exec(s) : null
    if (m) own.add(plain(m[1]))
  })
  const all = new Map<string, [string, string][]>()
  for (const r of rows) if (r) all.set(r.name, [...(all.get(r.name) ?? []), ...r.list])
  // 1 つだけの μ({1}) = 0 や、すべて 0 の行は、長さで測った文
  const table = (name: string) => {
    const list = all.get(name) ?? []
    return !own.has(name) && !taken.has(name) && list.length >= 2 && list.some(([set, value]) => set !== '∅' && Number(value) !== 0)
  }
  return rows.map((r) => (r && table(r.name) ? r.name : null))
}
