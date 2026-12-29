// 変数の属する所の宣言 (z,w)∈ℂ²・(x,y,z,w)∈ℝ⁴・(z,t)∈ℂ×ℝ・z∈ℂ（docs/plan-complex-nd.md の CN6）を、どの行がどれを使うか。
//
//   - 行を、メモの行で「まとまり」に分ける（メモの行から次のメモの行の前まで。1 つ目のメモより前も 1 つのまとまり）。
//     同じ文字を違う台や違う組で宣言し直した行からも、新しいまとまり（(x,y,z,w)∈ℝ⁴ の下の (z,w)∈ℂ²。教科書の「次に…とする」）
//   - 行の使う文字ごとに、近い宣言を選ぶ: 自分のまとまり → 上の近いまとまり → 下の近いまとまり
//   - 使っていた宣言が消えたら、ほかのまとまりの宣言へ黙って移さず、元の読みに戻す（使った宣言を行が覚える。`Bound`）
//   - 宣言した実数の座標 t の範囲だけの行 0 ≤ t ≤ 2π は、同じ宣言の t を使う行に @within(t)0≤t≤2π で渡す（自分のまとまりに範囲の行があれば、それだけ）
//   - 宣言した複素数の範囲の行 |σ| ≤ 2 も、σ を媒介変数にした図の行 Q(σ) = (σ, σ²) に同じ印で渡す（complexSpans.ts）。使う図があれば、範囲の行は自分の図を描かない
//   - 選んだ宣言の行を、定義の行と一緒に計算エンジンへ渡す。同じ文字の宣言が 2 つ以上のまとまりにあるときだけ、頭に @declared(まとまりの名前) を付ける
//
// 文字が決まっているか（所属の文か）・食い違い・図のことは、計算エンジンが決める（core/src/declare.rs）。ここでは式の値を見ない。

import { hasLetter, imageRows, puncturedLetter, spanLetters } from './complexSpans.ts'
import { rangedLetters, rangeLines } from './letterRanges.ts'
import { underRows } from './logImages.ts'
import { prettyName } from './params.ts'

export interface DeclarationRow {
  id: number
  /** 計算エンジンの文（変換できない行・メモは null） */
  text: string | null
  /** メモの行の文 */
  note?: string
  /** 前に使っていた宣言 */
  bound?: Bound
  /** 名前の範囲だけの行 0 ≤ t ≤ 2π（t はスライダーでも座標 x, y, z, w でもない）: 名前と、その条件の文 */
  spans?: { name: string; text: string }[]
}

/** 行が使った宣言の覚え: 文字 → 宣言の行の文と、行の id（保存した覚えは文だけ） */
export type Bound = Record<string, string | { text: string; row: number }>
const textOf = (b: Bound[string]) => (typeof b === 'string' ? b : b.text)

const LETTER = /^(?:[A-Za-z]|theta|phi|rho|sigma|tau|mu|nu|psi|\{[A-Za-z]+\})(?:_(?:\d+|\(\d+\)))?$/
/** 台: ℝ・ℂ・ℤ・ℕ・ℚ と、その積・累乗。ℝ^2 は [-∞,∞]×[-∞,∞] で届く */
const BASE = /^[(]*(?:[ℝℂℤℕℚ]|\[-∞,∞\])(?:\^(?:\w+|\(\w+\))|[()]|×[(]*(?:[ℝℂℤℕℚ]|\[-∞,∞\]))*$/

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
    // 1 文字の n ∈ ℤ・座標だけの組 (x, y) ∈ ℤ² は、宣言でなく、今までの条件・格子点の図（core/src/declare.rs）
    if (at >= 0 && /[ℤℕℚ]/.test(part.slice(at + 1)) && (!tuple || own.every((n) => /^(?:[xyz]|w\d*)$/.test(n)))) return []
    names.push(...own)
    open = at < 0
  }
  return open ? [] : names
}

