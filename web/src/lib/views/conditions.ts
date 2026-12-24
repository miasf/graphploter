// 同値な条件の表（文書 37 の LN8）: 計算エンジンの答え（core/src/views/conditions.rs の answer）の形と、見せるための言葉。
// 部品は ConditionsPanel.svelte

/** 条件の答え: 成り立つ・成り立たない・決められない・この大きさの行列には無い言葉 */
export type Truth = 'yes' | 'no' | 'unsure' | 'absent'

export interface Condition {
  key: string
  what: string
  truth: Truth
  /** 根拠（どの数・どのベクトルから言えるか） */
  why: string
}

export interface Conditions {
  label: string
  rows: number
  cols: number
  /** 可逆と同値な 8 つ（別々に計算したもの） */
  lines: Condition[]
  /** 整数の行列の 3 つ */
  whole: Condition[]
  /** 8 つがそろうわけ・分かれるわけ */
  apart: string
}

/** 印（色だけに頼らない）と、読み上げの言葉 */
export const MARKS: Record<Truth, { mark: string; ja: string }> = {
  yes: { mark: '✓', ja: '成り立つ' },
  no: { mark: '✗', ja: '成り立たない' },
  unsure: { mark: '?', ja: '決められない' },
  absent: { mark: '—', ja: 'この行列には無い言葉' },
}

/** 前の答えから変わった条件の鍵（同時に切り替わったことを見せる） */
export function switched(before: Conditions | null, now: Conditions): string[] {
  if (!before || before.rows !== now.rows || before.cols !== now.cols) return []
  return [...now.lines, ...now.whole].filter((l) => [...before.lines, ...before.whole].find((b) => b.key === l.key)?.truth !== l.truth).map((l) => l.key)
}

/** 数のまとめ「8 つ中 5 つが成り立つ」 */
export function counted(c: Conditions): string {
  const asked = c.lines.filter((l) => l.truth !== 'absent')
  const yes = asked.filter((l) => l.truth === 'yes').length
  return `${asked.length} つ中 ${yes} つが成り立つ`
}
