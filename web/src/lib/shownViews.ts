// 式ごとの「表示しているもの」の保存と復元（#180）。
// - 積分記号の下に直接書いた範囲（∬_{\{(x,y) | …\}}）の「範囲を表示」: 描く行の名前は `#式の id:番号` だが、式の id は
//   開き直すと振り直すので、式（保存の並び）と、式の中で何番目の直書きの範囲か（番号）で残す
// - 数列の行の「項の表」を開いているか

/** 直書きの範囲を描く行の名前（式の id と、式の中で何番目の直書きの範囲か） */
export const inlineKey = (id: number, k: number) => `#${id}:${k}`

/** 描いている範囲の行の名前 shown のうち、式 id の直書きの範囲の番号（小さい順。無ければ undefined: 保存しない） */
export function shownInlineIndices(id: number, shown: readonly string[]): number[] | undefined {
  const prefix = `#${id}:`
  const ks = shown.flatMap((name) => (name.startsWith(prefix) && /^\d+$/.test(name.slice(prefix.length)) ? [Number(name.slice(prefix.length))] : []))
  return ks.length > 0 ? [...new Set(ks)].sort((a, b) => a - b) : undefined
}

/**
 * 保存した直書きの範囲の番号のうち、今の式の直書きの範囲の数 count に収まるものだけ（古い保存データ・壊れた共有リンクでは空）
 */
export function restoredInlineIndices(saved: unknown, count: number): number[] {
  if (!Array.isArray(saved)) return []
  return [...new Set(saved.filter((k): k is number => Number.isInteger(k) && k >= 0 && k < count))]
}

/** 保存した「項の表を開いている」（true だけを開く。無い古い保存データ・変な値は閉じる） */
export const restoredSequenceTable = (saved: unknown): true | undefined => (saved === true ? true : undefined)
