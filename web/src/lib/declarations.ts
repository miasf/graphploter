// 変数の属する所の宣言 (z,w)∈ℂ²・(x,y,z,w)∈ℝ⁴・(z,t)∈ℂ×ℝ・z∈ℂ（docs/plan-complex-nd.md の CN6）を、どの行がどれを使うか。
//
//   - 行を、メモの行で「まとまり」に分ける（メモの行から次のメモの行の前まで。1 つ目のメモより前も 1 つのまとまり）
//   - 行の使う文字ごとに、近い宣言を選ぶ: 自分のまとまり → 上の近いまとまり → 下の近いまとまり
//   - 使っていた宣言が消えたら、ほかのまとまりの宣言へ黙って移さず、元の読みに戻す（使った宣言を行が覚える。`Bound`）
//   - 選んだ宣言の行を、定義の行と一緒に計算エンジンへ渡す。同じ文字の宣言が 2 つ以上のまとまりにあるときだけ、頭に @declared(まとまりの名前) を付ける
//
// 文字が決まっているか（所属の文か）・食い違い・図のことは、計算エンジンが決める（core/src/declare.rs）。ここでは式の値を見ない。

export interface DeclarationRow {
  id: number
  /** 計算エンジンの文（変換できない行・メモは null） */
  text: string | null
  /** メモの行の文 */
  note?: string
  /** 前に使っていた宣言 */
  bound?: Bound
}

/** 行が使った宣言の覚え: 文字 → 宣言の行の文と、行の id（保存した覚えは文だけ） */
export type Bound = Record<string, string | { text: string; row: number }>
const textOf = (b: Bound[string]) => (typeof b === 'string' ? b : b.text)

