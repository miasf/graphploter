// 上の行の条件にしない下の行: 「∼ は同値関係」の一覧の a∼b・a,b∈G の一覧の a=b。a∼b を読む側は core/src/textbook/first_order

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const elements = perText((s): ReadonlySet<string> => new Set(/^([a-z](?:,[a-z])*)∈[^=<>⇒⇔∧∨]+$/.exec(tight(s))?.[1].split(',') ?? []))
/**
 * 下の行の a∼b（「∼ は同値関係」の一覧では、上の行だけを条件にする）と、元に宣言した 2 つの文字の a=b（a を決める行でなく、確かめる文。
 * a を b と読んで、上の行 a²=b² を「真」としていた）
 */
export const laterRelation = (rows: readonly (string | null)[], k: number, at: number) => {
  const m = k > at && rows[k] !== null ? /^([a-z])([∼=])([a-z])$/.exec(tight(rows[k]!)) : null
  if (m === null) return false
  if (m[2] === '∼') return rows.some((r) => r !== null && tight(r).startsWith('∼') && r.includes('同値関係'))
  return rows.some((r) => r !== null && elements(r).has(m[1])) && rows.some((r) => r !== null && elements(r).has(m[3]))
}
