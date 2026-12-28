// 宣言した 2 つの複素数の、対数・偏角の組の行 (ln|z|, ln|w|)・(arg z, arg w) に、ほかの行の等式 f(z,w)=0 を渡す（core/src/views/amoebas.rs）。
//
//   - 組の行は、どの等式の像かを自分では書かない（教科書の「曲線 f(z,w)=0 の上で」）。同じまとまりの等式の行を `@under 等式` で渡す。
//     自分のまとまりに等式が無ければ、宣言のまとまりの等式
//   - どれが等式で、どれが定義 f(z,w)=1+z+w かは、計算エンジンが決める。ここでは文の形だけを見る

const squeeze = (text: string) => text.replace(/\s/g, '')

/** 対数か偏角の組の行（後ろに「=(a,b)」「, 条件」があってもよい）か */
export function logPair(text: string | null): boolean {
  if (text === null) return false
  const t = squeeze(text)
  if (!t.startsWith('(') || /[⦃⦄∈∣↦]/.test(t)) return false
  let depth = 0
  const end = [...t].findIndex((c) => (depth += '([{'.includes(c) ? 1 : ')]}'.includes(c) ? -1 : 0) === 0)
  const [head, rest] = [t.slice(1, end), t.slice(end + 1)]
  if (rest !== '' && !/^[=,]/.test(rest)) return false
  const of = (word: RegExp) => (head.match(word) ?? []).length
  return of(/(?:ln|log|\{Log\}|@logbase\([^()]*\))\(?abs\(/g) >= 2 || of(/arg|\{Arg\}/g) >= 2
}

/** 等号 1 つだけの行か（不等式・集合・並び・印の付いた行を除く） */
export function oneEquation(text: string | null): boolean {
  const t = squeeze(text ?? '')
  return /^[^=]+=[^=]+$/.test(t) && !/[∈∣⦃⦄<>≤≥≠∧∨⇒⇔@↦∼'"]/.test(t)
}

/** 組の行ごとの、渡す印の行。`group(k)` は行 k のまとまり、`home(k)` は行 k の使う宣言のまとまり（宣言を使わない行は空） */
export function underRows(texts: readonly (string | null)[], group: (k: number) => number, home: (k: number) => readonly number[]): Map<number, string[]> {
  const out = new Map<number, string[]>()
  texts.forEach((text, k) => {
    const homes = home(k)
    if (homes.length === 0 || !logPair(text)) return
    const all = texts.flatMap((t, j) => (j !== k && oneEquation(t) ? [{ t: squeeze(t!), at: group(j) }] : []))
    const own = all.filter((e) => e.at === group(k))
    const found = own.length > 0 ? own : all.filter((e) => homes.includes(e.at))
    if (found.length > 0) out.set(k, [...new Set(found.map((e) => `@under ${e.t}`))])
  })
  return out
}
