// 多値・ファジィの行の ⚙（FuzzySettings.svelte）が使う計算（文書 32 の BA7）。升の置き方は core/src/views/fuzzy/compose.rs の `draw` と同じ
import type { PlotItem } from '../types'

type Row = Pick<PlotItem, 'kind' | 'scene' | 'error' | 'param' | 'value'> & { view?: PlotItem['view'] }

/** 2 変数の関数の曲面の行か（⚙「[0, 1] の演算として見る」を出す）。もう入れた行は、誤りになっても外せるように出す */
export function isBinaryRow(item: Row): boolean {
  if (item.param) return false
  if (item.view?.tnorm === true) return true
  // 2D の表示では「z の値で塗り分け」。値だけの行は、3D では種類の文が同じ
  return !item.error && !item.value && /(?:^|の定義（)z (?:= [^（）]*\(x, y\)|の値で塗り分け)/.test(item.kind ?? '')
}

/** 関係の合成の行なら、[行, 真ん中, 列] の数 */
export function compositionSize(item: Row): [number, number, number] | null {
  const m = /関係の合成 .*（(\d+) 行 (\d+) 列、真ん中 (\d+) 個）/.exec(item.kind ?? '')
  return m && item.scene?.feature === 'fuzzy' ? [Number(m[1]), Number(m[3]), Number(m[2])] : null
}

/** 見ているマス（1 から）: ▶ の途中ならそのコマ、ほかはたたいた所（合成の表の外なら、左上のマス） */
export function compositionAt(view: Record<string, unknown> | undefined, [m, k, n]: [number, number, number], frame?: number): [number, number] {
  if (frame !== undefined && frame < m * n) return [Math.floor(frame / n) + 1, (frame % n) + 1]
  const [x, y] = [Number(view?.rcX ?? NaN), Number(view?.rcY ?? NaN)]
  const [i, j] = [Math.floor(-y - k - 1), Math.floor(x - k - 1)]
  return i >= 0 && j >= 0 && i < m && j < n ? [i + 1, j + 1] : [1, 1]
}
