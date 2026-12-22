// 点の並び P = [(0,1),(1,2),…] の入れ方（文書 25 の FV2）。呼ぶ所（数式欄への貼り付け・⚙「点を足す」）は FV0b がつなぐ。
// 計算エンジンは 1e-3 の e を定数 e と読むので、数はいつも指数を使わない形か 10 のべきで書く

/** 数を LaTeX で書く（指数の付いた 1e-7 は 1\times10^{-7}。桁は減らさない） */
function plain(text: string): string {
  const m = /^([+-]?)(\d*)\.?(\d*)(?:[eE]([+-]?\d+))?$/.exec(text)!
  const sign = m[1] === '-' ? '-' : ''
  const body = (whole: string, rest: string) => {
    const w = whole.replace(/^0+(?=\d)/, '') || '0'
    return rest ? `${w}.${rest}` : w
  }
  const e = Number(m[4] ?? 0)
  if (e === 0) return sign + body(m[2], m[3])
  // 小さい指数は、小数点をずらすだけ
  if (Math.abs(e) <= 12) {
    const digits = m[2] + m[3]
    const at = m[2].length + e
    if (at <= 0) return sign + body('0', '0'.repeat(-at) + digits)
    return sign + (at >= digits.length ? body(digits + '0'.repeat(at - digits.length), '') : body(digits.slice(0, at), digits.slice(at)))
  }
  return `${sign}${body(m[2], m[3])}\\times10^{${e}}`
}

const NUMBER = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/

/** 表の 1 マスの数の文（数でなければ null）。`comma` は、マスの中のカンマの意味（位取り 1,234 か、小数点 1,5） */
function cell(text: string, comma: 'group' | 'decimal' | 'none'): string | null {
  let s = text.trim().replace(/^"(.*)"$/, '$1').trim()
  if (comma === 'group' && /^[+-]?\d{1,3}(?:,\d{3})+(?:\.\d*)?$/.test(s)) s = s.replace(/,/g, '')
  if (comma === 'decimal') s = s.replace(',', '.')
  return NUMBER.test(s) ? s : null
}

const pointLatex = (cells: string[]) => `\\left(${cells.join(',')}\\right)`

/**
 * 貼った文が 2〜3 列の数の表（タブ・セミコロン・カンマ・空白の区切り、全角の数字）なら、点の並びの LaTeX。表でなければ null（ふつうの貼り付け）。
 * 初めの 1 行が見出し（どのマスも数でない）なら飛ばす。行が 1 つだけ・列の数がそろわない・数でないマスがあるときは表とみなさない
 * （黙って行を捨てると、点が足りないことに気付けないため）
 */
export function pointsFromTable(text: string): string | null {
  // 全角の数字・記号・空白を半角に。負号の − と、読点もそろえる
  const lines = text.replace(/\r\n?/g, '\n').normalize('NFKC').replace(/[−–]/g, '-').replace(/、/g, ',').split('\n').filter((l) => l.trim() !== '')
  if (lines.length < 2) return null
  const by = lines.every((l) => l.includes('\t')) ? '\t' : lines.every((l) => l.includes(';')) ? ';' : lines.every((l) => l.includes(',')) ? ',' : /[ \t]+/
  const comma = by === ',' ? 'none' : by === ';' ? 'decimal' : 'group'
  const rows = lines.map((l) => {
    const parts = (by === '\t' ? l.replace(/\t+$/, '') : l.trim()).split(by)
    return parts.map((c) => cell(c, comma))
  })
  if (rows[0].every((c) => c === null)) rows.shift()
  const columns = rows[0]?.length ?? 0
  if (rows.length < 1 || columns < 2 || columns > 3) return null
  if (rows.some((r) => r.length !== columns || r.includes(null))) return null
  return `\\left[${rows.map((r) => pointLatex(r.map((c) => plain(c!)))).join(',')}\\right]`
}

/** 点の並びの行: 名前（あれば）・開く括弧・中身・閉じる括弧 */
const LIST = /^(\s*(?:(?:[A-Za-z]|\\[A-Za-z]+)\s*(?:_(?:\d|\{\d+\}))?\s*=)?\s*)(\\left\s*\[|\[|\\left\s*\\\{|\\\{)([\s\S]*?)(\\right\s*\]|\]|\\right\s*\\\}|\\\})(\s*)$/

/** 中身を、括弧の外のカンマで分ける */
function outside(text: string): string[] {
  const out: string[] = []
  let depth = 0
  let from = 0
  for (let k = 0; k < text.length; k++) {
    const c = text[k]
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    else if (c === ',' && depth === 0) {
      out.push(text.slice(from, k))
      from = k + 1
    }
  }
  out.push(text.slice(from))
  return out.map((s) => s.trim()).filter((s) => s !== '')
}

/** 図から来た座標（有効 12 桁。0.30000000000000004 と書かない） */
const coordinate = (v: number) => plain(String(Number(v.toPrecision(12))))

/** 行の LaTeX の、点の並びの終わりに点を足したもの（成分の数は、今ある点に合わせる）。点の並びの行でなければ null */
export function withPoint(latex: string, at: readonly number[]): string | null {
  const m = LIST.exec(latex)
  if (!m) return null
  const [, head, open, inner, close, tail] = m
  const points = outside(inner)
  const sizes = points.map((p) => {
    const q = /^(?:\\left\s*)?\(([\s\S]*?)(?:\\right\s*)?\)$/.exec(p)
    return q ? outside(q[1]).length : 0
  })
  const size = sizes[0] ?? 2
  if (sizes.some((n) => n !== size) || size < 2 || size > at.length || at.slice(0, size).some((v) => !Number.isFinite(v))) return null
  return `${head}${open}${[...points, pointLatex(at.slice(0, size).map(coordinate))].join(',')}${close}${tail}`
}
