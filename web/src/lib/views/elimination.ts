// 掃き出しの手順の表（文書 37 の LN3）: 計算エンジンの答え（core/src/views/elimination.rs の answer）の形と、画面に並べるための計算。
// 部品は EliminationPanel.svelte

/** 1 手 */
export interface Move {
  /** ⚙ の値での書き方（`a1,0,-2`） */
  code: string
  /** 「② ← ② − 2×①」 */
  say: string
  /** det が何倍になるか・ここまでの倍率 */
  factor: string
  total: string
  /** 基本行列・ここまでの積（行の順） */
  elementary: string[]
  product: string[]
  grid: string[]
  /** 行 [to][from]: from の何倍を to に足すと、from の先頭の列が消えるか */
  clear: string[][]
  changed: number[]
}

/** 文字の値による場合 */
export interface Case {
  conditions: string[]
  path: [string, boolean][]
  rank: number
  verdict: string
  result: string[]
  now: boolean
}

export interface Elimination {
  label: string
  rows: number
  cols: number
  /** ピボットを探す列の数（残りは右に並べたもの） */
  lead: number
  square: boolean
  system: boolean
  split: boolean
  exact: boolean
  /** 自分で選んだ手の数 */
  own: number
  det: string | null
  pivots: number[]
  start: string[]
  clear: string[][]
  moves: Move[]
  cases: Case[] | null
  casesProblem: string | null
}

/** 行の番号 ①・②・… */
export const circled = (k: number): string => (k < 20 ? String.fromCodePoint(0x2460 + k) : `(${k + 1})`)

/** k 手の後の行列 */
export const gridAt = (e: Elimination, k: number): string[] => (k > 0 ? e.moves[k - 1].grid : e.start)

/** 時刻（手の番号と、途中の割合）から、もう終わった手の数。動いている途中は、行き先の手 */
export const movesDone = (time: number): number => Math.ceil(time - 1e-4)

/** 列ごとの幅（字の数。全部の手でいちばん長い成分）: 手を進めても、表の大きさが変わらない */
export function widths(grids: readonly (readonly string[])[], cols: number): number[] {
  return Array.from({ length: cols }, (_, j) => Math.max(1, ...grids.map((g) => g.reduce((w, t, k) => (k % cols === j ? Math.max(w, t.length) : w), 0))))
}

/** 今の所（k 手の後）で手を選んだときの、⚙ の値。前の k 手はそのまま残す */
export function withMove(e: Elimination, k: number, code: string): string {
  return [...e.moves.slice(0, k).map((m) => m.code), code].join(';')
}

/** 打った倍率（`-2`・`1/3`・`0.5`・`−1/2`）。数でなければ null */
export function coefficient(text: string): string | null {
  const t = text.trim().replace(/−/g, '-').replace(/\s+/g, '')
  const m = /^(-?\d+(?:\.\d+)?)(?:\/(\d+(?:\.\d+)?))?$/.exec(t)
  return m && Number(m[2] ?? 1) !== 0 ? t : null
}

export interface TreeLine {
  /** 字下げの段 */
  depth: number
  /** 「a² − 1 ≠ 0」。葉（場合の答え）なら空 */
  ask: string
  /** 葉の場合の番号 */
  leaf: number | null
}

/** 場合の表を、枝の木の行にする（前の場合と同じ枝は、くり返さない） */
export function treeLines(cases: readonly Case[]): TreeLine[] {
  const out: TreeLine[] = []
  let before: Case['path'] = []
  cases.forEach((c, k) => {
    let same = 0
    while (same < before.length && same < c.path.length && before[same][0] === c.path[same][0] && before[same][1] === c.path[same][1]) same++
    // 同じ式の = 0 が 2 つ以上の場合に分かれたときは、葉だけを並べる
    c.path.slice(same).forEach(([p, yes], i) => out.push({ depth: same + i, ask: `${p} ${yes ? '≠' : '='} 0`, leaf: null }))
    out.push({ depth: c.path.length, ask: '', leaf: k })
    before = c.path
  })
  return out
}
