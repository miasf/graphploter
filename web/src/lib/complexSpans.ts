// 宣言した複素数 σ∈ℂ を媒介変数にした図の行 Q(σ) = (σ, σ²) と、その範囲の行 |σ| ≤ 2・0 ≤ Im σ ≤ π・|σ| = 1 を見分ける（core/src/declare/source.rs）。
//
//   - 図の行: 引数に宣言した複素数のある、組を値にする定義の行と、組だけの行 (σ, σ²)。G(σ) = Re(e^{ia}F(σ)) のように、図の行 F を使う定義の行も
//   - 範囲の行: 宣言した複素数の文字だけの、不等式・≠・大きさや実部・虚部の等式。どれかの図の行が使うときだけ（使う図が無ければ、今までどおりの領域の図）
//   - どの宣言の文字かは declarations.ts が決める。ここでは式の値を見ない

/** 2 字以上の名前（関数・命令・ギリシャ文字）。中の 1 文字は、文字ではない */
const WORD = /@?\{\w+\}|@\w+|sqrt|sinh|cosh|tanh|asin|acos|atan|sin|cos|tan|sec|csc|cot|exp|ln|log|abs|arg|Arg|conj|sigma|theta|tau|rho|phi|psi|mu|nu|pi|Re|Im/y

/** 文に、名前 name（z・u_1・sigma・{zeta}）が出てくるか（t は tau・sqrt の中の t と別、z は z_1 と別） */
export function hasLetter(text: string, name: string): boolean {
  const t = text.replace(/\s/g, '')
  const plain = (n: string) => n.replace(/[()]/g, '')
  for (let at = 0; at < t.length; ) {
    WORD.lastIndex = at
    const head = WORD.exec(t)?.[0] ?? t[at]
    const sub = /[A-Za-z}]$/.test(head) ? (/^_(?:\d+|\(\d+\))/.exec(t.slice(at + head.length))?.[0] ?? '') : ''
    if (plain(head + sub) === plain(name)) return true
    at += head.length + sub.length
  }
  return false
}

/** 一番外の「,」で分ける */
function parts(s: string): string[] {
  const out: string[] = []
  let [depth, from] = [0, 0]
  for (let i = 0; i < s.length; i++) {
    if ('([{⦃'.includes(s[i])) depth++
    else if (')]}⦄'.includes(s[i])) depth--
    else if (s[i] === ',' && depth === 0) {
      out.push(s.slice(from, i))
      from = i + 1
    }
  }
  return [...out, s.slice(from)]
}

/** 全体が 1 つの組 (a, b, …) か */
function tuple(s: string): boolean {
  if (s[0] !== '(' || s[s.length - 1] !== ')') return false
  let depth = 0
  for (let i = 0; i < s.length - 1; i++) {
    depth += s[i] === '(' ? 1 : s[i] === ')' ? -1 : 0
    if (depth === 0) return false
  }
  return parts(s.slice(1, -1)).length > 1
}

const HEAD = /^(\{\w+\}|[A-Za-z]+(?:_(?:\d+|\(\d+\)))?)\(([^()]*)\)=(.*)$/

/** 図の行の番号。`complex(k)` は、行 k が使う宣言の、複素数の文字 */
export function imageRows(texts: readonly (string | null)[], complex: (k: number) => readonly string[]): Set<number> {
  const out = new Set<number>()
  const heads = new Set<string>()
  const read = texts.map((text) => (text === null ? null : text.replace(/\s/g, '')))
  let more = true
  while (more) {
    more = false
    read.forEach((t, k) => {
      if (t === null || out.has(k) || /[⦃⦄∈@]/.test(t.replace(/@int/g, ''))) return
      const names = complex(k)
      if (names.length === 0) return
      const head = HEAD.exec(t)
      const args = head ? head[2].split(',') : []
      const body = parts(head ? head[3] : t)[0]
      if (head ? !args.some((a) => names.includes(a)) : !names.some((n) => hasLetter(body, n))) return
      if (!tuple(body) && !(head && [...heads].some((h) => body.includes(`${h}(`)))) return
      out.add(k)
      if (head) heads.add(head[1])
      more = true
    })
  }
  return out
}

/** 範囲の行の形なら、使っている複素数の文字 */
export function spanLetters(text: string | null, names: readonly string[]): string[] {
  if (text === null || /[∈∉∋⦃⦄⇒⇐⇔∨¬;']/.test(text)) return []
  const t = text.replace(/\s/g, '')
  const all = parts(t).flatMap((p) => p.split('∧'))
  // 等式は、大きさ・実部・虚部・偏角の値を決めるものだけ（z² = 1 は方程式）
  const ok = (p: string) => /[<>≠]/.test(p) || /^\(*(?:abs\(|Re|Im|arg|Arg)[^=]*=[^=]*$/.test(p)
  if (!all.every(ok)) return []
  return names.filter((n) => hasLetter(t, n))
}

/** 点を除いた宣言の行 σ ∈ ℂ∖{0} の文字 */
export function puncturedLetter(text: string | null): string | null {
  return /^(\{\w+\}|[A-Za-z]+(?:_(?:\d+|\(\d+\)))?)∈ℂ∖⦃[^∣⦃⦄]+⦄$/.exec((text ?? '').replace(/\s/g, ''))?.[1] ?? null
}
