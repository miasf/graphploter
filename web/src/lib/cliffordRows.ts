/**
 * クリフォード代数の行（文書 40 の EA6）のうち、ほかの行の読みを決めるもの: 行ごとの名前。
 * 計算エンジンの見分け（core/src/exterior/clifford/rules.rs）と同じことを、字の形だけでする。どの行が決まりで、どの行が確かめる等式かは計算エンジンが決めるので、
 * ここでは、決まりかもしれない行を全部渡す。
 *
 * | 行 | 名前 |
 * |---|---|
 * | `e_1^(2)=1`・`e_1e_2=-e_2e_1`・`{gamma_mu}{gamma_nu}+{gamma_nu}{gamma_mu}=2g_(mu nu)` | 生成元の名前 e・gamma |
 * | `i^(2)=j^(2)=k^(2)=ijk=-1` | 初めの文字 |
 * | `v^(2)=g(v,v)`・`@forall(v∈V)v^(2)=-g(v,v)`・`@cl(V,g)=T(V)/{ideal}(v⊗v-g(v,v))` | Cl |
 * | `C=T(V)/{ideal}(v⊗v-g(v,v)∣v∈V)`・`g={diag}(1,-1)`・`R=…e_1e_2`・`w=Rv{tilde_R}` | 左辺 |
 */
const GREEK = 'alpha|beta|gamma|delta|epsilon|zeta|eta|theta|iota|kappa|lambda|mu|nu|xi|pi|rho|sigma|tau|phi|chi|psi|omega'
/** 番号の付いた名前 1 つ: 1 番目が名前、2 番目が番号 */
const UNIT = new RegExp(String.raw`(?:\{(${GREEK})_(${GREEK})\}|(?:\{(${GREEK}|vec_e)\}|(?<![A-Za-z{])(e))\s*(?:_\s*(\d+)|_\((\w+)\)))`, 'g')
const SQUARE = String.raw`\^\(2\)`

interface Unit {
  base: string
  index: string
}

function units(text: string): Unit[] {
  return [...text.matchAll(UNIT)].map((m) => ({ base: (m[1] ?? m[3] ?? m[4]).replace('vec_e', 'e'), index: m[2] ?? m[5] ?? m[6] }))
}

/** 生成元の積だけの等式なら、生成元の名前 */
function relation(text: string): string | null {
  if (!text.includes('=') || /[⦃⟦∧⊗∈∣]|@forall/.test(text)) return null
  const all = units(text)
  if (all.length < (new RegExp(SQUARE).test(text) ? 1 : 2)) return null
  const base = all[0].base
  if (all.some((u) => u.base !== base)) return null
  // 残りは、数・符号・δ_{ij}・計量の成分・係数の文字 1 つだけ
  const rest = text.replace(UNIT, ' ').replace(/@cdiff\(\w+\)|@pointmass\([\w ]+\)|(?:[A-Za-z]|\{\w+\})\s*_\((?:\w| )+\)/g, ' ')
  if (/[A-Za-z@{]{2,}/.test(rest.replace(/\{\w+\}/g, 'a'))) return null
  if (base === 'e') return 'e'
  // e のほかは、入れ替えた積の両方がある行か、2 乗の行
  const order = all.map((u) => u.index)
  const swapped = order.some((a, k) => k > 0 && order[k - 1] !== a && order.some((b, j) => j > 0 && order[j - 1] === a && b === order[k - 1]))
  return swapped || new RegExp(SQUARE).test(text) ? base : null
}

/** v² の決まり・商の決まり */
function squared(text: string): boolean {
  const t = text.replace(/\s+/g, '')
  if (t.includes('{ideal}') && /[(-]\w*\((\w)(?:,\1)?\)|e_\d\^\(2\)[-+]\d/.test(t)) return true
  if (/^@cl\(/.test(t)) return true
  const body = t.replace(/^(?:@forall\(\w∈[^()]*(?:\([^()]*\))?[^()]*\),?)+/, '')
  return /^([A-Za-z])(?:\^\(2\)|\1)=-?\d*(?:[A-Za-z]|\{\w+\})\(\1(?:,\1)?\)$/.test(body) || (body !== t && /^([A-Za-z])(?:\^\(2\)|\1)=-?(?:abs\(\1\)\^\(2\)|\1\*\1)$/.test(body)) || /^([A-Za-z])([A-Za-z])\+\2\1=-?\d*(?:[A-Za-z]|\{\w+\})\(\1,\2\)$/.test(body)
}

/** 3 文字の決まり `i^(2)=j^(2)=k^(2)=ijk=-1` の、初めの文字 */
function triple(text: string): string | null {
  const m = /^([A-Za-z])\^\(2\)=([A-Za-z])\^\(2\)=([A-Za-z])\^\(2\)=\1\2\3=-1$/.exec(text.replace(/\s+/g, ''))
  return m && new Set(m.slice(1)).size === 3 ? m[1] : null
}

/** 決まりの行をつないだ文（計算し直す目印）。無ければ null */
export function cliffordRules(sources: readonly (string | null)[]): string | null {
  const rules = sources.filter((s): s is string => s !== null && (relation(s) !== null || squared(s) || triple(s) !== null))
  return rules.length > 0 ? rules.join('\n') : null
}

/**
 * `taken` は、スライダーの名前。ちがう行は null。決まりの行が 1 つも無ければ、全部 null。
 * 同じ名前を 2 行で決めたら、名前を返すのは初めの行だけ（2 行目は等式。初めの行は自分も定義に入れて渡すので、計算エンジンに行の順が伝わる）
 */
export function cliffordNames(sources: readonly (string | null)[], taken: ReadonlySet<string>): (string | null)[] {
  if (cliffordRules(sources) === null) return sources.map(() => null)
  const owned = new Set<string>()
  const left = (s: string): [string, string] | null => {
    const m = /^\s*(?:([A-Za-z])|\{(\w+)\})\s*=([^=]*)$/.exec(s)
    return m && !taken.has(m[1] ?? m[2]) && !/^[xyz]$/.test(m[1] ?? '') ? [m[1] ?? m[2], m[3]] : null
  }
  // 元に付けた名前を使う行も（`w=Rv{tilde_R}`）
  for (let grew = true; grew; ) {
    grew = false
    for (const s of sources) {
      const d = s === null ? null : left(s)
      if (d === null || owned.has(d[0])) continue
      const uses = units(d[1]).length > 0 || /\{tilde_|\{diag\}|\^\(-1\)|\{ideal\}/.test(d[1]) || [...owned].some((n) => (n.length === 1 ? new RegExp(`(?<![{_])${n}`).test(d[1].replace(/\{\w+\}|\b(?:sin|cos|exp|sqrt|abs|cosh|sinh|ln|log|tan)\b/g, ' ')) : d[1].includes(`{${n}}`)))
      if (uses) {
        owned.add(d[0])
        grew = true
      }
    }
  }
  const seen = new Set<string>()
  return sources.map((s) => {
    if (s === null) return null
    const d = left(s)
    if (d !== null && owned.has(d[0])) {
      if (seen.has(d[0])) return null
      seen.add(d[0])
      return d[0]
    }
    return relation(s) ?? triple(s) ?? (squared(s) ? 'Cl' : null)
  })
}
