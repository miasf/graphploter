// 点を名前と座標で並べた行 A(1,2), B(4,6) を、その点を使う行に渡す（読む側は core/src/textbook/written_points.rs）
//
// | 行 | 渡す行 |
// |---|---|
// | AB=5・{vec_AB}=(3,4)・AB⟂CD・M=((A+B)/(2)) | A(1,2), B(4,6) |
// | @exists(k) {vec_b} =k {vec_a} | {vec_a} ∥ {vec_b}・{vec_a} ⟂ {vec_b}（core/src/textbook/parallel_vectors.rs） |
//
// 名前を決める行 A=(1,2) と違い、A(1,2) は関数 A の値のこともあるので、A(x,y)=…・A=… の行があれば渡さない

import { perText } from '../perText.ts'

/** 点の並びの行なら、点の名前（2 つか 3 つの成分。成分に大文字は無い） */
export const pointNames = perText((source): readonly string[] | null => {
  const spelled = source.replace(/\s+/g, '')
  // 2 つ以上なら A=(1,2),B=(4,6) とも
  const s = spelled.includes('),') && /^(?:[^=]|=\()*$/.test(spelled) ? spelled.replace(/=\(/g, '(') : spelled
  if (!/^[A-Z]\(/.test(s) || !/^[A-Za-z0-9(){}+\-*/^.,_]+$/.test(s) || (spelled !== s && !s.includes('),'))) return null
  const names: string[] = []
  for (let k = 0; k < s.length; ) {
    if (!/[A-Z]/.test(s[k]) || s[k + 1] !== '(' || names.includes(s[k])) return null
    names.push(s[k])
    let depth = 0
    let commas = 0
    let j = k + 1
    for (; j < s.length; j++) {
      if (s[j] === '(') depth++
      else if (s[j] === ')' && --depth === 0) break
      else if (s[j] === ',' && depth === 1) commas++
      else if (/[A-Z]/.test(s[j]) || (s[j] === ',' && depth > 1)) return null
    }
    if (depth !== 0 || commas < 1 || commas > 2 || (j + 1 < s.length && s[j + 1] !== ',') || j + 2 === s.length) return null
    k = j + 2
  }
  return spelled !== s && names.length < 2 ? null : names
})

export const isPointRow = (source: string | null) => source !== null && !source.includes('\n') && pointNames(source) !== null

/** 行 `at` に渡す、点の行の番号 */
export function pointRowsFor(rows: readonly (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || isPointRow(own)) return []
  // 行列の文の A は、点の A とは別
  if (/@(?:det|tr|rank)|\^\((?:T|\+|-1)\)|\[[^\]]*,/.test(own.replace(/\s+/g, ''))) return []
  // {vec_a}={vec_AB} と決めた {vec_a} を使う行も
  const by = rows.flatMap((r) => {
    const m = r === null ? null : /^\s*(\{vec_[a-z]\}|[a-z])\s*=(.+)$/.exec(r)
    return m !== null && own.includes(m[1]) ? [m[2]] : []
  })
  if (![own, ...by].some((t) => /[A-Z]/.test(t))) return []
  const free = (n: string) => !values.has(n) && !rows.some((r) => r !== null && pointNames(r) === null && new RegExp(String.raw`^\s*${n}\s*(?:=|:|\([^()]*\)\s*[=:]|_)`).test(r))
  return rows.flatMap((r, k) => (k !== at && r !== null && !r.includes('\n') && (pointNames(r)?.every(free) ?? false) ? [k] : []))
}

const arrows = (s: string) => s.match(/\{vec_[a-z]\}/g) ?? []
/** 2 つのベクトルの平行・垂直だけの行（上の行にあれば、∃k の文の条件） */
export const isParallelRow = perText((source): boolean => /^\{vec_[a-z]\}[∥⟂]\{vec_[a-z]\}$/.test(source.replace(/\s+/g, '')))

/** ∃k の文に渡す、同じ 2 つのベクトルの平行の行 */
export function parallelRowsFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null || !own.includes('@exists') || arrows(own).length === 0) return []
  const mine = new Set(arrows(own))
  return rows.slice(0, at).flatMap((r, k) => (r !== null && isParallelRow(r) && arrows(r).every((v) => mine.has(v)) ? [k] : []))
}
