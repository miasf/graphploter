// 確率で決めた分布の行 P(X=1)=1/3・P(X=0)=P(X=2)=1/3（core/src/generic/laws.rs）: 何行も集まって 1 つの分布を決めるので、行ごとの名前を文の形だけで見分ける。

const LAW = /^(?:@prob\(@cases\(1,([A-Z]\w*)=[^=<>,;@]+;0\)\)=)+[^=<>≤≥≠@]+$/

/** 行ごとの、分布を決めている乱数の名前（ちがう行は null）。X∼… の行があれば、P(X=1)=1/3 は確かめる等式 */
export function lawNames(sources: readonly (string | null)[]): (string | null)[] {
  const declared = new Set(sources.flatMap((s) => (s?.includes('∼') ? s.split('∼')[0].split(',').map((n) => n.trim()) : [])))
  return sources.map((s) => {
    if (!s?.includes('@prob(')) return null
    const text = s.replace(/\s+/g, '')
    const name = LAW.exec(text)?.[1]
    if (!name || declared.has(name)) return null
    return [...text.matchAll(/@cases\(1,(\w+)=/g)].every((m) => m[1] === name) ? name : null
  })
}
