// 写像の値を 1 つずつ書いた行 f(a)=1・f(b)=2（文書 42 の ST1）。同じ名前の行が何行もあるが、2 つ目の定義ではなく、1 つの表の続き。
// 計算エンジンの textbook/value_tables.rs と generic/atoms.rs の、表と読む決まりに合わせる（ここでは、渡す行を選ぶだけ。答えはエンジンが出す）

export interface TableRow {
  /** 計算エンジンの文（変換できなければ null） */
  source: string | null
  /** スライダー・値の行なら、その名前 */
  param?: string
}

interface Entry {
  key: string
  value: string
}

/** 括弧の外のコンマで分ける */
function parts(text: string): string[] {
  const out: string[] = []
  let depth = 0
  let from = 0
  for (let i = 0; i < text.length; i++) {
    if ('([⟦⦃{'.includes(text[i])) depth++
    else if (')]⟧⦄}'.includes(text[i])) depth--
    else if (text[i] === ',' && depth === 0) {
      out.push(text.slice(from, i))
      from = i + 1
    }
  }
  return [...out, text.slice(from)]
}

/** `f(a)=1,f(b)=2` の名前と値。元は 1 文字（添字の数字つきも）か数 */
function entries(source: string): { name: string; list: Entry[] } | null {
  let name: string | null = null
  const list: Entry[] = []
  const all = parts(source)
  // 矢印の並び f:X→Y,f(a)=1,f(b)=2 の頭の宣言
  const head = /^\s*(?:(phi|theta|rho|[A-Za-z]|\{\w+\})\s*:(?!⇔)[^=↦]*→|@mapdecl\(\s*(phi|theta|rho|[A-Za-z]|\{\w+\})\s*;)/.exec(all[0])
  if (head && all.length > 1) {
    name = head[1] ?? head[2]
    all.shift()
  }
  for (const part of all) {
    const m = /^\s*(phi|theta|rho|[A-Za-z]|\{\w+\})\s*\(\s*([a-z](?:_?\d+)?|-?\d+(?:\.\d+)?)\s*\)\s*=([^=<>≤≥≠∈⇔⇒]+)$/.exec(part)
    if (!m || (name !== null && name !== m[1])) return null
    name = m[1]
    if (new RegExp(`(?<![A-Za-z])${name.replace(/[{}]/g, '\\$&')}\\s*\\(`).test(m[3])) return null
    list.push({ key: m[2].replace('_', ''), value: m[3].trim() })
  }
  return name === null ? null : { name, list }
}

/** 波括弧に並べた、値を決めていない文字（条件 ∣ のある集合は見ない） */
function listedLetters(rows: TableRow[]): Set<string> {
  const values = new Set(rows.flatMap((r) => (r.param === undefined ? [] : [r.param])))
  const out = new Set<string>()
  for (const { source } of rows) {
    for (const [, inner] of source?.matchAll(/⦃([^⦃⦄∣]*)⦄/g) ?? []) {
      for (const t of inner.split(/[,()]/)) {
        const n = t.trim().replace('_', '')
        if (/^[a-z]\d*$/.test(n) && !values.has(n)) out.add(n)
      }
    }
  }
  return out
}

/** 値の表の続きの行（行の番号 → 写像の名前）。同じ名前の行が 1 つだけでも入る */
export function valueTableRows(rows: TableRow[]): Map<number, string> {
  const out = new Map<number, string>()
  const read = rows.map((r) => (r.source !== null && r.param === undefined && r.source.includes(')') ? entries(r.source) : null))
  if (read.every((r) => r === null)) return out
  const letters = listedLetters(rows)
  const names = new Set(read.flatMap((r) => (r ? [r.name] : [])))
  for (const name of names) {
    const mine = read.map((r) => (r?.name === name ? r.list : null))
    const all = mine.flatMap((l) => l ?? [])
    const numeric = (k: string) => /^-?\d/.test(k)
    // f(x)=… の x のように、並べた元でない文字があれば、関数の定義
    if (!all.every((e) => numeric(e.key) || letters.has(e.key))) continue
    const uses = (e: Entry) => !numeric(e.key) && new RegExp(`(?<![A-Za-z])${e.key[0]}(?:_?${e.key.slice(1)})(?!\\d)`).test(e.value)
    // f(a)=a^2 は仮引数。f(a)=a, f(b)=b は表
    const value = all.some((e) => !numeric(e.key) && !uses(e)) || (new Set(all.map((e) => e.key)).size > 1 && all.every((e) => e.value.replace('_', '') === e.key))
    const escaped = name.replace(/[{}]/g, '\\$&')
    const declared = rows.some((r) => new RegExp(`^\\s*(?:@mapdecl\\(\\s*${escaped}\\s*;\\s*[^;]*[A-Z⦃]|${escaped}\\s*:.*→)`).test(r.source ?? ''))
    if (!value && !(declared && all.every((e) => numeric(e.key)))) continue
    mine.forEach((l, k) => l && out.set(k, name))
  }
  return out
}
