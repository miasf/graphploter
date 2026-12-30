// 文 1 つだけで決まる見分け（正規表現の集まり）の答えを覚える。
//
// 行の多い一覧では、1 行を頼むたびに、ほかの全部の行が「この行の読み方を決める行か」を見分ける（views/complexRows.ts など）。
// 行の文は変わらないのに 行の数 × 行の数 回くり返していたので、文ごとに 1 度だけにする（docs/perf/load.md）。

/** 覚えておく文の数。スライダーの行は動かすたびに違う文になるので、溜まったら忘れる（答えは変わらない） */
const KEEP = 20_000

/** 文 1 つの関数 `f` を、文ごとに 1 度だけ計算する形にする。`f` は文だけで決まり、返した値は書き換えないこと。
 * ほかの決まりでも答えが変わる関数は、決まりが変わったときに `forget()` で覚えた答えを捨てる */
export function perText<T>(f: (text: string) => T): ((text: string) => T) & { forget(): void } {
  const known = new Map<string, T>()
  const read = (text: string) => {
    const hit = known.get(text)
    if (hit !== undefined || known.has(text)) return hit as T
    const made = f(text)
    if (known.size >= KEEP) known.clear()
    known.set(text, made)
    return made
  }
  return Object.assign(read, { forget: () => known.clear() })
}
