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
  // 集合の定義の印の括弧 (⦃1,5⦄) は、等式の左には付けない
  return `${/^\(\s*⦃/.test(m[2]) ? unwrapped(m[2]) : m[2]}=${m[1]}`
}

/** 外側の丸括弧 1 組 `(⦃1,5⦄)` を外す（定義の行の、集合と読む印） */
function unwrapped(text: string): string {
  const t = text.trim()
  if (!t.startsWith('(') || !t.endsWith(')')) return t
  let depth = 0
  for (let i = 0; i < t.length; i++) {
    if ('([{⦃⟦'.includes(t[i])) depth++
    else if (')]}⦄⟧'.includes(t[i]) && --depth === 0 && i < t.length - 1) return t
  }
  return t.slice(1, -1).trim()
}

/**
 * 集合・行列の名前を、上の行がもう決めている行 `U=⦃1,5⦄` を、真偽を言う等式 `⦃1,5⦄=U` に（文書 42 の ST10）。当てはまらなければ null:
 * 右辺が名前を自分で使う行・集合でも行列でもない右辺・前に保存した行（`fresh` でない）の条件で書いた集合（その集合の図のまま）
 */
export function restatedDefinition(source: string, name: string, fresh: boolean): string | null {
  const m = /^\s*([^\s=<>!()]+)\s*=([\s\S]+)$/.exec(source)
  if (!m || m[1] !== name && m[1] !== `{${name}}`) return null
  const right = unwrapped(m[2])
  let depth = 0
  let outside = ''
  for (const c of right) {
    if (')]}⦄⟧'.includes(c)) depth--
    if (depth === 0) outside += c
    if ('([{⦃⟦'.includes(c)) depth++
  }
  // 点・ベクトルの 2 行目 M=(3,6)（上の行に M=(A+B)/2）
  if (/^\s*\((?:[^()⦃⟦∣:<>≤≥=]|\([^()]*\))*,(?:[^()⦃⟦∣:<>≤≥=]|\([^()]*\))*\)\s*$/.test(m[2]) && !/[a-zA-Z]/.test(m[2].replace(/sqrt|surd|pi|sin|cos|tan|log|ln|exp/g, ''))) return `${m[2].trim()}=${m[1]}`
  if (/[=<>≤≥≠∈∉⊆⊂⊇⊃⇒⇔∧∨¬∼≈,:]/.test(outside)) return null
  const names = right.replace(/@\w+/g, ' ').match(/\{\w+\}|[A-Za-z]_?\d*/g) ?? []
  if (names.some((n) => n.replace(/[{}_]/g, '') === name.replace(/[{}_]/g, ''))) return null
  const matrix = /^⟦[^⟦⟧]*⟧$/.test(right)
  const set = /[⦃∅]/.test(outside) && (fresh || !right.includes('∣'))
  // 直交補空間 B=A^⊥（前は読めなかった行）
  const perp = /^(?:[A-Za-z]|\{\w+\})_?\d*\s*\^\(⟂\)$/.test(right)
  return matrix || set || perp ? `${right}=${m[1]}` : null
}

/** 打っている途中で文にできない行 `U=\{1,` の、決めようとしている名前（下の行の `U=…` が、その間だけ定義に替わらないように） */
export function headName(latex: string): string | null {
  return /^\s*([A-Z])\s*=/.exec(latex)?.[1] ?? null
}

/** 左辺が known のどれかの名前 1 つだけの行 I=1/6 の、その名前 */
export function leftName(source: string | null, known: ReadonlyMap<string, unknown>): string | undefined {
  const name = /^\s*([^\s=<>!()]+)\s*=/.exec(source ?? '')?.[1]
  if (name === undefined || known.has(name)) return name
  // ギリシャ文字・番号つきの名前は、計算エンジンの式では `{Gamma}`・`b_2`、スライダーの名前では Gamma・b2
  const plain = name.replace(/^\{(\w+)\}$/, '$1').replace(/^([A-Za-z])_(\d+)$/, '$1$2')
  return known.has(plain) ? plain : undefined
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
