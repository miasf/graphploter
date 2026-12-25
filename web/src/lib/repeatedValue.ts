// 値の名前を 2 回目に書いた行 I = 1/6（上の行に I = ∫…。文書 42 の ST10）の読み。
// 計算エンジンは「名前 = 式」を定義と読むので、左右を入れかえた等式にして渡し、真か偽かを答えてもらう

/** 右辺が数だけの行 a = 3（スライダーの行）か */
export function isPlainNumberRow(latex: string): boolean {
  return /^[^=]*=\s*[-+]?\s*(?:\d+(?:\.\d*)?|\.\d+)\s*$/.test(latex)
}

/** 「名前=式」を「式=名前」にする。= が 1 つでない行・条件の付いた行はそのまま */
export function asEquality(source: string): string {
  const m = /^\s*([^=<>!]+?)\s*=\s*([^=<>]+?)\s*$/.exec(source)
  if (!m || topLevelComma(m[2])) return source
  return `${m[2]}=${m[1]}`
}

/** 左辺が known のどれかの名前 1 つだけの行 I=1/6 の、その名前 */
export function leftName(source: string | null, known: ReadonlyMap<string, unknown>): string | undefined {
  const name = /^\s*([^\s=<>!()]+)\s*=/.exec(source ?? '')?.[1]
  return name !== undefined && known.has(name) ? name : undefined
}

function topLevelComma(s: string): boolean {
  let depth = 0
  for (const c of s) {
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    else if (c === ',' && depth === 0) return true
  }
  return false
}
