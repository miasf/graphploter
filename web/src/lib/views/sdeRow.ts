// 確率微分方程式の行（文書 36 の RG1。core/src/views/sde.rs）の見分け。部品（.svelte）を読み込まないので、テストからも使える

/** 方程式の行 `dX_t = …`（`\mathrm{d}X_t` も）か */
export function isEquationRow(latex: string): boolean {
  return /^\s*(?:d|\\mathrm\{d\}|\\,)\s*(?:[A-Za-z]|\\[a-z]+)_(?:t|\{t\})\s*=/.test(latex)
}
