// 「∼ は同値関係」の一覧の a∼b の行。読む側は core/src/textbook/first_order

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
/** 下の行の a∼b（「∼ は同値関係」の一覧では、上の行だけを条件にする） */
export const laterRelation = (rows: readonly (string | null)[], k: number, at: number) =>
  k > at && rows[k] !== null && /^[a-z]∼[a-z]$/.test(tight(rows[k]!)) && rows.some((r) => r !== null && tight(r).startsWith('∼') && r.includes('同値関係'))
