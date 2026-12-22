// 点の並び P = [(0,1),(1,2),…] の入れ方（文書 25 の FV2）。中身は FV2 が書く。呼ぶ所（数式欄への貼り付け・⚙「点を足す」）は FV0b がつなぐ。

/** 貼った文が 2〜3 列の数の表（タブ・カンマ・空白の区切り、全角の数字）なら、点の並びの LaTeX。表でなければ null（ふつうの貼り付け） */
export function pointsFromTable(_text: string): string | null {
  return null
}

/** 行の LaTeX の、点の並びの終わりに点を足したもの。点の並びの行でなければ null */
export function withPoint(_latex: string, _at: readonly number[]): string | null {
  return null
}
