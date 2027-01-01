// 片方だけ決めた文字の混ざった文に、上の条件の行を渡す（premiseRows.ts から呼ぶ。読む側は core/src/textbook/given_rows・above.rs・chance/listed.rs）
//
// | 行 | 渡す上の行 |
// |---|---|
// | A∩B=A（A={1,2} の行がある） | A⊂B |
// | b^(2)>4（a=2 はスライダー） | b>a |
// | @det X=-((1)/(2))（A=⟦1,2;3,4⟧ の行がある） | AX=⟦1,0;0,1⟧ |
// | P=((nRT)/(V)) | PV=nRT |
// | r=1（r の行が y_(i)=ax_(i)+b を使う） | a>0 |
//
// 決めた名前だけでつながる行は渡さない。文字を決める行（a=2・A={1,2}）は定義として渡るので、ここでは渡さない

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))

/** 要素・条件・区間で決めた集合の行 A=⦃1,2⦄・A=[0,1] の名前 */
const listed = perText((source): string | null => /^([A-Z](?:_\d+)?)=\(?(?:⦃[^⦃⦄]*⦄|∅|[[(][^⟦]*,[^⟦]*[\])])\)?$/.exec(tight(source))?.[1] ?? null)
/** 集合の文（1 つの記号の関係か、その中の ∪・∩・∖）の大文字の名前 */
const setNames = perText((source): readonly string[] | null => {
  // B∈𝒫(A) は B⊂A
  const s = tight(source).replace(/^([A-Z])∈\{cal_P\}\(([A-Z])\)$/, '$1⊂$2')
  if (!/[⊂⊆⊃⊇⊊⊋⊄⊈∪∩∖△∅∈∉=≠]/.test(s) || /[⦃⦄]/.test(s) && !/^[^=]*[∪∩∖=⊂⊆∈].*$/.test(s)) return null
  const rest = s.replace(/⦃[^⦃⦄∣]*⦄/g, ' ').replace(/abs(?=\()|\{count\}/g, ' ')
  if (!/^[A-Z\d_ ().a-z∪∩∖△∅∈∉⊆⊂⊄⊈⊇⊃⊊⊋=≠<>+\-⇒⇔∧∨¬]+$/.test(rest) || /[a-z]{2}|[A-Z]{2}|[A-Za-z]\(/.test(rest)) return null
  // 元の条件 x∈A は、x でもつながる
  return [...new Set([...(rest.match(/[A-Z](?:_\d+)?/g) ?? []), ...(/^([a-z])[∈∉]/.exec(s)?.slice(1) ?? [])])]
})
/** 集合の条件の行: 関係 1 つで、名前を決める行でないもの */
const setCondition = (source: string) => {
  const s = tight(source)
  return setNames(source) !== null && (s.match(/[⊂⊆⊃⊇⊊⊋⊄⊈∈∉=≠]/g) ?? []).length === 1 && !/[<>⇒⇔∧∨¬]/.test(s) && (/[⊂⊆⊃⊇⊊⊋⊄⊈∈∉∪∩∖△∅]|abs/.test(s)) && !/^[A-Z](?:_\d+)?=/.test(s)
}

/** 読めない条件の行 A^c={1}・「A は開集合」の大文字。条件を黙って落とさず、計算エンジンに「使えない条件がある」と分かるように渡す */
const capitals = (source: string): readonly string[] | null => {
  const s = tight(source)
  if (/^[A-Z](?:_\d+)?=/.test(s) || /[∼:→]/.test(s)) return null
  const out = [...new Set(s.match(/(?<![A-Za-z{_])[A-Z](?:_\d+)?(?![A-Za-z}])/g) ?? [])]
  return out.length > 0 ? out : null
}

const GREEK = /\{?(?:alpha|beta|gamma|delta|lambda|theta|phi|mu|nu|rho|sigma|tau)\}?(?![a-z])/g
/** 四則・累乗・絶対値・根号だけの、等式・大小の行の文字 */
const numbers = perText((source): readonly string[] | null => {
  const s = tight(source)
  if (!/[=≠<>≤≥]/.test(s) || !/^[\w{}()+\-*/^.=≠<>≤≥·]+$/.test(s) || s.includes('_') || /(?<![a-z])(?:sin|cos|tan|ln|log|exp)/.test(s) || /^(?:[a-z]|\{[a-z]{2,6}\}|(?:alpha|beta|gamma|theta|phi|mu|nu|rho|sigma|tau))=-?[\d.]+$/.test(s)) return null
  const rest = s.replace(/abs(?=\()|sqrt(?=\()/g, ' ').replace(GREEK, ' ')
  if (/[A-Zxyzwei{}]|[fghu]\(/.test(rest) || /[a-z]{4}/.test(rest)) return null
  return [...new Set([...(s.match(GREEK) ?? []).map((g) => g.replace(/[{}]/g, '')), ...(rest.match(/[a-z]/g) ?? [])])]
})
/** 成分を書いた行列の行 A=⟦1,2;3,4⟧ の名前 */
const grid = perText((source): string | null => /^([A-Z])=⟦[^⟦⟧]*⟧$/.exec(tight(source))?.[1] ?? null)
/** 行列の積・和・行列式・トレース・転置だけの等式の大文字。読まない字があれば null */
const grids = perText((source): readonly string[] | null => {
  const s = tight(source).replace(/⟦[^⟦⟧]*⟧/g, ' ').replace(/@(?:det|tr)(?![a-z])/g, ' ').replace(/\^\((?:T|-1|\d+)\)/g, ' ')
  if (!/[=≠]/.test(s) || !/^[A-Zkt\d ()+\-*/=≠]+$/.test(s)) return null
  const out = [...new Set(s.match(/[A-Z]/g) ?? [])].filter((n) => !'IEO'.includes(n))
  return out.length > 0 ? out : null
})
/** 文字の積だけの等式 PV=nRT（大文字も数） */
const product = perText((source): readonly string[] | null => {
  const s = tight(source)
  return /^[A-Za-z]{1,4}=[A-Za-z]{1,4}$/.test(s) && !/^[A-Za-z]=/.test(s) && /[A-Z]/.test(s) && !/sin|cos|tan|log|exp/.test(s) ? [...new Set(s.replace('=', ''))] : null
})
/** 1 文字の符号・範囲だけの行 a>0 の文字 */
const range = perText((source): string | null => /^([a-z])[<>≠]=?-?[\d.]+$/.exec(tight(source))?.[1] ?? null)
/** データの行 y_(i)=ax_(i)+b の、番号の付いた名前と右辺 */
const each = perText((source): Readonly<{ name: string; by: string }> | null => {
  const m = /^([a-z])_\(([a-z])\)=(.*[a-z]_\(([a-z])\).*)$/.exec(tight(source))
  return m === null || [...m[3].matchAll(/[a-z]_\(([a-z])\)/g)].some((x) => x[1] !== m[2]) || m[3].includes('@') ? null : { name: m[1], by: m[3] }
})

/** 下の行の条件になりうる行か */
export const isHalfPremise = (source: string) => setCondition(source) || capitals(source) !== null || range(source) !== null || numbers(source) !== null || product(source) !== null || (grids(source) !== null && source.includes('⟦') && grid(source) === null)

/** 名前でつながる上の行。`open`: 行の、決めていない名前（読まない行は null） */
function linked(rows: readonly (string | null)[], at: number, mine: readonly string[], open: (row: string) => readonly string[] | null): number[] {
  const seen = new Set(mine)
  const out: number[] = []
  for (let grown = true; grown; ) {
    grown = false
    rows.slice(0, at).forEach((r, k) => {
      const by = r === null || r.includes('\n') || out.includes(k) ? null : open(r)
      if (by === null || !by.some((n) => seen.has(n))) return
      out.push(k)
      by.forEach((n) => seen.add(n))
      grown = true
    })
  }
  return out
}

/** 行 `at` に渡す、上の条件の行の番号 */
export function halfPremisesFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || !/[=<>≤≥≠⊂⊆⊃⊇⊊⊋⊄⊈∈∉]/.test(own)) return []
  const out: number[] = []
  // 集合: 要素を並べて決めた名前が、この行か上の条件にあるとき
  const sets = setNames(own)
  const known = new Set(rows.flatMap((r, k) => (r !== null && k !== at && listed(r) !== null ? [listed(r)!] : [])))
  if (sets !== null && sets.length > 0 && known.size > 0) {
    const undecided = (v: readonly string[]) => v.filter((n) => !known.has(n))
    const found = linked(rows, at, undecided(sets), (r) => (setCondition(r) ? undecided(setNames(r)!) : setNames(r) === null && capitals(r) !== null ? undecided(capitals(r)!) : null))
    if ([own, ...found.map((k) => rows[k]!)].some((r) => (setNames(r) ?? capitals(r) ?? []).some((n) => known.has(n)))) out.push(...found)
  }
  // 数: スライダーの文字と、値の無い文字の両方があるとき
  const letters = numbers(own)
  if (letters !== null) {
    const undecided = (v: readonly string[]) => v.filter((n) => !values.has(n))
    const mine = undecided(letters)
    // 値のある名前を決める行 m=(a+b)/2 は、条件でない
    const defines = (r: string) => {
      const name = /^([a-z])=/.exec(tight(r))?.[1]
      return name !== undefined && values.has(name)
    }
    const found = mine.length === 0 ? [] : linked(rows, at, mine, (r) => (numbers(r) === null || defines(r) ? null : undecided(numbers(r)!)))
    if ([own, ...found.map((k) => rows[k]!)].some((r) => numbers(r)!.some((n) => values.has(n)))) out.push(...found)
  }
  // 行列: 成分を書いた行 A=⟦…⟧ があるとき、成分を書いた条件 AX=⟦…⟧ も
  const matrices = grids(own)
  const written = new Set(rows.flatMap((r) => (r !== null && r !== own && grid(r) !== null ? [grid(r)!] : [])))
  if (matrices !== null && written.size > 0 && grid(own) === null) {
    const undecided = (v: readonly string[]) => v.filter((n) => !written.has(n))
    out.push(...linked(rows, at, undecided(matrices), (r) => (grids(r) === null || grid(r) !== null || !r.includes('⟦') ? null : undecided(grids(r)!))))
  }
  // 公式 PV=nRT を 1 つの文字について解いた行 P=((nRT)/(V))。大文字の分数は、行列でなく数
  const solved = /^([A-Za-z])=\(\(([A-Za-z]+)\)\/\(([A-Za-z]+)\)\)$/.exec(tight(own))
  if (solved !== null) rows.slice(0, at).forEach((r, k) => r !== null && product(r)?.includes(solved[1]) && !product(r)!.some((n) => values.has(n)) && out.push(k))
  // データ: 使う行 y_i=ax_i+b の係数の符号
  const lines = rows.map((r) => (r === null || r.includes('\n') ? null : each(r)))
  if (lines.some((l, k) => l !== null && k !== at) && !/[∼⦃⟦]/.test(own)) {
    // この行と、この行の使う量の行 r=… に、データの名前があるか
    const quantity = (text: string) => lines.some((l) => l !== null && new RegExp(`(?<![A-Za-z@{])(?:${l.name}_\\(|conj\\(${l.name}|s_\\([a-z]*${l.name})|\\{bar_${l.name}\\}`).test(text))
    const texts = [tight(own)]
    for (const n of new Set(own.match(/(?<![A-Za-z@{])[a-z](?![A-Za-z(])/g) ?? [])) for (const r of rows) if (r !== null && r !== own && tight(r).startsWith(`${n}=`)) texts.push(tight(r))
    if (texts.some(quantity)) {
      const by = lines.flatMap((l) => (l === null ? [] : (l.by.replace(/[a-z]_\([a-z]\)/g, ' ').match(/[a-z]/g) ?? [])))
      rows.slice(0, at).forEach((r, k) => r !== null && range(r) !== null && by.includes(range(r)!) && !values.has(range(r)!) && out.push(k))
    }
  }
  return [...new Set(out)].sort((a, b) => a - b)
}