/** 台を 1 つずつに開く（ℂ^(2)×ℝ → ℂ, ℂ, ℝ）。個数が文字のときは null */
function factors(base: string): string[] | null {
  const t = base.replace(/\[-∞,∞\]/g, 'ℝ')
  let at = 0
  const product = (): string[] | null => {
    const out: string[] = []
    for (;;) {
      let one: string[] | null
      if (t[at] === '(') {
        at++
        one = product()
        if (t[at++] !== ')') return null
      } else one = 'ℝℂℤℕℚ'.includes(t[at] ?? ' ') ? [t[at++]] : null
      if (one === null) return null
      const power = /^\^(?:(\d+)|\((\d+)\))/.exec(t.slice(at))
      if (power) {
        at += power[0].length
        const n = Number(power[1] ?? power[2])
        if (n > 100) return null
        one = Array.from({ length: n }, () => one!).flat()
      }
      out.push(...one)
      if (t[at] !== '×') return out
      at++
    }
  }
  const all = product()
  return at === t.length ? all : null
}

/** 宣言の行の、文字ごとの台と、一緒に宣言した組（1 文字だけなら空）。台が分からない文字は入れない */
function declaredAs(text: string): Map<string, { base: string; tuple: string }> {
  const out = new Map<string, { base: string; tuple: string }>()
  let open: string[] = []
  for (const part of parts(text.replace(/\s/g, ''))) {
    const at = part.indexOf('∈')
    const left = at < 0 ? part : part.slice(0, at)
    open.push(left)
    if (at < 0) continue
    const base = part.slice(at + 1)
    const tuple = /^\((.*)\)$/.exec(left)
    const names = tuple ? parts(tuple[1]) : open
    const own = tuple ? factors(base) : names.map(() => base)
    if (own && own.length === names.length) names.forEach((n, k) => out.set(n, { base: own[k], tuple: tuple ? `${left}∈${own.join('×')}` : '' }))
    open = []
  }
  return out
}

/** 計算エンジンへ渡す宣言の行のうち、複素数と決めた文字（z, w ∈ ℂ・(z, w) ∈ ℂ²。範囲を狭めた z ∈ ℂ∖{0} も） */
export function complexNamesIn(lines: readonly string[]): string[] {
  return [...new Set(lines.flatMap((l) => [...declaredAs(l)].filter(([, d]) => d.base.startsWith('ℂ')).map(([n]) => n)))]
}

/** 前の宣言 a の後に b と書いたら、宣言し直したことになるか: 台が違うか、違う組の座標。z∈ℂ と (z,w)∈ℂ² は両立する */
const redeclares = (a: { base: string; tuple: string }, b: { base: string; tuple: string }) =>
  a.base !== b.base || (a.tuple !== '' && b.tuple !== '' && a.tuple !== b.tuple)

/** ベクトルの宣言 Z∈ℂ^(6)（組に書かない 1 文字と、2 乗から上の台）の文字。Z_1・Z_(j) もこの宣言を使う（core/src/declare/vectors.rs） */
const vectorLetter = (text: string): string | undefined => /^([A-Za-z])∈ℂ\^(?:\d+|\(\d+\))$/.exec(text.replace(/\s/g, ''))?.[1]

