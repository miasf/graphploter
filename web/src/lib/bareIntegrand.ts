/**
 * 引数を略した被積分関数に、引数を足す: `\int_0^1 f\,dx` → `\int_0^1 f(x)\,dx`、`\iint_D fg\,dA` → `\iint_D f(x,y)g(x,y)\,dA`。
 * 積分の図（`integralDisplay`）に渡す前の書き直し。値の側は、計算エンジンの `core/src/textbook/abbreviations.rs` が同じ読みをする
 */

/** 関数の行 `f(x,y)=…`（1 文字の名前）の、名前と引数 */
export function functionArguments(rows: readonly string[]): Map<string, string[]> {
  const out = new Map<string, string[]>()
  for (const r of rows) {
    const m = /^\s*([A-Za-z])\s*(?:\\left)?\(\s*([A-Za-z](?:\s*,\s*[A-Za-z])*)\s*(?:\\right)?\)\s*=/.exec(r)
    if (m) out.set(m[1], m[2].split(',').map((s) => s.trim()))
  }
  return out
}

/** 式の中の `d…` の文字（dA は x, y・dV は x, y, z） */
function variables(latex: string): string[] {
  const out: string[] = []
  for (const m of latex.matchAll(/(?<![A-Za-z\\])d\s*([A-Za-z])(?![A-Za-z(])/g)) {
    out.push(...(m[1] === 'A' ? ['x', 'y'] : m[1] === 'V' ? ['x', 'y', 'z'] : [m[1]]))
  }
  return [...new Set(out)]
}

/** 波括弧のまとまり（か 1 字・1 つの命令）の終わりの次の位置 */
function group(s: string, at: number): number {
  let i = at
  while (s[i] === ' ') i++
  if (s[i] === '\\') return i + (/^\\[A-Za-z]+/.exec(s.slice(i))?.[0].length ?? 2)
  if (s[i] !== '{') return i + 1
  for (let depth = 0; i < s.length; i++) {
    if (s[i] === '{') depth++
    else if (s[i] === '}' && --depth === 0) return i + 1
  }
  return s.length
}

export function withIntegrandArguments(latex: string, rows: readonly string[]): string {
  if (!/\\i{1,3}nt/.test(latex)) return latex
  const functions = functionArguments(rows)
  if (functions.size === 0) return latex
  const vars = variables(latex)
  if (vars.length === 0) return latex
  let out = ''
  for (let i = 0; i < latex.length; ) {
    // 命令の名前と、積分記号などの上下の添字は、そのまま
    const command = /^\\(?:[A-Za-z]+|.)/.exec(latex.slice(i))?.[0]
    if (command) {
      out += command
      i += command.length
      if (command === '\\operatorname' || command === '\\mathrm' || command === '\\text') {
        const end = group(latex, i)
        out += latex.slice(i, end)
        i = end
      }
      continue
    }
    if (latex[i] === '_' || (latex[i] === '^' && /\\(?:i{1,3}nt|oint)(?:_(?:\{[^{}]*\}|\\?[A-Za-z0-9]+))?\s*$/.test(out))) {
      const end = group(latex, i + 1)
      out += latex.slice(i, end)
      i = end
      continue
    }
    const args = functions.get(latex[i])
    const name = latex[i++]
    out += name
    if (!args) continue
    const primes = /^'*/.exec(latex.slice(i))![0]
    const rest = latex.slice(i + primes.length)
    if (/^\s*(?:\\left\s*)?\(|^\s*_/.test(rest)) continue
    const given = args.every((a) => vars.includes(a)) ? args : args.length === vars.length ? vars : null
    if (!given) continue
    out += `${primes}(${given.join(',')})`
    i += primes.length
  }
  return out
}
