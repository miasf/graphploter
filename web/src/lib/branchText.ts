/**
 * 逆関数の枝の文（文書 13 docs/plan-relations.md の MP1）。
 * 計算エンジンは数だけ返す（MeshResult.inverse_branches）。文は画面側で組み立てる（multiplicityText.ts と同じ形）。
 *
 * 並び: [状態, 範囲の下, 上, 行の種類, 区間の数 n, (下の端, 上の端, 向き, 端の印) × n]。
 * 状態 1 求めた・2 区間が多すぎる・3 求められない。行の種類 0 関数の定義の行（区間は x）・1 y = f⁻¹(x) の行（区間は y）。
 * 範囲は画面の横（定義の行）か縦（逆関数の行）で、区間はその中の部分。
 * 端の印はビット 0 下の端を含まない・1 上の端を含まない（極・定義域の外との境）。ビット 2・3 は範囲の端（画面で切った端）、
 * ビット 4 は線の明暗（0 式の色・1 暗い色。区間は計算する範囲で番号を付けるので、画面の中の区間の明暗は 0 から始まるとは限らない）
 */

/** 区間の数の上限（core の relation::branches::MAX_MONOTONE） */
export const MAX_MONOTONE = 12

/** π の分数（分母 1・2・3・4・6）に近ければ「3π/2」、ほかは有効 6 桁（負号は −）。幅 span の 1e−9 より小さければ 0 */
export function branchNum(v: number, span = 1): string {
  if (!Number.isFinite(v)) return v > 0 ? '∞' : '−∞'
  if (Math.abs(v) < 1e-9 * Math.max(1, span)) return '0'
  for (const q of [1, 2, 3, 4, 6]) {
    const p = Math.round((v * q) / Math.PI)
    if (p === 0 || Math.abs(v - (p * Math.PI) / q) > 1e-9 * Math.max(1, Math.abs(v))) continue
    const g = gcd(Math.abs(p), q)
    const [a, b] = [p / g, q / g]
    const num = a === 1 ? 'π' : a === -1 ? '−π' : `${String(a).replace('-', '−')}π`
    return b === 1 ? num : `${num}/${b}`
  }
  return Number(v.toPrecision(6)).toString().replace('-', '−')
}

function gcd(a: number, b: number): number {
  return b === 0 ? a : gcd(b, a % b)
}

const DIR = new Map([
  [1, '増える'],
  [-1, '減る'],
  [0, '一定'],
])

/** 情報の行（区間ごとの文に、明暗（0 式の色・1 暗い色。印のビット 4）を添える）。並びが無ければ null */
export function branchText(r: ArrayLike<number> | undefined): { head: string; items: { text: string; shade: 0 | 1 }[]; tail: string } | null {
  if (!r || r.length < 5) return null
  const [state, lo, hi, kind, n] = Array.from(r).slice(0, 5)
  const span = hi - lo
  const range = `[${branchNum(lo, span)}, ${branchNum(hi, span)}]`
  const where = kind === 1 ? `画面の y の範囲 ${range} の中` : `画面の x の範囲 ${range} の中`
  if (state === 2) return { head: `区間が多すぎます（範囲を狭めてください。単調な区間が ${MAX_MONOTONE} を超えます）`, items: [], tail: `（${where}）` }
  if (state !== 1 || r.length < 5 + 4 * n) return { head: '単調な区間を求められません（値がありません）', items: [], tail: `（${where}）` }
  const items: { text: string; shade: 0 | 1 }[] = []
  for (let k = 0; k < n; k++) {
    const [a, b, dir, flags] = Array.from(r).slice(5 + 4 * k, 9 + 4 * k)
    const text = `${flags & 1 ? '(' : '['}${branchNum(a, span)}, ${branchNum(b, span)}${flags & 2 ? ')' : ']'} ${DIR.get(dir) ?? '一定'}`
    items.push({ text, shade: flags & 16 ? 1 : 0 })
  }
  const head = kind === 1 ? `逆関数の枝 ${n} 本（y の区間と f の増減）:` : `単調な区間 ${n} 個:`
  return { head, items, tail: `（${where}）` }
}