/** 文 text に文字 name が出てくるか（z は z_1 と別。{zeta} は名前ごと）。`vector`: 番号を付けた成分も数える */
function mentions(text: string, name: string, vector = false): boolean {
  const t = text.replace(/\s/g, '')
  const sub = name.includes('_')
  for (let at = t.indexOf(name); at >= 0; at = t.indexOf(name, at + 1)) {
    const after = t.slice(at + name.length)
    if (sub ? /^\d/.test(after) : !vector && after.startsWith('_')) continue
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
export function resolveDeclarations(rows: readonly DeclarationRow[]): { lines: Map<number, string[]>; bound: Map<number, Bound>; spans: Map<number, string[]>; images: Set<number>; domains: Map<number, string> } {
  const lines = new Map<number, string[]>()
  const bounds = new Map<number, Bound>()
  const names = ['']
  const groups: number[] = []
  const found: Found[] = []
  /** 今のまとまりで宣言した文字と、メモで分けたまとまりの名前と、その中で何度目の宣言か */
  let said = new Map<string, { base: string; tuple: string }>()
  let [memo, turn, memos] = ['', 1, 0]
  for (const row of rows) {
    if (row.note !== undefined) {
      memos++
      memo = title(row.note) || `${memos} つ目のメモ`
      turn = 1
      names.push(memo)
      said = new Map()
    }
    const letters = declaredLetters(row.text)
    if (letters.length > 0) {
      const now = declaredAs(row.text!)
      if ([...now].some(([n, b]) => said.has(n) && redeclares(said.get(n)!, b))) {
        turn++
        names.push(`${memo ? `${memo}、` : ''}${turn} つ目の宣言から下`)
        said = new Map()
      }
      for (const [n, b] of now) if (!said.has(n) || b.tuple !== '') said.set(n, b)
    }
    const group = names.length - 1
    groups.push(group)
    if (letters.length > 0) found.push({ row, group, letters })
  }
  const vectors = new Set(found.map((f) => vectorLetter(f.row.text!)).filter((n) => n !== undefined))
  /** 2 つ以上のまとまりで宣言した文字 */
  const spread = new Set<string>()
  const first = new Map<string, number>()
  for (const f of found)
    for (const n of f.letters) {
      if (!first.has(n)) first.set(n, f.group)
      else if (first.get(n) !== f.group) spread.add(n)
    }
  const place = (group: number) => names[group] || '一覧の始め'
  const line = (f: Found) => (f.letters.some((n) => spread.has(n)) ? `@declared(${place(f.group)})${f.row.text!}` : f.row.text!)
  const all = [...first.keys()]
  /** 範囲の行: 行の id → 名前。全部の名前が、実数（整数）と宣言した文字のとき */
  const ranges = new Map<number, string[]>()
  const spans: { name: string; text: string; group: number; of: number }[] = []
  /** 行の使う文字 → 宣言の行 */
  const uses = new Map<number, Map<string, Found>>()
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
    const mentioned = all.filter((n) => mentions(row.text!, n, vectors.has(n)))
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
      for (const [n, old] of Object.entries(row.bound ?? {})) if (mentions(row.text, n, vectors.has(n))) now[n] = old
      for (const n of mentioned) {
        const group = near(n)
        if (group !== null) {
          const f = found.find((f) => f.group === group && f.letters.includes(n))!
          if (!uses.has(row.id)) uses.set(row.id, new Map())
          uses.get(row.id)!.set(n, f)
          now[n] = { text: f.row.text!, row: f.row.id }
        } else out.push(`@undeclared(${place(found.find((f) => f.letters.includes(n))!.group)})${textOf(row.bound![n])}`)
      }
    }
    if (out.length > 0) lines.set(row.id, [...new Set(out)])
    if (Object.keys(now).length > 0) bounds.set(row.id, now)
    if (row.spans && row.spans.length > 0 && row.spans.every((s) => (declaredAs(uses.get(row.id)?.get(s.name)?.row.text ?? '').get(s.name)?.base ?? 'ℂ') !== 'ℂ')) {
      ranges.set(row.id, row.spans.map((s) => s.name))
      for (const s of row.spans) spans.push({ ...s, group, of: uses.get(row.id)!.get(s.name)!.row.id })
    }
  })
  rows.forEach((row, k) => {
    if (ranges.has(row.id)) return
    for (const [n, f] of uses.get(row.id) ?? []) {
      const of = spans.filter((s) => s.name === n && s.of === f.row.id)
      const own = of.filter((s) => s.group === groups[k])
      for (const s of own.length > 0 ? own : of.filter((s) => s.group === f.group)) lines.get(row.id)!.push(`@within(${n})${s.text}`)
    }
  })
  const { images, domains } = complexSpans(rows, groups, uses, lines)
  // 文字の範囲だけの行 a > 0 と、条件だけの行 UᵀU = I を、その文字を使う行に（letterRanges.ts）。宣言した文字の範囲は上の印で
  rangeLines(rows.map((r) => (rangedLetters(r.text).some((n) => first.has(n)) ? null : r.text))).forEach((add, k) => {
    if (add.length > 0) lines.set(rows[k].id, [...new Set([...(lines.get(rows[k].id) ?? []), ...add])])
  })
  return { lines, bound: bounds, spans: ranges, images, domains }
}

