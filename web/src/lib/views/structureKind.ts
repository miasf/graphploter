// 構造の行（文書 31 の LF6）の種類の文の見分け。文は計算エンジン（core/src/structure.rs と structure/）が作る

/**
 * 関係の定義の行 `a∼b⇔…`・`(x,y)≼(u,v)⇔…` の記号（計算エンジンの答えの `def` と同じ）。ほかの行なら null。
 * 隠した行は計算しないので、形だけで定義と分からないと、P = (D, ∼) の行に届かない
 */
export function relationDefinitionName(source: string): string | null {
  const side = '(?:[A-Za-z]\\w*|\\([A-Za-z]\\w*(?:,[A-Za-z]\\w*)*\\))'
  return new RegExp(`^${side}([∼≼≽≺≻≈≅≃≡])${side}:?⇔`).exec(source.replace(/\s+/g, ''))?.[1] ?? null
}

export type StructureKind = 'operation' | 'endless' | 'ring' | 'relation' | 'distance' | 'family' | 'action' | 'axioms' | 'counterexample'

/** 種類の文 → 構造の種類。構造の行でなければ null */
export function structureKind(kind: string): StructureKind | null {
  // 公理だけの演算の行と、公理から出るかを聞いた行（文書 43 の OP6）
  if (/^公理 \d+: 演算/.test(kind)) return 'axioms'
  if (/^公理からは出ません/.test(kind)) return 'counterexample'
  if (!/^(?:構造|群|可換群|環|可換環|体) /.test(kind)) return null
  if (/（関係。/.test(kind)) return 'relation'
  if (/（距離。/.test(kind)) return 'distance'
  if (/（集合の族。/.test(kind)) return 'family'
  if (/（作用。/.test(kind)) return 'action'
  // 台が無限の、演算の構造（図は等高線・曲面と、φ で写した数直線）
  if (/^(?:構造|群|可換群) .*（元は無限個/.test(kind)) return 'endless'
  return /、演算 2 つ/.test(kind) ? 'ring' : 'operation'
}
