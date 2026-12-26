// 媒介変数で書いた座標を行に分けた z = 2e^{it} ; w = z²（宣言 (z,w)∈ℂ² があっても無くても）を、1 つの曲線・曲面として読む。
//
//   - 合わせるのは「文字 1 つ = 式」（左右が逆でもよい）の行だけ。文字は、同じ宣言の文字か、宣言の無い z と w。
//     どの文字も 1 回ずつ決まり、同じ媒介変数でつながっているときだけ 1 つの図にする。それ以外は今までの読みのまま、足りないものを行の説明に書く
//   - 媒介変数は t・u・v と、範囲の行 0 ≤ r ≤ 1 のある文字（スライダー・決めた名前・座標・積分の変数は除く）
//   - 図は 1 つの行（ほかの文字に使われていない文字の、いちばん下の行）が描く。文は @joint(z,2,右辺;w,2,右辺)（core/src/declare/joint.rs）。
//     式の値はここでは見ない。範囲の行は、組の行と同じ道（spanRows.ts）で掛ける
//   - まとまり（メモの行で分ける）を越えて合わせない
//   - 実数の座標 x = cos t ; y = sin t は、今の図（スライダー t の行）があるので、案内のボタンを押した行（`joined`）だけを合わせる

import { latexToText, letterTokens, renameLetters } from './latex.ts'
import { prettyName } from './params.ts'
import { spansIn, type Figure } from './spanRows.ts'

export interface JointSource {
  id: number
  /** 式（LaTeX）。メモ・補助の行・スライダーの行は null */
  latex: string | null
  /** メモの行の文 */
  note?: string
  /** 案内のボタンで、実数の座標の行を合わせたか */
  joined?: boolean
}

/** 宣言の中の文字: 宣言の行の番号と、組の文字（計算エンジンの書き方）と台（ℂ・ℝ など）の並び。組でない z, w ∈ ℂ は tuple が偽 */
export interface DeclaredLetter {
  row: number
  letters: { name: string; base: string }[]
  tuple: boolean
}

export interface Joint {
  /** 図を描く行 */
  owner: number
  /** 合わせた行（描く行も） */
  rows: number[]
  /** 計算エンジンに頼む文（範囲の行の無いとき） */
  source: string
  /** 要る実の座標の数 */
  dims: number
  /** 範囲の行を掛ける図（spanRows.ts） */
  figure: Figure
  /** 描く行の説明に足す文 */
  told: string
}

export interface JointRows {
  /** 描く行 → 図 */
  joints: Map<number, Joint>
  /** 合わせられて、自分では描かない行 → 説明 */
  members: Map<number, string>
  /** 今までの読みのままの行 → 足りないもの */
  hints: Map<number, string>
  /** 実数の座標の行 → ボタン: 押すと合わせる（分ける）行 */
  offers: Map<number, { label: string; rows: number[]; joined: boolean }>
}

