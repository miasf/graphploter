/**
 * 集合の境界の数を文にする（文書 11 docs/plan-set-boundary.md の PT0・D11）。
 * 計算エンジンは数だけ返す（MeshResult.set_info。2.9 の並び）。文は画面側で組み立てる（topologyText.ts と同じ形）。
 *
 * set_info の並び: [開閉 (0 開かつ閉 / 1 開 / 2 閉 / 3 どちらでもない), 境界の長さ, そのうち集合に入る分,
 *                  薄い部分の長さ, 切れ目の長さ, 白丸の数, 黒丸の数, 表示範囲の端で切れたか 0/1, …（PT1・PT2 で足す）]
 */

/** 判定はいつも数値なので、文の最後に必ず付ける（2.7） */
export const SET_TEXT_NOTE = '（表示範囲の中で・数値で判定）'

/** 開・閉の 1 行目 */
const OPEN_CLOSED = [
  '開かつ閉（境界が無い）',
  '開集合（境界を含まない）',
  '閉集合（境界を全部含む）',
  '開でも閉でもない（境界の一部だけ含む: 実線の部分）',
]

/** 長さの数（有効数字 4 桁。18.84955… → 18.85） */
function num(v: number): string {
  if (Math.abs(v) < 1e-9) return '0'
  const s = v.toPrecision(4)
  return String(Number(s))
}

/**
 * 集合の境界の文（行ごと）。`paint`（⚙「内部・境界・外部を塗り分ける」）なら長さ・印・薄い部分・端で切れたかも出し、
 * そうでなければ、集合の書き方の行（`isSetRow`）にだけ 1 行目（開・閉）を出す。ふつうの不等式の行で塗り分けもしないなら空
 */
export function setText(info: ArrayLike<number> | undefined, opts: { paint: boolean; isSetRow: boolean }): string[] {
  if (!info || info.length < 8) return []
  if (!opts.paint && !opts.isSetRow) return []
  const kind = Math.round(info[0])
  const first = OPEN_CLOSED[kind]
  if (first === undefined) return []
  const lines = [first]
  if (opts.paint) {
    const [len, inside, thin, crack, holes, marks, cut] = [info[1], info[2], info[3], info[4], info[5], info[6], info[7]]
    if (len > 0) lines.push(`境界の長さ ${num(len)}（うち集合に入る分 ${num(inside)}）`)
    if (holes > 0) lines.push(`白丸 ${holes} 個: 集合に入らない点`)
    if (marks > 0) lines.push(`黒丸 ${marks} 個: 集合に入る点`)
    if (thin > 0) lines.push('内部の無い線があります（実線だけで、両側は集合の外）')
    if (crack > 0) lines.push('集合から抜いた線があります（破線だけで、両側は集合の中）')
    if (cut === 1) lines.push('表示範囲の端で切れています（端は境界に数えていません）')
  }
  lines[lines.length - 1] += SET_TEXT_NOTE
  return lines
}

/**
 * 行が集合の書き方か（PT0 の 3。⚙ を入れなくても開・閉の 1 行目を出す行）。内包的表記・有限集合 `\{…\}`、
 * 境界・閉包・内部・外部（`\partial`・`\overline`・`^{\circ}`・`\operatorname{bd}` など）、集合の演算（`\cup`・`\cap`・`\setminus`・補集合 `^c`）、
 * 所属 `\in`、集合の名前だけの行（`A`。2D の領域になったなら集合の名前）。ふつうの不等式の行（`y<x^2`）・論理の記号だけの行は違う
 */
export function isSetRow(latex: string): boolean {
  const s = latex.trim()
  if (/\\\{|\\lbrace|\\left\\\{/.test(s)) return true
  if (/\\overline|\\bar\{|\\circ\b|\\setminus|\\cup(?![a-zA-Z])|\\cap(?![a-zA-Z])|\\in(?![a-zA-Z])|\\notin(?![a-zA-Z])|\\triangle/.test(s)) return true
  if (/\\operatorname\{(bd|Bd|cl|Cl|int|Int|ext|Ext)\}/.test(s)) return true
  // 境界 ∂（偏微分 \frac{\partial …}{\partial x}・\partial_x は除く）
  if (/\\partial(?!\s*_)/.test(s) && !/\\frac\s*\{\s*\\partial/.test(s)) return true
  // 補集合 A^c・A^{c}
  if (/[A-Za-z}]\s*\^\s*(\{\s*)?c(?![a-zA-Z])/.test(s)) return true
  // 集合の名前だけ（A・A_1・\Omega）
  return /^(?:[A-Za-z]|\\[A-Za-z]+)(?:_\{?[A-Za-z0-9]+\}?)?$/.test(s)
}
