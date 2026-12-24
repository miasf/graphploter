// 様相 ◇P・□P と平面の部分空間（文書 32 の BA10）の ⚙ が使う、行の種類と点の名前。計算エンジンの側は core/src/views/modal.rs・modal/graph.rs
import type { PlotItem } from './types'

type Row = Pick<PlotItem, 'kind' | 'scene'>

/** 行の種類: 部分空間の束・◇ や □ の定義の集合。文や、直線 1 本の行は null（項目が無い） */
export function modalRow(item: Row): 'lattice' | 'set' | null {
  const kind = item.kind ?? ''
  if (/^(?:[^（]+ の定義（)?平面の部分空間の束 /.test(kind)) return 'lattice'
  return /^(?:成り立|調べ|span)/.test(kind) || kind === '' ? null : 'set'
}

/** 矢印の図の点の名前（番号の順。札は「3 は行き先が無いので、…」・「1 の行き先 2 は…」の形） */
export function modalPoints(item: Row): string[] {
  return (item.scene?.points.find((l) => l.tags.length > 0)?.tags ?? []).map((t) => t.split(' ')[0])
}
