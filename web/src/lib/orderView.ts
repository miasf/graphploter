// 束のハッセ図・演算から作れる関数（文書 32 の BA5）の ⚙ が使う、行の種類と元の名前。計算エンジンの側は core/src/views/order.rs・order/draw.rs
import type { PlotItem } from './types'

type Row = Pick<PlotItem, 'kind' | 'scene'>

/** 元の点の層（たたくと札が出る。札の頭が元の名前） */
const nodes = (item: Row) => item.scene?.points.find((l) => l.tags.length > 0) ?? null

/** 行の種類: gen(…) の行・ハッセ図のある行。ほかの行は null */
export function orderRow(item: Row): 'gen' | 'hasse' | null {
  if (/ から作れる \d 変数の関数は /.test(item.kind ?? '')) return 'gen'
  return nodes(item) ? 'hasse' : null
}

/** 元の名前（番号の順） */
export function orderElements(item: Row): string[] {
  return orderRow(item) === 'hasse' ? (nodes(item)?.tags ?? []).map((t) => t.split('。')[0]) : []
}
