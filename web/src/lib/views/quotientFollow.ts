// 商の行（文書 27 の NQ2。core/src/views/quotient.rs）どうしのつながり: 類の行 `[a]_{\mathbb{R}/\mathbb{Z}}` は、同じ図にある商の行の見方
// （貼った形・基本の領域・元の点）に合わせて点を出し、貼る動き ▶ も一緒に進む。計算エンジンの文だけを見る（画面を使わない。テストする）

export interface QuotientRow {
  id: number
  /** 計算エンジンの文（変換できなければ null） */
  source: string | null
  /** ⚙ の見方（item.view.view。無ければ貼った形） */
  view: unknown
  visible: boolean
}

/** 数の集合だけでできた左側（`ℝ^(2)`・`(ℝ×ℝ)`・`((ℝ)`）で始まる割り算 */
const GROUP = /^\(*[ℝℤℚℂ][ℝℤℚℂ()^×\d]*\//
/** 同一視で割った商（`[0,1]×[-1,1]/((0,t)∼(1,-t))`・`S^(2)/(p∼-p)`・`D^(2)/∂D^(2)`・`[0,1]/⦃0,1⦄`。文書 27 の NQ3） */
const GLUED = /^(?:ℝ|\[[^\]]*\]|[SD]\^)[^/]*\/.*[∼∂⦃]/
const SPACE = { test: (t: string) => GROUP.test(t) || GLUED.test(t) }

/** 書き方の違いをそろえる: 空白・分数の形 `((ℝ)/(ℤ))`・冪 `ℤ^(2)` */
function plain(space: string): string {
  const t = space.replace(/\s+/g, '')
  const fraction = /^\(\((.*)\)\/\((.*)\)\)$/.exec(t)
  return (fraction ? `${fraction[1]}/${fraction[2]}` : t).replace(/([ℝℤℚ])\^\((\d)\)/g, (_, c: string, n: string) => Array(Number(n)).fill(c).join('×')).replace(/[()]/g, '')
}

type Part = { name?: string; space: string; point: boolean }

/** 行が商の行（point: false）か類の行（point: true）なら、その商の文 */
function read(source: string): Part | null {
  const t = source.replace(/\s+/g, '')
  if (t.startsWith('[')) {
    const at = t.lastIndexOf(']_(')
    const space = at > 0 && t.endsWith(')') ? t.slice(at + 3, -1) : ''
    return SPACE.test(space) ? { space: plain(space), point: true } : null
  }
  const named = /^@class\(.*,([A-Za-z]\w*|\{\w+\})\)$/.exec(t)
  if (named) return { space: named[1], point: true }
  const def = /^([A-Za-z]\w*|\{\w+\})=(.+)$/.exec(t)
  if (def) return SPACE.test(def[2]) ? { name: def[1], space: plain(def[2]), point: false } : null
  if (SPACE.test(t)) return { space: plain(t), point: false }
  return /^(?:[A-Za-z]\w*|\{\w+\})$/.test(t) ? { space: t, point: false } : null
}

/** 商の行・類の行 → 商の文（名前 T は、その定義の右辺）。ほかの行は入らない */
function spaces(rows: readonly QuotientRow[]): Map<number, Part> {
  const parts = rows.flatMap((r): [number, Part][] => {
    const p = r.source === null ? null : read(r.source)
    return p ? [[r.id, p]] : []
  })
  const names = new Map(parts.flatMap(([, p]) => (p.name ? [[p.name, p.space] as const] : [])))
  return new Map(
    parts.flatMap(([id, p]): [number, Part][] => {
      const space = p.space.includes('/') ? p.space : names.get(p.space)
      return space ? [[id, { ...p, space }]] : []
    }),
  )
}

/** 類の行 → 合わせる見方（`glued,domain`。同じ商の、見えている行の全部）。商の行の無い類の行は入らない */
export function followedViews(rows: readonly QuotientRow[]): Map<number, string> {
  const all = spaces(rows)
  const out = new Map<number, string>()
  for (const [id, p] of all) {
    if (!p.point) continue
    const views = rows
      .filter((r) => r.visible && all.get(r.id)?.point === false && all.get(r.id)?.space === p.space)
      .map((r) => (r.view === 'domain' || r.view === 'cover' ? r.view : 'glued'))
    if (views.length > 0) out.set(id, [...new Set(views)].sort().join(','))
  }
  return out
}

/** 行 id と同じ商の、ほかの行（貼る動きを一緒に進める） */
export function sameQuotient(rows: readonly QuotientRow[], id: number): number[] {
  const all = spaces(rows)
  const own = all.get(id)?.space
  return own === undefined ? [] : [...all].filter(([k, p]) => k !== id && p.space === own).map(([k]) => k)
}
