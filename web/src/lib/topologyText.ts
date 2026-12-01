/**
 * 曲面の位相の数を文にする（文書 1 docs/plan-riemann-topology.md の U0。D4）。
 * 計算エンジンは数だけ返す（MeshResult.topology。連結成分ごとに 8 個）。文は画面側で組み立てる。
 *
 * χ = V − E + F（オイラー標数）は、曲面をどう三角形に分けても同じ値になる。球は 2、トーラスは 0、穴が g 個のドーナツは 2 − 2g。
 * 向き付け可能なら穴の数（種数）g = (2 − χ − b)/2、不可ならクロスキャップの数 k = 2 − χ − b（b は縁の輪の数）
 */
import type { TopologyComponent } from './types'

/** エンジンの並び（8 個ずつ）を成分の一覧にする */
export function topologyComponents(flat: ArrayLike<number>): TopologyComponent[] {
  const out: TopologyComponent[] = []
  for (let k = 0; k + 8 <= flat.length; k += 8) {
    out.push({
      v: flat[k],
      e: flat[k + 1],
      f: flat[k + 2],
      chi: flat[k + 3],
      boundaries: flat[k + 4],
      orientable: flat[k + 5] === 1,
      nonmanifold: flat[k + 6],
      cutByBox: flat[k + 7] === 1,
    })
  }
  return out
}

/** 負の数は − で */
function int(v: number): string {
  return v < 0 ? `−${-v}` : String(v)
}

/** 向き付け可能なら種数、不可ならクロスキャップの数。3 枚以上の面が集まる辺がある・数が合わないなら null */
export function genus(c: TopologyComponent): number | null {
  if (c.nonmanifold > 0) return null
  const rest = 2 - c.chi - c.boundaries
  if (c.orientable) return rest >= 0 && rest % 2 === 0 ? rest / 2 : null
  return rest >= 1 ? rest : null
}

/** 1 つの成分の文（「χ = 0 · 穴 1 個 · 向き付け可能 · 縁 0 本」） */
export function componentText(c: TopologyComponent): string {
  const parts = [`χ = ${int(c.chi)}`]
  const g = genus(c)
  if (c.orientable) {
    if (g !== null) parts.push(`穴 ${g} 個`)
    parts.push('向き付け可能')
  } else {
    parts.push(g !== null ? `向き付け不可（クロスキャップ ${g} 個）` : '向き付け不可')
  }
  parts.push(`縁 ${c.boundaries} 本`)
  let text = parts.join(' · ')
  if (c.nonmanifold > 0) text += `（3 枚以上の面が集まる辺が ${c.nonmanifold} 本あるので、穴の数は出せません）`
  if (c.cutByBox) text += '（表示範囲の端で切れています。切れた所も縁に数えています）'
  return text
}

/** 成分をこれより多く出さない */
const MAX_LINES = 5

/** 全体の文（行ごと）。成分が 2 つ以上なら「部分 1:」のように番号を付ける */
export function topologyText(cs: TopologyComponent[]): string[] {
  if (cs.length === 0) return ['面がありません']
  if (cs.length === 1) return [componentText(cs[0])]
  const lines = [`${cs.length} つの部分に分かれています`]
  cs.slice(0, MAX_LINES).forEach((c, k) => lines.push(`部分 ${k + 1}: ${componentText(c)}`))
  if (cs.length > MAX_LINES) lines.push(`ほか ${cs.length - MAX_LINES} 個`)
  return lines
}