/** 複素数の媒介変数の図の行と、その範囲の行（説明の文）。範囲は、図の行の `lines` に足す */
function complexSpans(rows: readonly DeclarationRow[], groups: readonly number[], uses: ReadonlyMap<number, Map<string, Found>>, lines: Map<number, string[]>) {
  const domains = new Map<number, string>()
  const images = new Set<number>()
  /** σ ∈ ℂ∖{0} の行は、図の行の引数にだけ効く宣言（ほかの行の読みは変えない） */
  const punctured = rows.flatMap((row, k): Found[] => {
    const name = puncturedLetter(row.text)
    return name === null ? [] : [{ row, group: groups[k], letters: [name] }]
  })
  const of = (k: number): Map<string, Found> => {
    const out = new Map([...(uses.get(rows[k].id) ?? [])].filter(([n, f]) => declaredAs(f.row.text!).get(n)?.base === 'ℂ'))
    for (const n of new Set(punctured.flatMap((f) => f.letters))) {
      if (uses.get(rows[k].id)?.has(n) || puncturedLetter(rows[k].text) !== null) continue
      const all = punctured.filter((f) => f.letters.includes(n))
      out.set(n, all.find((f) => f.group === groups[k]) ?? all.filter((f) => f.group < groups[k]).at(-1) ?? all[0])
    }
    return out
  }
  const complex = rows.map((r, k) => (r.text === null ? new Map<string, Found>() : of(k)))
  if (complex.every((m) => m.size === 0)) return { images, domains }
  // 対数・偏角の組の行 (ln|z|, ln|w|) には、等式の行も渡す（logImages.ts）
  for (const [k, add] of underRows(rows.map((r) => r.text), (k) => groups[k], (k) => [...complex[k].values()].map((f) => f.group))) lines.set(rows[k].id, [...(lines.get(rows[k].id) ?? []), ...add])
  const drawn = imageRows(rows.map((r) => r.text), (k) => [...complex[k].keys()])
  drawn.forEach((k) => images.add(rows[k].id))
  const spans = rows.flatMap((row, k) => {
    const names = drawn.has(k) ? [] : spanLetters(row.text, [...complex[k].keys()])
    return names.map((n) => ({ k, n, of: complex[k].get(n)!, used: [] as string[] }))
  })
  for (const k of drawn)
    for (const [n, f] of complex[k]) {
      const all = spans.filter((s) => s.n === n && s.of === f)
      const own = all.filter((s) => groups[s.k] === groups[k])
      const add: string[] = punctured.includes(f) && hasLetter(rows[k].text!, n) ? [f.row.text!] : []
      for (const s of own.length > 0 ? own : all.filter((s) => groups[s.k] === f.group)) {
        add.push(`@within(${n})${rows[s.k].text}`)
        s.used.push(/^[^(=]*(?=\([^()]*\)=)/.exec(rows[k].text!.replace(/\s/g, ''))?.[0].replace(/[{}]/g, '') || '組')
      }
      if (add.length > 0) lines.set(rows[k].id, [...(lines.get(rows[k].id) ?? []), ...add])
    }
  for (const s of spans)
    if (s.used.length > 0) domains.set(rows[s.k].id, `${prettyName(s.n.replace(/[{}_()]/g, ''))} の範囲（${[...new Set(s.used)].join('・')} の図に掛けています）`)
  return { images, domains }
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

/** 宣言の行 text の中の、文字 name（括弧・_ を除いた書き方）と、一緒に宣言した組（組でない z, w ∈ ℂ は行の文字の全部） */
export function declaredWith(text: string, name: string): { letters: { name: string; base: string }[]; tuple: boolean } | null {
  const all = [...declaredAs(text)]
  const own = all.find(([n]) => n.replace(/[{}_()]/g, '') === name)?.[1]
  if (!own) return null
  const together = all.filter(([, b]) => b.tuple === own.tuple)
  return { letters: together.map(([n, b]) => ({ name: n, base: b.base })), tuple: own.tuple !== '' }
}
