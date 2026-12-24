// 構造の行（文書 31 の LF6）の種類の文の見分け。文は計算エンジン（core/src/structure.rs と structure/）が作る

export type StructureKind = 'operation' | 'ring' | 'relation' | 'distance' | 'family' | 'action'

/** 種類の文 → 構造の種類。構造の行でなければ null */
export function structureKind(kind: string): StructureKind | null {
  if (!/^(?:構造|群|可換群|環|可換環|体) /.test(kind)) return null
  if (/（関係。/.test(kind)) return 'relation'
  if (/（距離。/.test(kind)) return 'distance'
  if (/（集合の族。/.test(kind)) return 'family'
  if (/（作用。/.test(kind)) return 'action'
  return /、演算 2 つ/.test(kind) ? 'ring' : 'operation'
}
