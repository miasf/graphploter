// ブール関数の立方体（文書 32 の BA3）の ⚙ が使う、変数の名前と、0・1 の組の読み書き。計算エンジンの側は core/src/views/cube.rs（鍵の意味もそこ）
import type { PlotItem } from './types'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene'>

/** 行の種類: 関数の立方体・微分（光る辺と面だけ）・∂f/∂x = g の解。ほかの行は null */
export type CubeRow = 'function' | 'change' | 'solution'

export function cubeRow(item: Row): CubeRow | null {
  if (item.scene?.feature !== 'cube') return null
  const kind = item.kind ?? ''
  if (/^解 .+ は .+ 個/.test(kind)) return 'solution'
  return /ブール微分（|の差分（|ありません（右辺/.test(kind) ? 'change' : 'function'
}

/** 変数の数（頂点の点の層か、色の表の大きさから。分からなければ 0） */
export function cubeSize(item: Row): number {
  const s = item.scene
  if (!s) return 0
  const corners = Math.max(0, ...s.points.map((l) => l.pieces.length))
  return Math.round(Math.log2(corners || (s.cells ? s.cells.w * s.cells.h : 1)))
}

/** 変数の名前: 定義の行 f(x,y,z)=… なら左辺の引数、∂f/∂x = g なら座標、ほかは「1 番目」 */
export function cubeVariables(item: Row): string[] {
  const n = cubeSize(item)
  const head = /^[^=]*?\(([^()=]*)\)\s*=/.exec(item.latex.replace(/\\left|\\right|\\[,;! ]/g, ''))
  const own = head?.[1].split(',').map((v) => v.replace(/[\\{}\s]/g, '')) ?? []
  const names = own.length === n ? own : cubeRow(item) === 'solution' ? ['x', 'y', 'z', 'w'] : []
  return Array.from({ length: n }, (_, k) => names[k] || `${k + 1} 番目`)
}

/** 組の番号 code の、k 番目の変数の値（先頭の変数がいちばん上のビット） */
export const bitOf = (n: number, code: number, k: number): boolean => Math.floor(code / 2 ** (n - 1 - k)) % 2 === 1

/** k 番目の変数を入れ替えた番号 */
export const flipBit = (n: number, code: number, k: number): number => code + (bitOf(n, code, k) ? -1 : 1) * 2 ** (n - 1 - k)

/** 設定の番号（無い・範囲の外なら既定） */
export function codeOf(value: unknown, n: number, initial: number): number {
  const v = Number(value ?? initial)
  return Number.isInteger(v) && v >= 0 && v < 2 ** n ? v : initial
}