/** 座標の文字: 1 文字か \zeta のような命令 1 つと、番号 */
const NAME = /^(?:[A-Za-z]|\\[A-Za-z]+)(?:_(?:\{\d+\}|\d))?$/
/** 媒介変数にできる文字（座標 x, y, z, w と e, i, d は除く。spanRows.ts と同じ） */
const PARAMETER = /^(?:[abcf-hj-vA-Z]|\\(?:theta|vartheta|varphi|phi|rho|sigma|tau|alpha|beta|psi|omega|lambda|mu|nu))$/
/** 範囲の行が無くても媒介変数の文字 */
const FREE = /^[tuv]$/
/** 範囲の行があって初めて媒介変数になる、極座標の文字 */
const POLAR = /^(?:r|\\(?:theta|vartheta|phi|varphi|rho))$/
/** 数の式でない行（関係・範囲・写像・集合・微分） */
const OTHER = /[<>|']|\\(?:le|ge|lt|gt|leq|geq|leqslant|geqslant|in|mid|mapsto|to|ne|neq|approx|equiv|exists|forall|prime|dot|ddot|land|lor|wedge|vee|Rightarrow|iff|begin|frac\s*\{\s*d)(?![A-Za-z])|\\\{/
const BINDERS = new Set(['int', 'iint', 'iiint', 'oint', 'sum', 'prod', 'lim'].map((n) => String.fromCharCode(92) + n))

/** 命令の名前を除いた文字 */
const plainLetters = (latex: string) => latex.replace(/\\[A-Za-z]+/g, ' ').replace(/\s/g, '')
const bare = (latex: string) => latex.replace(/\\left|\\right|\\[,;:! ]|\s/g, '')

interface Row {
  k: number
  id: number
  group: number
  /** 左辺の文字（LaTeX・計算エンジンの書き方） */
  name: string
  key: string
  value: string
  letters: Set<string>
  /** 中で束縛されている（積分の変数・Σ の番号）ことのある文字 */
  bound: Set<string>
}

/** 括弧の外の = で分ける */
function sides(latex: string): string[] {
  const out: string[] = []
  let [depth, from] = [0, 0]
  for (let k = 0; k < latex.length; k++) {
    if ('([{'.includes(latex[k])) depth++
    else if (')]}'.includes(latex[k])) depth--
    else if (depth === 0 && latex[k] === '=') {
      out.push(latex.slice(from, k))
      from = k + 1
    }
  }
  return [...out, latex.slice(from)]
}

/** 括弧の外に , があるか（条件を並べた行・点の組） */
function listed(latex: string): boolean {
  let depth = 0
  for (const c of latex) {
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    else if (c === ',' && depth === 0) return true
  }
  return false
}

/** 積分の変数・Σ の番号・極限の文字 */
function boundLetters(tokens: string[]): Set<string> {
  const ts = tokens.filter((t) => !/^\s*$/.test(t) && !/^\\[,;:! ]$/.test(t))
  const out = new Set<string>()
  if (!ts.some((t) => BINDERS.has(t))) return out
  ts.forEach((t, k) => {
    if ((t === 'd' || t === '\\differentialD') && PARAMETER.test(ts[k + 1] ?? '')) out.add(ts[k + 1])
    if (BINDERS.has(t) && ts[k + 1] === '_') out.add(ts[k + 2] === '{' ? ts[k + 3] : ts[k + 2])
  })
  return out
}

/** 「文字 1 つ = 数の式」の行なら、その文字と式 */
function equation(latex: string): { name: string; value: string } | null {
  const [a, b, ...rest] = sides(latex)
  if (b === undefined || rest.length > 0) return null
  for (const [name, value] of [[a, b], [b, a]]) {
    const n = bare(name)
    if (!NAME.test(n) || value.trim() === '') continue
    if (OTHER.test(value) || listed(value.replace(/\\,/g, ' '))) return null
    return { name: n, value: value.trim() }
  }
  return null
}

const engine = (latex: string): string => {
  try {
    return latexToText(latex).replace(/\s/g, '')
  } catch {
    return latex
  }
}
/** 計算エンジンの名前を、見比べる形に（z_1・z_(1)・{zeta}） */
const plain = (name: string) => name.replace(/[{}()_\s]/g, '')
const SUBSCRIPTS = '₀₁₂₃₄₅₆₇₈₉'
/** 画面に出す文字（z₁・ζ） */
const face = (key: string) => {
  const m = /^([A-Za-z]+?)(\d*)$/.exec(key)
  return m ? prettyName(m[1]) + [...m[2]].map((c) => SUBSCRIPTS[Number(c)]).join('') : key
}
const faces = (keys: Iterable<string>) => [...keys].map(face).join(', ')
const letterFace = (latex: string) => prettyName(latex.replace(/^\\/, ''))

/** つながっているか: 行どうしを、使う文字か媒介変数が同じならつなぐ。つながりごとの行 */
function linked(rows: Row[], names: (r: Row) => string[]): Row[][] {
  const out: { rows: Row[]; names: Set<string> }[] = []
  for (const r of rows) {
    const own = new Set([r.key, ...names(r)])
    const touching = out.filter((g) => [...own].some((n) => g.names.has(n)))
    const joined = { rows: [...touching.flatMap((g) => g.rows), r], names: new Set([...touching.flatMap((g) => [...g.names]), ...own]) }
    out.splice(0, out.length, ...out.filter((g) => !touching.includes(g)), joined)
  }
  return out.map((g) => g.rows)
}

/**
 * 一覧の行（上から）の、合わせる行。`slider` はスライダーの名前か、`defined` はほかの行が決めた名前か（計算エンジンの書き方）。
 * `declared` は、行 `id` が使う宣言の中の文字（計算エンジンの書き方の名前）
 */
export function resolveJoints(
  rows: readonly JointSource[],
  slider: (name: string) => boolean,
  defined: (name: string) => boolean = () => false,
  declared: (id: number, name: string) => DeclaredLetter | null = () => null,
): JointRows {
  const taken = (name: string) => slider(name) || defined(name)
  const out: JointRows = { joints: new Map(), members: new Map(), hints: new Map(), offers: new Map() }
  const found: Row[] = []
  const ranged = new Set<string>()
  let group = 0
  rows.forEach((row, k) => {
    if (row.note !== undefined) group++
    if (row.latex === null) return
    if (/[<>]|\\(?:le|ge|lt|gt|leq|geq|leqslant|geqslant|in)(?![A-Za-z])/.test(row.latex)) for (const s of spansIn(row.latex) ?? []) ranged.add(s.name)
    if (!row.latex.includes('=')) return
    const eq = equation(row.latex)
    if (!eq) return
    const tokens = letterTokens(eq.value)
    if (tokens.length === 0) return
    found.push({ k, id: row.id, group, name: eq.name, key: plain(engine(eq.name)), value: eq.value, letters: new Set(tokens), bound: boundLetters(tokens) })
  })
  if (found.length === 0) return out

  /** 右辺が使う、組の文字 keys（番号の付いた z_1 は、式の文で見る） */
  const usesOf = new Map<Row, Set<string>>()
  const names = (r: Row): Set<string> => {
    let s = usesOf.get(r)
    if (!s) {
      s = new Set([...engine(r.value).matchAll(/\{([A-Za-z]+)\}(?:_\(?(\d+)\)?)?|([A-Za-z])_\(?(\d+)\)?/g)].map((m) => (m[1] ?? m[3]) + (m[2] ?? m[4] ?? '')))
      for (const t of r.letters) if (/^[A-Za-z]$/.test(t) && !new RegExp(`^(?:[^${t}]|${t}_)*$`).test(plainLetters(r.value))) s.add(t)
      usesOf.set(r, s)
    }
    return s
  }
  const isParameter = (n: string, r: Row) => PARAMETER.test(n) && !r.bound.has(n) && (FREE.test(n) || ranged.has(n)) && !taken(n.replace(/^\\/, ''))
  const parametersOf = (r: Row, keys: ReadonlySet<string>) => [...r.letters].filter((n) => isParameter(n, r) && !keys.has(n.replace(/^\\/, '')))
  /** 媒介変数でも、決めた名前でもない文字 */
  const unknownOf = (r: Row, keys: ReadonlySet<string>) =>
    [...r.letters].filter((n) => PARAMETER.test(n) && !r.bound.has(n) && !isParameter(n, r) && !taken(n.replace(/^\\/, '')) && !keys.has(n.replace(/^\\/, '')))
  const at = (r: Row) => `式 ${r.k + 1}`

  /** 組の文字 `letters` の図を作る。合わせられなければ理由の文 */
  const build = (own: Row[], letters: { key: string; size: number }[]): Joint | string => {
    const keys = new Set(letters.map((l) => l.key))
    const parameters = [...new Set(own.flatMap((r) => parametersOf(r, keys)))]
    const islands = linked(own, (r) => [...names(r)].filter((n) => keys.has(n)).concat([...parametersOf(r, keys), ...unknownOf(r, keys)].map((n) => `:${n}`)))
    if (islands.length > 1) {
      const moved = islands.map((g) => `${faces(g.map((r) => r.key))} は ${[...new Set(g.flatMap((r) => [...parametersOf(r, keys), ...unknownOf(r, keys)]))].map(letterFace).join(', ') || '止まったまま'}`)
      return `媒介変数の名前が違う（${moved.join('、')}）ので、1 つの図に合わせていません。同じ媒介変数で動くなら、同じ文字で書いてください`
    }
    if (parameters.length > 3) return `媒介変数が ${parameters.length} つ（${parameters.map(letterFace).join(', ')}）あるので、1 つの図に合わせていません（3 つまで）`
    // 欄の名前: 1 つなら t、2 つ以上なら u, v, t（組の行と同じ。latex.ts の paramRangeRow）
    const targets = parameters.length === 1 ? ['t'] : ['u', 'v', 't'].slice(0, parameters.length)
    const open = targets.filter((n) => !parameters.includes(n))
    const rename: Record<string, string> = Object.fromEntries(parameters.map((n) => [n, targets.includes(n) ? n : open.shift()!]))
    const caught = own.flatMap((r) => [...r.bound]).find((n) => Object.values(rename).includes(n) || n in rename)
    if (caught) return `積分や和の中の文字 ${letterFace(caught)} が媒介変数と重なるので、1 つの図に合わせていません。中の文字を別の文字にしてください`
    const row = (key: string) => own.find((r) => r.key === key)!
    let body: string
    try {
      body = `@joint(${letters.map((l) => `${latexToText(row(l.key).name).trim()},${l.size},${latexToText(renameLetters(row(l.key).value, rename)).trim()}`).join(';')})`
    } catch {
      return 'この式は、まだ計算できない書き方なので、1 つの図に合わせていません'
    }
    // 描くのは、ほかの文字に使われていない文字の、いちばん下の行
    const ends = own.filter((r) => !own.some((o) => o !== r && names(o).has(r.key)))
    const owner = (ends.length > 0 ? ends : own).reduce((a, b) => (b.k > a.k ? b : a))
    const others = own.filter((r) => r !== owner).sort((a, b) => a.k - b.k)
    const shape = parameters.length === 1 ? '1 本の曲線' : parameters.length === 2 ? '1 枚の曲面' : '1 つの図'
    return {
      owner: owner.id,
      rows: own.map((r) => r.id),
      source: body,
      dims: Math.max(3, letters.reduce((n, l) => n + l.size, 0)),
      figure: { fields: new Map(Object.entries(rename)), body: () => body, renamed: true, label: `(${faces(letters.map((l) => l.key))}) の${parameters.length === 1 ? '曲線' : parameters.length === 2 ? '曲面' : '図'}` },
      told: `${others.map((r) => `${face(r.key)}（${at(r)}）`).join('、')}と合わせた ${shape}（${parameters.map(letterFace).join(', ')} を動かす）`,
    }
  }
  const put = (own: Row[], j: Joint) => {
    out.joints.set(j.owner, j)
    const end = own.find((r) => r.id === j.owner)!
    for (const r of own) if (r !== end) out.members.set(r.id, `${face(end.key)}（${at(end)}）と合わせて${j.told.slice(j.told.indexOf('合わせた') + 4)}。図は ${at(end)} の行`)
  }

  // ---- 複素数を含む組: 宣言した組・宣言の無い z と w ----
  interface Bundle {
    rows: Row[]
    /** 座標の並びの文字。宣言の組なら全部要る */
    letters: { key: string; size: number }[]
    tuple: boolean
  }
  const bundles = new Map<string, Bundle>()
  const real: Row[] = []
  for (const r of found) {
    if (slider(r.key)) continue
    const d = declared(r.id, r.key)
    if (d?.tuple) {
      const letters = d.letters.map((l) => ({ key: plain(l.name), size: l.base === 'ℂ' ? 2 : l.base === 'ℝ' ? 1 : 0 }))
      if (letters.every((l) => l.size === 1) && letters.every((l) => /^[xyz]$/.test(l.key))) real.push(r)
      else if (letters.length > 1 && letters.every((l) => l.size > 0)) {
        const key = `d${d.row}`
        if (!bundles.has(key)) bundles.set(key, { rows: [], letters, tuple: true })
        bundles.get(key)!.rows.push(r)
      }
    } else if (d ? d.letters.some((l) => plain(l.name) === r.key && l.base === 'ℂ') : r.key === 'z' || r.key === 'w') {
      const key = `m${r.group}`
      if (!bundles.has(key)) bundles.set(key, { rows: [], letters: [], tuple: false })
      bundles.get(key)!.rows.push(r)
      if (r.key === 'z') real.push(r)
    } else if (/^[xyz]$/.test(r.key)) real.push(r)
  }
  for (const b of bundles.values()) {
    if (!b.tuple) {
      // 並びは z, w と、ほかは書いた順
      const order = (n: string) => ['z', 'w'].indexOf(n)
      b.letters = [...new Set(b.rows.map((r) => r.key))].map((key) => ({ key, size: 2 }))
      b.letters.sort((p, q) => (order(p.key) < 0 ? 9 : order(p.key)) - (order(q.key) < 0 ? 9 : order(q.key)))
      if (b.letters.length < 2) continue
    }
    const keys = new Set(b.letters.map((l) => l.key))
    const uses = (r: Row) => [...names(r)].filter((n) => keys.has(n) && n !== r.key)
    // ほかの座標を使う行（z = x + iy）・自分を使う行（z = z² + t）は、今までの図形の式
    if (b.rows.some((r) => names(r).has(r.key) || ['x', 'y', 'z', 'w'].some((n) => !keys.has(n) && names(r).has(n)))) continue
    // 決まっていない文字を使う行（z の行の無い w = z²・w の決まらない w² = z）も
    let written = new Set(b.rows.map((r) => r.key))
    for (let left = -1; left !== b.rows.length; ) {
      left = b.rows.length
      b.rows = b.rows.filter((r) => uses(r).every((n) => written.has(n)))
      written = new Set(b.rows.map((r) => r.key))
    }
    const bases = b.rows.filter((r) => uses(r).length === 0)
    const polar = [...new Set(b.rows.flatMap((r) => unknownOf(r, keys)))].filter((n) => POLAR.test(n))
    if (bases.length === 0 || (polar.length === 0 && !b.rows.some((r) => parametersOf(r, keys).length > 0))) continue
    // 宣言の無い z と w は、一方がもう一方を使うときだけ
    if (!b.tuple && !b.rows.some((r) => uses(r).length > 0)) continue
    const say = (text: string, to: Row[] = b.rows) => to.forEach((r) => out.hints.set(r.id, text))
    const twice = b.letters.filter((l) => b.rows.filter((r) => r.key === l.key).length > 1)
    if (twice.length > 0) {
      say(twice.map((l) => `${face(l.key)} を ${b.rows.filter((r) => r.key === l.key).length} つの行（${b.rows.filter((r) => r.key === l.key).map(at).join('・')}）が決めているので、1 つの図に合わせていません。どちらかを消してください`).join('。'))
      continue
    }
    const missing = b.letters.filter((l) => !written.has(l.key))
    if (missing.length > 0) {
      say(`${faces(missing.map((l) => l.key))} が決まっていないので、(${faces(keys)}) の 1 つの図にはまだできません。${missing.map((l) => `${face(l.key)} = …`).join('・')} の行を足してください`)
      continue
    }
    if (polar.length > 0) {
      const all = polar.map(letterFace).join(', ')
      say(`${all} の範囲の行（例: 0 ≤ ${letterFace(polar[0])} ≤ 1）を足すと、(${faces(keys)}) の 1 つの図になります`)
      continue
    }
    const j = build(b.rows, b.letters)
    if (typeof j === 'string') say(j)
    else put(b.rows, j)
  }

  // ---- 実数の座標 x = cos t ; y = sin t: 押した行だけを合わせる ----
  for (const g of new Set(real.map((r) => r.group))) {
    const own = real.filter((r) => r.group === g && !out.joints.has(r.id) && !out.members.has(r.id) && !out.hints.has(r.id))
    const axes = ['x', 'y', 'z'].flatMap((n) => {
      const of = own.filter((r) => r.key === n)
      return of.length === 1 ? of : []
    })
    const moving = (r: Row) => !['x', 'y', 'z', 'w'].some((n) => r.letters.has(n)) && unknownOf(r, new Set()).length === 0 && parametersOf(r, new Set()).length > 0
    const good = axes.filter(moving)
    if (!good.some((r) => r.key === 'x') || !good.some((r) => r.key === 'y')) continue
    // z は、同じ媒介変数のときだけ
    const plane = good.filter((r) => r.key !== 'z')
    const shared = new Set(plane.flatMap((r) => parametersOf(r, new Set())))
    if (linked(plane, (r) => parametersOf(r, new Set()).map((n) => `:${n}`)).length > 1) continue
    const all = good.filter((r) => r.key !== 'z' || parametersOf(r, new Set()).some((n) => shared.has(n)))
    const flagged = all.filter((r) => rows[r.k].joined)
    const joined = flagged.some((r) => r.key === 'x') && flagged.some((r) => r.key === 'y') ? flagged : []
    const what = `(${faces(all.map((r) => r.key))})`
    const kind = new Set(all.flatMap((r) => parametersOf(r, new Set()))).size === 1 ? '1 本の曲線' : '1 枚の曲面'
    if (joined.length > 0) {
      const letters = joined.map((r) => ({ key: r.key, size: 1 }))
      const j = build(joined, letters)
      if (typeof j === 'string') joined.forEach((r) => out.hints.set(r.id, j))
      else put(joined, j)
    }
    const last = all.reduce((a, b) => (b.k > a.k ? b : a))
    const complete = joined.length === all.length
    out.offers.set(last.id, {
      label: complete ? '別々の式に戻す' : `${what} の ${kind}として描く`,
      rows: all.map((r) => r.id),
      joined: complete,
    })
  }
  return out
}
