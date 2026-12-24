// 集合の代数（文書 32 の BA6）の ⚙ が使う、行の種類と、選べる元の並び。計算エンジンの側は core/src/views/set_algebra.rs（鍵の意味は、その下のファイルの頭）
import type { PlotItem } from './types'

type Row = Pick<PlotItem, 'kind' | 'scene'>

/** 行の種類: イデアルなどの集まり・代数から作った代数（K/I・K×L・free）・写像（h: K → L と表現）。項目の無い行は null */
export type SetAlgebraRow = 'family' | 'algebra' | 'map'

export function setAlgebraRow(item: Row): SetAlgebraRow | null {
  if (item.scene?.feature !== 'set_algebra') return null
  const kind = item.kind ?? ''
  if (/の(?:イデアル|フィルター|超フィルター) [1-9]\d* 個/.test(kind)) return 'family'
  if (item.scene.points.some((l) => l.pick === 'a' || l.pick === 'b')) return 'map'
  return /(?:ブール代数|代数|構造|群) .*（元 \d+ 個/.test(kind) ? 'algebra' : null
}

/** 商 K/I の行か（図の 1 つ目の見せ方の呼び名が変わる） */
export const isQuotient = (item: Row): boolean => item.scene?.points.some((l) => l.pick === 'picked') ?? false

/** 写像の左の代数の元の名前（番号の順。たたいたときの札「{1} → ∅」の前） */
export function mapElements(item: Row): string[] {
  const layer = item.scene?.points.find((l) => l.pick === 'a' || l.pick === 'b')
  return layer?.tags.map((t) => t.slice(0, t.lastIndexOf(' → '))) ?? []
}
