// 数列の項の行 a_5 = 31（スライダー）と、その数列の式の行 a_{n+1} = 2a_n の結び付き。
// 合うかどうかの文は計算エンジンが作る（core/src/expand.rs の note_fixed_term）。ここは、いつ計算し直すかだけ

/** 項の名前 a5 の数列の名前 a（番号が無ければ空） */
export const termOf = (param: string): string => /^(\{?[A-Za-z]\w*?\}?)(?:_neg|_)?\d+$/.exec(param)?.[1] ?? ''

/** 数列の式の行（番号に文字の入った左辺）: 名前 → 行の文をつないだもの */
export function sequenceRules(rows: (string | null)[]): Record<string, string> {
  const out: Record<string, string> = {}
  for (const row of rows) {
    const name = /^\s*(\{\w+\}|[A-Za-z])\s*_\s*(?:\([^()=]*[A-Za-z][^()=]*\)|[a-z])\s*=/.exec(row ?? '')?.[1]
    if (name) out[name] = `${out[name] ?? ''}${row}\n`
  }
  return out
}