const LETTER = /^(?:[A-Za-z]|\{[A-Za-z]+\})(?:_(?:\d+|\(\d+\)))?$/
/** 台: ℝ・ℂ と、その積・累乗。ℝ^2 は [-∞,∞]×[-∞,∞] で届く */
const BASE = /^[(]*(?:ℝ|ℂ|\[-∞,∞\])(?:\^(?:\w+|\(\w+\))|[()]|×[(]*(?:ℝ|ℂ|\[-∞,∞\]))*$/

/** 括弧の外の , で分ける */
function parts(text: string): string[] {
  const out: string[] = []
  let depth = 0
  let from = 0
  for (let k = 0; k < text.length; k++) {
    if ('([{'.includes(text[k])) depth++
    else if (')]}'.includes(text[k])) depth--
    else if (text[k] === ',' && depth === 0) {
      out.push(text.slice(from, k))
      from = k + 1
    }
  }
  return [...out, text.slice(from)]
}

/** 宣言の形の行なら、その文字（z・z_1・{zeta}）。違えば空 */
export function declaredLetters(text: string | null): string[] {
  if (text === null || !text.includes('∈')) return []
  const t = text.replace(/\s/g, '')
  const names: string[] = []
  let open = false
  for (const part of parts(t)) {
    const at = part.indexOf('∈')
    const left = at < 0 ? part : part.slice(0, at)
    if (at >= 0 && !BASE.test(part.slice(at + 1))) return []
    const tuple = /^\((.*)\)$/.exec(left)
    // z, (w, t) ∈ … は宣言でない
    if (tuple && (at < 0 || open)) return []
    const own = tuple ? parts(tuple[1]) : [left]
    if (!own.every((n) => LETTER.test(n))) return []
    names.push(...own)
    open = at < 0
  }
  return open ? [] : names
}

/** 文 text に文字 name が出てくるか（z は z_1 と別。{zeta} は名前ごと） */
function mentions(text: string, name: string): boolean {
  const t = text.replace(/\s/g, '')
  const sub = name.includes('_')
  for (let at = t.indexOf(name); at >= 0; at = t.indexOf(name, at + 1)) {
    const after = t.slice(at + name.length)
    if (sub ? /^\d/.test(after) : after.startsWith('_')) continue
    return true
  }
  return false
}

/** まとまりの名前（メモの 1 行目。括弧・区切りは、文の印と紛れない字に） */
function title(note: string | undefined): string {
  const first = (note ?? '').split('\n').map((l) => l.trim()).find((l) => l !== '') ?? ''
  const plain = first.replace(/[()]/g, (c) => (c === '(' ? '（' : '）')).replace(/\s+/g, ' ')
  return plain.length > 24 ? `${plain.slice(0, 24)}…` : plain
}

/** 行の id → 使う宣言の印（宣言の文と、その文字のうちスライダー・定義で決まっているもの）。変わった行を計算し直す */
export function declarationKeys(used: ReadonlyMap<number, string[]>, taken: readonly string[]): Map<number, string> {
  const plain = (n: string) => n.replace(/[{}_()]/g, '')
  const names = new Set(taken.map(plain))
  return new Map([...used].map(([id, lines]) => {
    const fixed = lines.flatMap((l) => declaredLetters(l.replace(/^@(?:un)?declared\([^)]*\)/, ''))).filter((n) => names.has(plain(n)))
    return [id, `${lines.join('\n')}|${fixed.join(',')}`]
  }))
}

interface Found {
  row: DeclarationRow
  group: number
  letters: string[]
}

/**
 * 行ごとの、計算エンジンへ渡す宣言の行（使う宣言の無い行は入れない）と、使った宣言の覚え。宣言の行そのものには、同じまとまりの、文字の重なる
 * 宣言（食い違いを言うため）と、まとまりが選ばれるときは印を付けた自分の行。
 *
 * 前に使っていた宣言が消えた行は、ほかのまとまりの宣言へ移さない（元の読みに戻し、`@undeclared(…)` でそう書かせる）
 */
export function resolveDeclarations(rows: readonly DeclarationRow[]): { lines: Map<number, string[]>; bound: Map<number, Bound> } {
  const lines = new Map<number, string[]>()
  const bounds = new Map<number, Bound>()
  const names = ['']
  const groups: number[] = []
  const found: Found[] = []
  for (const row of rows) {
    if (row.note !== undefined) names.push(title(row.note))
    const group = names.length - 1
    groups.push(group)
    const letters = declaredLetters(row.text)
    if (letters.length > 0) found.push({ row, group, letters })
  }
  /** 2 つ以上のまとまりで宣言した文字 */
  const spread = new Set<string>()
  const first = new Map<string, number>()
  for (const f of found)
    for (const n of f.letters) {
      if (!first.has(n)) first.set(n, f.group)
      else if (first.get(n) !== f.group) spread.add(n)
    }
  const place = (group: number) => names[group] || (group === 0 ? '一覧の始め' : `${group} つ目のメモ`)
  const line = (f: Found) => (f.letters.some((n) => spread.has(n)) ? `@declared(${place(f.group)})${f.row.text!}` : f.row.text!)
  const all = [...first.keys()]
  rows.forEach((row, k) => {
    if (row.text === null || row.text.trim() === '') return
    const group = groups[k]
    /** 文字 n の宣言のあるまとまり。無い・移さないなら null */
    const near = (n: string): number | null => {
      const of = found.filter((f) => f.letters.includes(n))
      const at = of.map((f) => f.group)
      if (at.length === 0) return null
      if (at.includes(group)) return group
      const old = row.bound?.[n]
      if (old !== undefined && !of.some((f) => (typeof old !== 'string' && f.row.id === old.row) || f.row.text === textOf(old))) return null
      const above = at.filter((g) => g < group)
      return above.length > 0 ? Math.max(...above) : Math.min(...at)
    }
    const own = declaredLetters(row.text)
    const mentioned = all.filter((n) => mentions(row.text!, n))
    // 名前で決めた式 P = z² を通して使う文字は、文には出てこない。文字がどれも 1 か所だけの宣言は、いつも渡す
    const chosen = found.filter((f) => {
      const letters = own.length > 0 ? own : f.letters.some((n) => spread.has(n)) ? mentioned : f.letters
      // 移さない文字のある宣言は、ほかの文字のためにも渡さない
      if (own.length === 0 && f.letters.some((n) => mentioned.includes(n) && near(n) === null)) return false
      return f.letters.some((n) => letters.includes(n) && near(n) === f.group)
    })
    const out = chosen.map(line)
    const now: Bound = {}
    if (own.length === 0) {
      for (const [n, old] of Object.entries(row.bound ?? {})) if (mentions(row.text, n)) now[n] = old
      for (const n of mentioned) {
        const group = near(n)
        if (group !== null) {
          const f = found.find((f) => f.group === group && f.letters.includes(n))!
          now[n] = { text: f.row.text!, row: f.row.id }
        } else out.push(`@undeclared(${place(found.find((f) => f.letters.includes(n))!.group)})${textOf(row.bound![n])}`)
      }
    }
    if (out.length > 0) lines.set(row.id, [...new Set(out)])
    if (Object.keys(now).length > 0) bounds.set(row.id, now)
  })
  return { lines, bound: bounds }
}

export const declarationsFor = (rows: readonly DeclarationRow[]) => resolveDeclarations(rows).lines

/** 覚えが同じか（書き込みを、変わったときだけにする） */
export const sameBound = (a: Bound | undefined, b: Bound | undefined) => JSON.stringify(a ?? {}) === JSON.stringify(b ?? {})

/** 保存した覚え（行の番号は、開くたびに変わるので持たない） */
export function savedBound(b: Bound | undefined): Record<string, string> | undefined {
  const all = Object.entries(b ?? {})
  return all.length > 0 ? Object.fromEntries(all.map(([n, v]) => [n, textOf(v)])) : undefined
}

/** 保存データの覚え（壊れていれば undefined） */
export function restoredBound(v: unknown): Bound | undefined {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return undefined
  const all = Object.entries(v).filter((e): e is [string, string] => LETTER.test(e[0]) && typeof e[1] === 'string' && declaredLetters(e[1]).includes(e[0]))
  return all.length > 0 ? Object.fromEntries(all) : undefined
}
