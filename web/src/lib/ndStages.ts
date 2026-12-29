// 高い次元の点を画面の 3 座標へ写す途中の像と、段ごとの倍率（押した点の札。OriginList.svelte・NdStages.svelte）。
//   元の座標 p → 行の回転・世界の回転の後 r → 1 段目（奥行き u を使い、u を落とす）→ 途中の像（1 つ低い次元）→ 2 段目 → 画面の 3 座標
// 1 段目の透視は、残りの座標を全部 1/(1 − u/D₁) 倍する。2 段目に渡すのは、その後の値 w' = w/(1 − u/D₁)。
// なので全体の倍率は 1/(1 − u/D₁ − w/D₂) で、元の点の w のまま求めた 1/(1 − w/D₂) との積ではない。
// 2 段目の透視を選んでいなければ、2 段目は落とすだけ（倍率 1）。写し方そのものは ndFrame.ts の NdLens と同じもの

import { firstWeight, lensDistance, NEAR, row, weight, type NdLens } from './ndFrame.ts'
import { DEPTH_4D, secondDepth, type NdView } from './ndView.ts'
import type { Space } from './types.ts'

export const strength2Of = (view: NdView | undefined) => view?.strength2 ?? DEPTH_4D

/** 見方から、2 段目の透視（NdLens の second）。選んでいない・強さ 0 なら無し。half は透視の強さの基準の半幅（1 段目と同じ） */
export function secondLens(space: Pick<Space, 'axes'>, view: NdView, look: NdView['look'], half: number): NdLens['second'] {
  const depth = look === 'lens' ? secondDepth(space, view) : undefined
  const distance = depth === undefined ? 0 : lensDistance(strength2Of(view), half)
  return depth === undefined || distance <= 0 ? undefined : { depth, distance }
}

/** 座標の番号と値 */
export interface Coord { k: number; v: number }
export interface Stage {
  /** この段で使って落とす座標と、写す前の値。最後の段では、残りの隠れた座標の全部（1 つ目が奥行き） */
  dropped: Coord[]
  /** 視点までの距離。0 なら透視なし（落とすだけ） */
  distance: number
  /** この段の倍率。視点の手前でなければ null */
  factor: number | null
  /** 写した後の座標。視点の手前でなければ null */
  image: Coord[] | null
}
export interface Stages {
  /** 行の回転・世界の回転の後の座標（基準点からの差） */
  turned: Coord[]
  stages: Stage[]
  /** 全体の倍率（途中で視点の後ろに回れば null） */
  total: number | null
}

/**
 * 世界の座標 q（行の回転の後）の点の、段ごとの像。seen は見ている座標の番号（画面の 3 本・1 段目の奥行き・残り。observedAxes の並び）
 */
export function stagesOf(l: NdLens, q: readonly number[], seen: readonly number[]): Stages {
  const world = l.world.map((_, k) => q[k] ?? 0)
  const at = (k: number): Coord => ({ k, v: row(l, k, world) })
  const turned = [...seen].sort((a, b) => a - b).map(at)
  const shown = [...l.axes]
  // 2 段目の奥行きを、残りの 1 つ目に
  const rest = seen.filter((k) => !shown.includes(k) && k !== l.depth)
  const next = l.second ? [l.second.depth, ...rest.filter((k) => k !== l.second!.depth)] : rest
  const scale = (c: readonly Coord[], f: number): Coord[] => c.map(({ k, v }) => ({ k, v: v * f }))
  const f1 = firstWeight(l, world)
  const one = f1 >= NEAR ? 1 / f1 : null
  const kept = [...shown, ...next].map(at)
  const first: Stage = { dropped: [at(l.depth)], distance: l.distance, factor: one, image: one === null ? null : scale(kept, one) }
  if (next.length === 0 || !first.image) return { turned, stages: [first], total: one }
  // 2 段目: 1 段目の像の、画面に出さない座標を落とす
  const m = weight(l, world)
  const ok = m >= NEAR && m >= NEAR * f1
  const two = !l.second ? 1 : ok ? f1 / m : null
  const last: Stage = { dropped: first.image.slice(3), distance: l.second?.distance ?? 0, factor: two, image: two === null ? null : scale(first.image.slice(0, 3), two) }
  return { turned, stages: [first, last], total: two === null ? null : 1 / m }
}

// ---- 札の文 ----

const plain = (v: number) => {
  const s = String(+v.toPrecision(4))
  return (Math.abs(v) < 5e-10 || s === '-0' ? '0' : s).replace('-', '−')
}
export interface StageLine {
  head: string
  text: string
  /** 補足（式・落とした座標）。無ければ空（行の高さは変えない） */
  more: string
}

/** 段ごとの行。行の数は、見ている次元だけで決まる（点や角度を替えても、札の高さが変わらない） */
export function stageLines(p: readonly number[], s: Stages, name: (k: number) => string): StageLine[] {
  const tuple = (c: readonly Coord[]) => `(${c.map(({ v }) => plain(v)).join(', ')})`
  const names = (c: readonly Coord[]) => `(${c.map(({ k }) => name(k)).join(', ')})`
  const out: StageLine[] = [
    { head: '元の座標', text: `(${p.map(plain).join(', ')})`, more: '' },
    { head: '世界を回した後', text: tuple(s.turned), more: names(s.turned) },
  ]
  // 4 次元では 1 段だけ。5 次元以上はいつも 2 段（途中で視点の後ろに回った点も、行の数は同じ）
  const count = s.turned.length > 4 ? 2 : 1
  for (let i = 0; i < count; i++) {
    const g = s.stages[i] as Stage | undefined
    const last = i === count - 1
    const label = count === 1 ? '倍率' : `${i + 1} 段目の倍率`
    const [d] = g?.dropped ?? []
    const how = !g ? '' : g.distance > 0 ? `1/(1 − ${name(d.k)}/D)、${name(d.k)} = ${plain(d.v)}、D = ${plain(g.distance)}` : `透視なし（${name(d.k)} を落とすだけ）`
    out.push({ head: label, text: !g || g.factor === null ? '—' : plain(g.factor), more: g?.factor === null ? `視点の後ろ。${how}` : how })
    out.push({
      head: last ? '画面の 3 座標' : '途中の像',
      text: g?.image ? tuple(g.image) : '—',
      more: !g?.image ? '' : `${last ? '' : `${names(g.image)}　`}落とした座標 ${g.dropped.map(({ k, v }) => `${name(k)} = ${plain(v)}`).join('、')}`,
    })
  }
  if (count === 2) {
    const [a, b] = s.stages
    const terms = [a, b].flatMap((g, i) => (g && g.distance > 0 ? [`${name(g.dropped[0].k)}/D${i === 0 ? '₁' : '₂'}`] : []))
    out.push({ head: '全体の倍率', text: s.total === null ? '—' : plain(s.total), more: terms.length > 0 ? `1/(1 − ${terms.join(' − ')})（回した後の値で）` : '透視なし' })
  }
  return out
}
