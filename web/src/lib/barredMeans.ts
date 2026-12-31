// 標本平均の名前 `\bar x=\frac1n\sum_{i=1}^nx_i`。上線の付いた文字は、ふだんは共役 $\overline z$・閉包 $\overline A$ なので、1 行だけでは決められない。
// 一覧に、左辺が `\bar x` だけで、右辺が同じ文字の番号つきの値 `x_i`・`x_1` か、平均 `\operatorname{mean}(x)`・`E[x]` で書いてある行が
// あるときだけ、`\bar x` を 1 つの数の名前にする（どの行の `\bar x`・`\overline x` も）。
// `\bar z=x-iy`・`\bar A=\{…\}`・`\bar x=3` は今までどおり。z・w は複素数の文字なので、いつも共役

const HEAD = /^\s*\\(?:bar|overline)\s*(?:\{\s*([A-Za-z])\s*\}|\s([A-Za-z])|([A-Za-z]))\s*=(.*)$/s

/** 一覧の行（LaTeX）で決めた標本平均の名前（`bar x` の形。並びは行の順。[`setNamedSubscripts`] にまとめて渡す） */
export function barredMeans(rows: readonly string[]): string[] {
  const out: string[] = []
  for (const row of rows) {
    const m = HEAD.exec(row)
    // 波括弧の外の = は 1 つ（\sum_{i=1} の = は数えない）
    if (!m || m[4].replace(/\{[^{}]*\}/g, '').includes('=')) continue
    const letter = m[1] ?? m[2] ?? m[3]
    if (/^[zwi]$/i.test(letter) || /\\(?:bar|overline)(?![A-Za-z])/.test(m[4])) continue
    // 命令の名前の中の字（\sum の u・\max の x）は数えない
    const right = m[4].replace(/\\operatorname\*?\s*\{\s*(mean|E)\s*\}|\\mathrm\s*\{\s*(E)\s*\}/g, '\u0001').replace(/\\[A-Za-z]+/g, ' ')
    const numbered = new RegExp(`${letter}\\s*_`).test(right)
    const averaged = new RegExp(`(?:\u0001|(?<![A-Za-z])E)\\s*[(\\[]\\s*${letter}\\s*[)\\]]`).test(right)
    const name = `bar ${letter}`
    if ((numbered || averaged) && !out.includes(name)) out.push(name)
  }
  return out
}
