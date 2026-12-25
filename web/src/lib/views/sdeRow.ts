// 確率微分方程式の行（文書 36 の RG1。core/src/views/sde.rs）の見分け。部品（.svelte）を読み込まないので、テストからも使える

/** 確率積分だけの行 `∫_0^T f dW_t`（文書 41 の CG5）か。⚙ は、何本目の道かだけ */
export function isIntegralRow(latex: string): boolean {
  return /\\int/.test(latex) && /(?:d|\\mathrm\{d\})\s*[A-Z](?:_|\b)/.test(latex)
}

/** 方程式の行 `dX_t = …`（`\mathrm{d}X_t` も）か、ブラウン運動の宣言の行 `W_t ∼ Brown`・`(W_t, B_t) ∼ Brown(ρ)` か（種と刻みを持つ行） */
export function isEquationRow(latex: string): boolean {
  if (/\\sim\s*(?:\\(?:operatorname|mathrm)\{(?:Brown|Brownian|Wiener|BM)\}|Brown)\s*(?:(?:\\left)?\(.+\))?\s*$/.test(latex)) return true
  return /^\s*(?:d|\\mathrm\{d\}|\\,)\s*(?:[A-Za-z]|\\[a-z]+)_(?:t|\{t\})\s*=/.test(latex)
}
